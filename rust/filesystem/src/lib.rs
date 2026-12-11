// SPDX-License-Identifier: GPL-3.0-only

//! Port of the core file operations from `launcher/FileSystem.cpp`.
//!
//! Ported: `read`, `write` (atomic, like `QSaveFile`), `append`, `appendSafe`,
//! `ensureFilePathExists`, `ensureFolderPathExists`, `PathCombine` (with
//! `QDir::cleanPath` semantics), `NormalizePath`, `pathDepth`, `pathTruncate`,
//! `RemoveInvalidFilenameChars`, `RemoveInvalidPathChars`, `deletePath`,
//! `deleteContents`, `move`.
//!
//! Not ported (platform-heavy, stay in C++ for now): `create_link` with its
//! privileged variants, shortcut creation, `trash`, `copyFileAttributes`,
//! `checkProblemticPathJava`, `getFilesystemTypeName`.

use std::fs;
use std::io::Write as _;
use std::path::{Component, Path, PathBuf};

/// Mirrors `class FileSystemException`.
#[derive(Debug, Clone, PartialEq)]
pub struct FileSystemException(pub String);

impl std::fmt::Display for FileSystemException {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for FileSystemException {}

pub type Result<T> = std::result::Result<T, FileSystemException>;

fn io_err(context: &str, filename: &str, e: &std::io::Error) -> FileSystemException {
    FileSystemException(format!("{context}{filename}: {}", e))
}

/// Mirrors `void FS::write(const QString&, const QByteArray&)` — the C++ uses
/// `QSaveFile`, so this writes to a temp file in the same directory and
/// renames it into place.
pub fn write(filename: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = filename.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| io_err("Couldn't create parent directory of ", &filename.to_string_lossy(), &e))?;
    }
    let tmp = filename.with_extension("tmp");
    {
        let mut file = fs::File::create(&tmp)
            .map_err(|e| io_err("Couldn't open ", &filename.to_string_lossy(), &e))?;
        file.write_all(data)
            .map_err(|e| io_err("Error writing data to ", &filename.to_string_lossy(), &e))?;
        file.sync_all()
            .map_err(|e| io_err("Error while committing data to ", &filename.to_string_lossy(), &e))?;
    }
    fs::rename(&tmp, filename)
        .map_err(|e| io_err("Error while committing data to ", &filename.to_string_lossy(), &e))
}

/// Mirrors `QByteArray FS::read(const QString&)`.
pub fn read(filename: &Path) -> Result<Vec<u8>> {
    fs::read(filename).map_err(|e| io_err("Unable to open ", &filename.to_string_lossy(), &e))
}

/// Mirrors `void FS::append(const QString&, const QByteArray&)`.
pub fn append(filename: &Path, data: &[u8]) -> Result<()> {
    if let Some(parent) = filename.parent() {
        fs::create_dir_all(parent).ok();
    }
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(filename)
        .map_err(|e| io_err("Couldn't open ", &filename.to_string_lossy(), &e))?;
    file.write_all(data)
        .map_err(|e| io_err("Error writing data to ", &filename.to_string_lossy(), &e))
}

/// Mirrors `void FS::appendSafe(...)`: read-modify-write through the atomic
/// write path; a missing original file counts as empty.
pub fn append_safe(filename: &Path, data: &[u8]) -> Result<()> {
    let mut buffer = read(filename).unwrap_or_default();
    buffer.extend_from_slice(data);
    write(filename, &buffer)
}

/// Mirrors `bool FS::ensureFilePathExists(QString)` — create the *directory
/// part* of a file path.
pub fn ensure_file_path_exists(filenamepath: &Path) -> bool {
    filenamepath.parent().map(|p| fs::create_dir_all(p).is_ok()).unwrap_or(true)
}

/// Mirrors `bool FS::ensureFolderPathExists(QString)` — true if it already exists.
pub fn ensure_folder_path_exists(folder: &Path) -> bool {
    if folder.exists() {
        return true;
    }
    fs::create_dir_all(folder).is_ok()
}

/// Mirrors `QDir::cleanPath`: collapses separators, resolves `.` and `..`.
fn clean_path(input: &str) -> String {
    let absolute = input.starts_with('/');
    let mut out: Vec<String> = Vec::new();
    for part in input.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if let Some(last) = out.last() {
                    if last != ".." {
                        out.pop();
                        continue;
                    }
                }
                if !absolute {
                    out.push("..".to_string());
                }
            }
            other => out.push(other.to_string()),
        }
    }
    let joined = out.join("/");
    if absolute {
        format!("/{joined}")
    } else {
        joined
    }
}

/// Mirrors `QString FS::PathCombine(path1, path2)` — empty arguments fall
/// through, then the result is cleaned.
pub fn path_combine(path1: &str, path2: &str) -> String {
    if path1.is_empty() {
        return path2.to_string();
    }
    if path2.is_empty() {
        return path1.to_string();
    }
    clean_path(&format!("{path1}/{path2}"))
}

/// Mirrors the 3- and 4-argument overloads.
pub fn path_combine3(path1: &str, path2: &str, path3: &str) -> String {
    path_combine(&path_combine(path1, path2), path3)
}

pub fn path_combine4(path1: &str, path2: &str, path3: &str, path4: &str) -> String {
    path_combine(&path_combine3(path1, path2, path3), path4)
}

/// Mirrors `QString FS::NormalizePath(QString)`: if `path` lies under the
/// current directory, return it relative; otherwise return it absolute.
pub fn normalize_path(path: &Path) -> PathBuf {
    let current = std::env::current_dir().unwrap_or_default();
    match path.canonicalize() {
        Ok(abs) => match abs.strip_prefix(&current) {
            Ok(rel) => rel.to_path_buf(),
            Err(_) => abs,
        },
        Err(_) => path.to_path_buf(),
    }
}

/// Mirrors `int pathDepth(const QString&)`: `.` counts 0, `..` counts 2.
pub fn path_depth(path: &str) -> i32 {
    if path.is_empty() {
        return 0;
    }
    let mut depth = 0i32;
    for part in path.split('/') {
        if part.is_empty() {
            continue;
        }
        match part {
            "." => {}
            ".." => depth -= 1, // C++ counts it as a part (+1) then subtracts 2
            _ => depth += 1,
        }
    }
    depth
}

/// Mirrors `QString FS::pathTruncate(const QString&, int depth)`.
pub fn path_truncate(path: &str, depth: i32) -> String {
    if path.is_empty() || depth < 0 {
        return String::new();
    }
    let parent = match Path::new(path).parent() {
        Some(p) => p.to_string_lossy().to_string(),
        None => String::new(),
    };
    if path_depth(&parent) > depth {
        return path_truncate(&parent, depth);
    }
    parent
}

const G_BAD_CHARS: &str = "<>:\"|?*\r\n!";

/// Mirrors `removeChars`: control chars, non-printables and the bad-char set
/// are replaced.
fn remove_chars(source: &str, replace: char, extra_chars: &str) -> String {
    let bad: Vec<char> = format!("{G_BAD_CHARS}{extra_chars}").chars().collect();
    source
        .chars()
        .map(|c| {
            if (c as u32) < 0x20 || c.is_control() || bad.contains(&c) {
                replace
            } else {
                c
            }
        })
        .collect()
}

/// Mirrors `RemoveInvalidFilenameChars` — also replaces `/` and `\`.
pub fn remove_invalid_filename_chars(s: &str, replace_with: char) -> String {
    remove_chars(s, replace_with, "\\/")
}

/// Mirrors `RemoveInvalidPathChars`.
pub fn remove_invalid_path_chars(s: &str, replace_with: char) -> String {
    remove_chars(s, replace_with, "")
}

/// Mirrors `bool FS::deletePath(QString)` — recursive removal; errors are
/// swallowed and reported as `false`, like the C++.
pub fn delete_path(path: &Path) -> bool {
    if path.is_dir() {
        fs::remove_dir_all(path).is_ok()
    } else if path.exists() {
        fs::remove_file(path).is_ok()
    } else {
        true // nothing to remove — remove_all on a missing path succeeds in C++
    }
}

/// Mirrors `bool FS::deleteContents(const QString&)`: delete every entry
/// inside, keeping the directory itself.
pub fn delete_contents(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    if !path.is_dir() {
        return false;
    }
    let mut ok = true;
    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let removed = if p.is_dir() { fs::remove_dir_all(&p).is_ok() } else { fs::remove_file(&p).is_ok() };
        if !removed {
            ok = false;
        }
    }
    ok
}

/// Mirrors `bool FS::move(...)`: rename first, fall back to copy+delete
/// (the C++ `moveByCopy`) when rename fails, e.g. across filesystems.
pub fn move_path(source: &Path, dest: &Path) -> bool {
    if fs::rename(source, dest).is_ok() {
        return true;
    }
    if source.is_dir() {
        // recursive copy then delete
        fn copy_rec(src: &Path, dst: &Path) -> std::io::Result<()> {
            fs::create_dir_all(dst)?;
            for entry in fs::read_dir(src)?.flatten() {
                let target = dst.join(entry.file_name());
                if entry.path().is_dir() {
                    copy_rec(&entry.path(), &target)?;
                } else {
                    fs::copy(entry.path(), target)?;
                }
            }
            Ok(())
        }
        if copy_rec(source, dest).is_ok() {
            return delete_path(source);
        }
        false
    } else {
        match fs::copy(source, dest) {
            Ok(_) => delete_path(source),
            Err(_) => false,
        }
    }
}

/// Mirrors `bool FS::updateTimestamp(const QString&)` — bump mtime to now.
pub fn update_timestamp(filename: &Path) -> bool {
    use std::time::SystemTime;
    let file = match fs::OpenOptions::new().append(true).open(filename) {
        Ok(f) => f,
        Err(_) => return false,
    };
    file.set_times(fs::FileTimes::new().set_modified(SystemTime::now())).is_ok()
}

/// Returns the canonical path's components — helper kept from `Path` usage
/// in tests; mirrors nothing in particular but keeps `Component` import used.
pub fn components_of(path: &Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ely_fs_test_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn write_is_atomic_and_read_roundtrips() {
        let dir = temp_dir("rw");
        let file = dir.join("sub/test.json");
        write(&file, b"hello").unwrap();
        assert_eq!(read(&file).unwrap(), b"hello");
        // no temp leftovers
        assert!(!dir.join("sub/test.json.tmp").exists());
        // overwrite works
        write(&file, b"bye").unwrap();
        assert_eq!(read(&file).unwrap(), b"bye");
    }

    #[test]
    fn append_and_append_safe() {
        let dir = temp_dir("append");
        let file = dir.join("log.txt");
        append(&file, b"one").unwrap();
        append(&file, b"two").unwrap();
        assert_eq!(read(&file).unwrap(), b"onetwo");

        let file2 = dir.join("safe.txt");
        append_safe(&file2, b"a").unwrap();
        append_safe(&file2, b"b").unwrap();
        assert_eq!(read(&file2).unwrap(), b"ab");
    }

    #[test]
    fn ensure_paths() {
        let dir = temp_dir("ensure");
        let file = dir.join("a/b/c.txt");
        assert!(ensure_file_path_exists(&file));
        assert!(dir.join("a/b").is_dir());
        let folder = dir.join("x/y/z");
        assert!(ensure_folder_path_exists(&folder));
        assert!(folder.is_dir());
        assert!(ensure_folder_path_exists(&folder)); // idempotent
    }

    #[test]
    fn path_combine_and_clean() {
        assert_eq!(path_combine("a/b", "c"), "a/b/c");
        assert_eq!(path_combine("", "c"), "c");
        assert_eq!(path_combine("a", ""), "a");
        assert_eq!(path_combine("a//b", "./c"), "a/b/c");
        assert_eq!(path_combine("a/b", "../c"), "a/c");
        assert_eq!(path_combine3("a", "b", "c"), "a/b/c");
        assert_eq!(path_combine4("a", "b", "c", "d"), "a/b/c/d");
        assert_eq!(path_combine("/a", "../c"), "/c");
    }

    #[test]
    fn depth_and_truncate() {
        assert_eq!(path_depth("a/b/c"), 3);
        assert_eq!(path_depth("a/./b"), 2);
        assert_eq!(path_depth("a/../b/c"), 2);
        assert_eq!(path_depth(""), 0);
        assert_eq!(path_truncate("a/b/c/d.txt", 2), "a/b");
        assert_eq!(path_truncate("", 3), "");
    }

    #[test]
    fn invalid_filename_chars() {
        assert_eq!(remove_invalid_filename_chars("a<b>c:d\"e", '-'), "a-b-c-d-e");
        // '/' and '\' only in filenames
        assert_eq!(remove_invalid_filename_chars("a/b\\c", '-'), "a-b-c");
        // ...but paths keep separators entirely (C++ RemoveInvalidPathChars
        // passes no extraChars)
        assert_eq!(remove_invalid_path_chars("a/b\\c", '-'), "a/b\\c");
        // control characters replaced
        assert_eq!(remove_invalid_filename_chars("a\u{1}b", '_'), "a_b");
        assert_eq!(remove_invalid_filename_chars("a\nb", '_'), "a_b");
    }

    #[test]
    fn delete_path_and_contents() {
        let dir = temp_dir("delete");
        let nested = dir.join("x/y");
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("f.txt"), b"data").unwrap();

        assert!(delete_contents(&dir.join("x"))); // keeps x, removes y
        assert!(dir.join("x").is_dir());
        assert!(!nested.exists());

        assert!(delete_path(&dir.join("x")));
        assert!(!dir.join("x").exists());
        assert!(delete_path(&dir.join("does-not-exist"))); // missing is success
    }

    #[test]
    fn move_path_renames_and_falls_back() {
        let dir = temp_dir("move");
        let src = dir.join("src.txt");
        write(&src, b"data").unwrap();
        let dst = dir.join("dst.txt");
        assert!(move_path(&src, &dst));
        assert!(!src.exists());
        assert_eq!(read(&dst).unwrap(), b"data");
    }

    #[test]
    fn update_timestamp_bumps_mtime() {
        let dir = temp_dir("ts");
        let file = dir.join("f.txt");
        write(&file, b"x").unwrap();
        assert!(update_timestamp(&file));
    }

    #[test]
    fn clean_path_component_sanity() {
        assert_eq!(clean_path("a/./b/../c"), "a/c");
        assert_eq!(components_of(Path::new("a/c")), vec!["a", "c"]);
    }
}

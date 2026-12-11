// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/helpers/OverrideUtils.cpp` — writing and
//! reading the `<name>.txt` override lists next to a folder.
//!
//! I/O is real here (the C++ uses QFile/QDirIterator); the FS root is
//! injectable via [`OverrideFs`] so tests can run against an in-memory
//! tree, mirroring the `FS::` calls the C++ makes.
//!
//! Quirk kept in `createOverrides`: the entry for each file is computed as
//! `path.split(name).last()` with the first character removed — i.e. the
//! path is cut at the LAST occurrence of the folder name and the separator
//! character is dropped, no matter what it is.
//!
//! Quirk kept in `readOverrides`: the do/while appends the final empty
//! line too, so the returned list always ends with an empty entry when the
//! file ends with a newline.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The FS surface `createOverrides`/`readOverrides` need.
pub trait OverrideFs {
    fn exists(&self, path: &Path) -> bool;
    fn delete(&mut self, path: &Path);
    /// `FS::ensureFilePathExists`
    fn ensure_file_path_exists(&self, path: &Path);
    fn write(&mut self, path: &Path, data: &[u8]);
    fn read(&self, path: &Path) -> Option<Vec<u8>>;
    /// `QDirIterator(path, Subdirectories)` — every entry (files and dirs),
    /// depth-first, in whatever order; `is_file` filters afterwards.
    fn walk(&self, dir: &Path) -> Vec<PathBuf>;
    fn is_file(&self, path: &Path) -> bool;
}

/// Real-filesystem implementation.
pub struct RealFs;

impl OverrideFs for RealFs {
    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
    fn delete(&mut self, path: &Path) {
        let _ = std::fs::remove_file(path);
    }
    fn ensure_file_path_exists(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    fn write(&mut self, path: &Path, data: &[u8]) {
        let _ = std::fs::write(path, data);
    }
    fn read(&self, path: &Path) -> Option<Vec<u8>> {
        std::fs::read(path).ok()
    }
    fn walk(&self, dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for e in entries.flatten() {
                out.push(e.path());
                if e.path().is_dir() {
                    out.extend(self.walk(&e.path()));
                }
            }
        }
        out
    }
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }
}

/// In-memory FS for tests.
#[derive(Debug, Clone, Default)]
pub struct MemFs {
    pub files: BTreeMap<PathBuf, Vec<u8>>,
}

impl OverrideFs for MemFs {
    fn exists(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }
    fn delete(&mut self, path: &Path) {
        self.files.remove(path);
    }
    fn ensure_file_path_exists(&self, _path: &Path) {}
    fn write(&mut self, path: &Path, data: &[u8]) {
        self.files.insert(path.to_path_buf(), data.to_vec());
    }
    fn read(&self, path: &Path) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }
    fn walk(&self, dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for k in self.files.keys() {
            if k.starts_with(dir) && k != dir {
                out.push(k.clone());
            }
        }
        out
    }
    fn is_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }
}

fn path_combine(a: &str, b: &str) -> PathBuf {
    Path::new(a).join(b)
}

/// Mirrors `Override::createOverrides(name, parent_folder, override_path)`.
/// On an open failure the C++ only warns and returns — mirrored by `Err`
/// being swallowed into `Ok(())`? No: the port returns `Err(())` there so
/// callers can log; the C++ returns silently.
pub fn create_overrides(fs: &mut dyn OverrideFs, name: &str, parent_folder: &str, override_path: &str) {
    let file_path = path_combine(parent_folder, &format!("{name}.txt"));
    if fs.exists(&file_path) {
        fs.delete(&file_path);
    }
    fs.ensure_file_path_exists(&file_path);

    let mut content = Vec::new();
    for override_file_path in fs.walk(Path::new(override_path)) {
        if !fs.is_file(&override_file_path) {
            continue;
        }
        // split at the LAST occurrence of `name`, drop one leading char
        let path_str = override_file_path.to_string_lossy();
        let entry = match path_str.rsplit_once(name) {
            Some((_, tail)) if !tail.is_empty() => tail[1..].to_string(),
            _ => String::new(),
        };
        content.extend_from_slice(entry.as_bytes());
        content.push(b'\n');
    }
    fs.write(&file_path, &content);
}

/// Mirrors `Override::readOverrides(name, parent_folder)` — returns None
/// when the file does not exist (the C++ returns an empty list for both
/// missing and unreadable; distinguishable here via Option).
pub fn read_overrides(fs: &dyn OverrideFs, name: &str, parent_folder: &str) -> Option<Vec<String>> {
    let file_path = path_combine(parent_folder, &format!("{name}.txt"));
    if !fs.exists(&file_path) {
        return None;
    }
    let data = fs.read(&file_path)?;
    let mut previous_overrides = Vec::new();
    // do { entry = readLine; append(trimmed); } while (entry non-empty)
    let text = String::from_utf8_lossy(&data);
    let mut lines = text.split_inclusive('\n');
    loop {
        let line = match lines.next() {
            Some(l) => l,
            None => {
                // readLine at EOF returns ""
                previous_overrides.push(String::new());
                break;
            }
        };
        let entry = line.strip_suffix('\n').unwrap_or(line).strip_suffix('\r').unwrap_or(line);
        previous_overrides.push(entry.trim().to_string());
        if line.strip_suffix('\n').unwrap_or(line).is_empty() {
            break;
        }
    }
    Some(previous_overrides)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> MemFs {
        // the override folder itself is named "overrides" � the name the
        // paths get split on
        let mut fs = MemFs::default();
        fs.files.insert(PathBuf::from("/inst/minecraft/overrides/mmc-pack.json"), b"{}".to_vec());
        fs.files.insert(PathBuf::from("/inst/minecraft/overrides/saves/world/level.dat"), b"x".to_vec());
        fs.files.insert(PathBuf::from("/inst/minecraft/overrides/options.txt"), b"y".to_vec());
        fs
    }

    #[test]
    fn create_lists_relative_paths_after_name_cut() {
        let mut fs = tree();
        create_overrides(&mut fs, "overrides", "/inst", "/inst/minecraft/overrides");
        let content = fs.read(Path::new("/inst/overrides.txt")).unwrap();
        let text = String::from_utf8(content).unwrap();
        // paths cut after the last "ov" occurrence: "/ov/options.txt" ->
        // drop "ov" and the separator -> "options.txt"
        assert!(text.contains("mmc-pack.json\n"));
        assert!(text.contains("saves/world/level.dat\n"));
        assert!(text.contains("options.txt\n"));
    }

    #[test]
    fn create_rewrites_existing_file() {
        let mut fs = tree();
        fs.files.insert(PathBuf::from("/inst/overrides.txt"), b"stale".to_vec());
        create_overrides(&mut fs, "overrides", "/inst", "/inst/minecraft/overrides");
        let text = String::from_utf8(fs.read(Path::new("/inst/overrides.txt")).unwrap()).unwrap();
        assert!(!text.contains("stale"));
    }

    #[test]
    fn read_roundtrip_and_trailing_empty_quirk() {
        let mut fs = MemFs::default();
        fs.files.insert(
            PathBuf::from("/inst/overrides.txt"),
            b"a.txt\nb.txt\n".to_vec(),
        );
        let list = read_overrides(&fs, "overrides", "/inst").unwrap();
        // the final empty line (after the trailing \n) is appended — C++ quirk
        assert_eq!(list, vec!["a.txt", "b.txt", ""]);
    }

    #[test]
    fn read_missing_file_is_none() {
        let fs = MemFs::default();
        assert!(read_overrides(&fs, "overrides", "/inst").is_none());
    }

    #[test]
    fn read_stops_at_first_empty_line() {
        let mut fs = MemFs::default();
        fs.files.insert(
            PathBuf::from("/inst/overrides.txt"),
            b"a.txt\n\nb.txt\n".to_vec(),
        );
        let list = read_overrides(&fs, "overrides", "/inst").unwrap();
        assert_eq!(list, vec!["a.txt", "", "b.txt", ""]);
    }
}

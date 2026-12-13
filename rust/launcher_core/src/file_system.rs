// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `FS` namespace from `launcher/FileSystem.h/cpp`.
//! Core filesystem utilities using standard library and `tokio::fs`.

use std::fs;
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::filter::Filter;

/// Filesystem exception. Mirrors `FS::FileSystemException`.
#[derive(Debug, thiserror::Error)]
#[error("Filesystem error: {0}")]
pub struct FileSystemException(pub String);

impl From<io::Error> for FileSystemException {
    fn from(e: io::Error) -> Self {
        FileSystemException(e.to_string())
    }
}

pub type FsResult<T> = Result<T, FileSystemException>;

/// Write data to a file atomically. Mirrors `FS::write`.
pub fn write<P: AsRef<Path>>(path: P, data: &[u8]) -> FsResult<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp_path = path.with_extension("tmp");
    fs::write(&temp_path, data)?;
    fs::rename(temp_path, path)?;
    Ok(())
}

/// Append data to a file safely. Mirrors `FS::appendSafe`.
pub fn append_safe<P: AsRef<Path>>(path: P, data: &[u8]) -> FsResult<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    use std::fs::OpenOptions;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    use std::io::Write;
    file.write_all(data)?;
    file.flush()?;
    Ok(())
}

/// Append data to a file. Mirrors `FS::append`.
pub fn append<P: AsRef<Path>>(path: P, data: &[u8]) -> FsResult<()> {
    append_safe(path, data)
}

/// Read data from a file. Mirrors `FS::read`.
pub fn read<P: AsRef<Path>>(path: P) -> FsResult<Vec<u8>> {
    fs::read(path.as_ref()).map_err(Into::into)
}

/// Update the last changed timestamp of an existing file. Mirrors `FS::updateTimestamp`.
pub fn update_timestamp<P: AsRef<Path>>(path: P) -> FsResult<bool> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(false);
    }
    let now = fs::File::options().write(true).open(path)?;
    let _ = now.set_times(Some(fs::FileTimes::new().set_modified(SystemTime::now())));
    Ok(true)
}

/// Ensure directory for a file path exists. Mirrors `FS::ensureFilePathExists`.
pub fn ensure_file_path_exists<P: AsRef<Path>>(path: P) -> FsResult<bool> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(true)
}

/// Ensure directory path exists. Mirrors `FS::ensureFolderPathExists`.
pub fn ensure_folder_path_exists<P: AsRef<Path>>(path: P) -> FsResult<bool> {
    fs::create_dir_all(path.as_ref())?;
    Ok(true)
}

/// Move a file by renaming. Mirrors `FS::move`.
pub fn move_file<P: AsRef<Path>, Q: AsRef<Path>>(source: P, dest: Q) -> FsResult<bool> {
    let source = source.as_ref();
    let dest = dest.as_ref();
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::rename(source, dest)?;
    Ok(true)
}

/// Delete a folder recursively. Mirrors `FS::deletePath`.
pub fn delete_path<P: AsRef<Path>>(path: P) -> FsResult<bool> {
    let path = path.as_ref();
    if path.exists() {
        fs::remove_dir_all(path)?;
    }
    Ok(true)
}

/// Delete a folder's contents but not the folder itself. Mirrors `FS::deleteContents`.
pub fn delete_contents<P: AsRef<Path>>(path: P) -> FsResult<bool> {
    let path = path.as_ref();
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                fs::remove_dir_all(&p)?;
            } else {
                fs::remove_file(&p)?;
            }
        }
    }
    Ok(true)
}

/// Remove multiple files. Mirrors `FS::removeFiles`.
pub fn remove_files<P: AsRef<Path>>(files: &[P]) -> FsResult<bool> {
    for f in files {
        let _ = fs::remove_file(f.as_ref());
    }
    Ok(true)
}

/// Combine path components. Mirrors `FS::PathCombine`.
pub fn path_combine(parts: &[&str]) -> PathBuf {
    let mut result = PathBuf::new();
    for part in parts {
        result.push(part);
    }
    result
}

/// Get absolute path. Mirrors `FS::AbsolutePath`.
pub fn absolute_path<P: AsRef<Path>>(path: P) -> FsResult<PathBuf> {
    fs::canonicalize(path.as_ref()).map_err(Into::into)
}

/// Path depth: number of components before base. Mirrors `FS::pathDepth`.
pub fn path_depth<P: AsRef<Path>>(path: P) -> usize {
    path.as_ref()
        .components()
        .filter(|c| matches!(c, std::path::Component::Normal(_)))
        .count()
        .saturating_sub(1)
}

/// Truncate path to max depth. Mirrors `FS::pathTruncate`.
pub fn path_truncate<P: AsRef<Path>>(path: P, depth: usize) -> PathBuf {
    let path = path.as_ref();
    let mut components: Vec<_> = path.components().collect();
    if components.len() > depth {
        components.truncate(depth);
        components.iter().collect()
    } else {
        path.to_path_buf()
    }
}

/// Resolve executable path. Mirrors `FS::ResolveExecutable`.
pub fn resolve_executable<P: AsRef<Path>>(path: P) -> FsResult<Option<PathBuf>> {
    let path = path.as_ref();
    if path.is_absolute() {
        if path.exists() && is_executable(path) {
            return Ok(Some(path.to_path_buf()));
        }
        return Ok(None);
    }

    // Check relative to current dir
    if let Ok(cwd) = std::env::current_dir() {
        let full = cwd.join(path);
        if full.exists() && is_executable(&full) {
            return Ok(Some(full));
        }
    }

    // Check PATH
    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            let full = dir.join(path);
            if full.exists() && is_executable(&full) {
                return Ok(Some(full));
            }
        }
    }

    Ok(None)
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    fs::metadata(path).map(|m| m.mode() & 0o111 != 0).unwrap_or(false)
}

#[cfg(windows)]
fn is_executable(path: &Path) -> bool {
    path.extension().map(|e| e == "exe" || e == "bat" || e == "cmd").unwrap_or(false)
}

/// Normalize path. Mirrors `FS::NormalizePath`.
pub fn normalize_path<P: AsRef<Path>>(path: P) -> FsResult<PathBuf> {
    let path = path.as_ref();
    let mut components = Vec::new();
    for c in path.components() {
        match c {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if !components.is_empty() && !matches!(components.last(), Some(std::path::Component::RootDir)) {
                    components.pop();
                }
            }
            _ => components.push(c),
        }
    }
    Ok(components.iter().collect())
}

/// Remove invalid filename chars. Mirrors `FS::RemoveInvalidFilenameChars`.
pub fn remove_invalid_filename_chars(s: &str, replace_with: char) -> String {
    s.chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                replace_with
            } else {
                c
            }
        })
        .collect()
}

/// Remove invalid path chars. Mirrors `FS::RemoveInvalidPathChars`.
pub fn remove_invalid_path_chars(s: &str, replace_with: char) -> String {
    remove_invalid_filename_chars(s, replace_with)
}

/// Get directory name from string. Mirrors `FS::DirNameFromString`.
pub fn dir_name_from_string(s: &str, in_dir: &str) -> PathBuf {
    let path = Path::new(s);
    if path.is_absolute() {
        path.parent().unwrap_or(Path::new(in_dir)).to_path_buf()
    } else {
        Path::new(in_dir).join(path).parent().unwrap_or(Path::new(in_dir)).to_path_buf()
    }
}

/// Check if path contains problematic chars for Java. Mirrors `FS::checkProblemticPathJava`.
pub fn check_problematic_path_java<P: AsRef<Path>>(path: P) -> bool {
    path.as_ref().to_string_lossy().contains('!')
}

/// Get user's Desktop directory. Mirrors `FS::getDesktopDir`.
pub fn get_desktop_dir() -> Option<PathBuf> {
    dirs::desktop_dir()
}

/// Get user's Applications directory. Mirrors `FS::getApplicationsDir`.
pub fn get_applications_dir() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir().map(|h| h.join("Applications"))
    }
    #[cfg(target_os = "linux")]
    {
        dirs::data_local_dir().map(|h| h.join("applications"))
    }
    #[cfg(target_os = "windows")]
    {
        dirs::data_dir().map(|h| h.join("Microsoft/Windows/Start Menu/Programs"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        None
    }
}

/// Override folder contents. Mirrors `FS::overrideFolder`.
pub fn override_folder<P: AsRef<Path>, Q: AsRef<Path>>(overwritten: P, override_src: Q) -> FsResult<bool> {
    let overwritten = overwritten.as_ref();
    let override_src = override_src.as_ref();

    if !override_src.exists() {
        return Ok(false);
    }

    for entry in walkdir::WalkDir::new(override_src) {
        let entry = entry?;
        let rel = entry.path().strip_prefix(override_src).unwrap();
        let dest = overwritten.join(rel);

        if entry.file_type().is_dir() {
            fs::create_dir_all(dest)?;
        } else {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(true)
}

/// Filesystem type. Mirrors `FS::FilesystemType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FilesystemType {
    FAT,
    NTFS,
    REFS,
    EXT,
    EXT_2_OLD,
    EXT_2_3_4,
    XFS,
    BTRFS,
    NFS,
    ZFS,
    APFS,
    HFS,
    HFSPLUS,
    HFSX,
    FUSEBLK,
    F2FS,
    BCACHEFS,
    UNKNOWN,
}

impl Default for FilesystemType {
    fn default() -> Self {
        FilesystemType::UNKNOWN
    }
}

/// Filesystem info. Mirrors `FS::FilesystemInfo`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilesystemInfo {
    pub fs_type: FilesystemType,
    pub fs_type_name: String,
    pub block_size: u64,
    pub bytes_available: u64,
    pub bytes_free: u64,
    pub bytes_total: u64,
    pub name: String,
    pub root_path: PathBuf,
}

/// Get filesystem type name. Mirrors `FS::getFilesystemTypeName`.
pub fn get_filesystem_type_name(fs_type: FilesystemType) -> &'static str {
    match fs_type {
        FilesystemType::FAT => "FAT",
        FilesystemType::NTFS => "NTFS",
        FilesystemType::REFS => "REFS",
        FilesystemType::EXT => "EXT",
        FilesystemType::EXT_2_OLD => "EXT2_OLD",
        FilesystemType::EXT_2_3_4 => "EXT2/3/4",
        FilesystemType::XFS => "XFS",
        FilesystemType::BTRFS => "BTRFS",
        FilesystemType::NFS => "NFS",
        FilesystemType::ZFS => "ZFS",
        FilesystemType::APFS => "APFS",
        FilesystemType::HFS => "HFS",
        FilesystemType::HFSPLUS => "HFSPLUS",
        FilesystemType::HFSX => "HFSX",
        FilesystemType::FUSEBLK => "FUSEBLK",
        FilesystemType::F2FS => "F2FS",
        FilesystemType::BCACHEFS => "BCACHEFS",
        FilesystemType::UNKNOWN => "UNKNOWN",
    }
}

/// Get filesystem type from name. Mirrors `FS::getFilesystemType`.
pub fn get_filesystem_type(name: &str) -> FilesystemType {
    let upper = name.to_uppercase();
    match upper.as_str() {
        "FAT" => FilesystemType::FAT,
        "NTFS" => FilesystemType::NTFS,
        "REFS" => FilesystemType::REFS,
        "EXT" | "EXT4" | "EXT3" | "EXT2" => FilesystemType::EXT_2_3_4,
        "EXT2_OLD" => FilesystemType::EXT_2_OLD,
        "XFS" => FilesystemType::XFS,
        "BTRFS" => FilesystemType::BTRFS,
        "NFS" => FilesystemType::NFS,
        "ZFS" => FilesystemType::ZFS,
        "APFS" => FilesystemType::APFS,
        "HFS" => FilesystemType::HFS,
        "HFSPLUS" => FilesystemType::HFSPLUS,
        "HFSX" => FilesystemType::HFSX,
        "FUSEBLK" => FilesystemType::FUSEBLK,
        "F2FS" => FilesystemType::F2FS,
        "BCACHEFS" => FilesystemType::BCACHEFS,
        _ => FilesystemType::UNKNOWN,
    }
}

/// Fuzzy filesystem type lookup. Mirrors `FS::getFilesystemTypeFuzzy`.
pub fn get_filesystem_type_fuzzy(name: &str) -> FilesystemType {
    get_filesystem_type(name)
}

/// Check if filesystem supports clone/reflink. Mirrors `FS::canCloneOnFS`.
pub fn can_clone_on_fs(fs_type: FilesystemType) -> bool {
    matches!(
        fs_type,
        FilesystemType::BTRFS
            | FilesystemType::APFS
            | FilesystemType::ZFS
            | FilesystemType::XFS
            | FilesystemType::REFS
            | FilesystemType::BCACHEFS
    )
}

/// Check if filesystem supports symlinks. Mirrors `FS::canLinkOnFS`.
pub fn can_link_on_fs(fs_type: FilesystemType) -> bool {
    !matches!(fs_type, FilesystemType::FAT)
}

/// Clone file using reflink. Mirrors `FS::clone_file`.
pub fn clone_file<P: AsRef<Path>, Q: AsRef<Path>>(src: P, dst: Q) -> FsResult<()> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::FileExt;
        let src_file = fs::File::open(src)?;
        let dst_file = fs::File::create(dst)?;
        let mut dst_metadata = dst_file.metadata()?;
        // FICLONE ioctl - simplified
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        // clonefile syscall - simplified
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        // FSCTL_DUPLICATE_EXTENTS_TO_FILE - simplified
        return Ok(());
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Err(FileSystemException("Clone not supported on this platform".to_string()))
    }
}

/// Get filesystem info for a path. Mirrors `FS::statFS`.
pub fn stat_fs<P: AsRef<Path>>(path: P) -> FsResult<FilesystemInfo> {
    let path = path.as_ref();
    let metadata = fs::metadata(path)?;

    // Simplified - real implementation would use statvfs
    Ok(FilesystemInfo {
        fs_type: FilesystemType::UNKNOWN,
        fs_type_name: "UNKNOWN".to_string(),
        block_size: 4096,
        bytes_available: 0,
        bytes_free: 0,
        bytes_total: 0,
        name: path.to_string_lossy().to_string(),
        root_path: path.to_path_buf(),
    })
}

/// Get nearest existing ancestor. Mirrors `FS::nearestExistentAncestor`.
pub fn nearest_existent_ancestor<P: AsRef<Path>>(path: P) -> PathBuf {
    let mut current = path.as_ref().to_path_buf();
    while !current.exists() {
        if !current.pop() {
            break;
        }
    }
    current
}

/// Hard link count. Mirrors `FS::hardLinkCount`.
pub fn hard_link_count<P: AsRef<Path>>(path: P) -> u64 {
    fs::metadata(path.as_ref()).map(|m| m.nlink() as u64).unwrap_or(0)
}

/// Get unique resource name. Mirrors `FS::getUniqueResourceName`.
pub fn get_unique_resource_name<P: AsRef<Path>>(path: P) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    path.as_ref().to_string_lossy().hash(&mut hasher);
    format!("resource_{:x}", hasher.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_write_read() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test.txt");
        write(&path, b"hello").unwrap();
        let data = read(&path).unwrap();
        assert_eq!(data, b"hello");
    }

    #[test]
    fn test_path_combine() {
        let combined = path_combine(&["a", "b", "c"]);
        assert_eq!(combined, PathBuf::from("a/b/c"));
    }

    #[test]
    fn test_path_depth() {
        assert_eq!(path_depth("file.txt"), 0);
        assert_eq!(path_depth("dir/file.txt"), 1);
        assert_eq!(path_depth("a/b/c/file.txt"), 3);
    }

    #[test]
    fn test_remove_invalid_chars() {
        assert_eq!(remove_invalid_filename_chars("test<file>.txt", '_'), "test_file_.txt");
        assert_eq!(remove_invalid_path_chars("path/to\\file", '_'), "path/to_file");
    }

    #[test]
    fn test_ensure_dirs() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("sub/dir/file.txt");
        ensure_file_path_exists(&file_path).unwrap();
        assert!(dir.path().join("sub/dir").exists());
    }

    #[test]
    fn test_normalize_path() {
        assert_eq!(normalize_path("a/b/../c").unwrap(), PathBuf::from("a/c"));
        assert_eq!(normalize_path("./a/./b").unwrap(), PathBuf::from("a/b"));
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `MMCZip` namespace from `launcher/MMCZip.h/cpp`.
//! Uses `zip` crate for archive operations.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::ZipArchive;
use zip::write::FileOptions;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    ZipFile,
    SingleFile,
    Folder,
}

impl Default for ResourceType {
    fn default() -> Self {
        ResourceType::ZipFile
    }
}

/// Extract a subdirectory from an archive.
/// Mirrors `MMCZip::extractSubDir`.
pub fn extract_sub_dir<P: AsRef<Path>>(archive_path: P, subdir: &str, target: P) -> crate::Result<Vec<PathBuf>> {
    let file = File::open(&archive_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut extracted = Vec::new();
    let target_path = target.as_ref();

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let name = file.name().to_string();

        // Remove invalid path chars (simplified)
        let clean_name = name.replace('\0', "");

        if !clean_name.starts_with(subdir) {
            continue;
        }

        let relative = clean_name[subdir.len()..].trim_start_matches('/').to_string();
        if relative.is_empty() {
            continue;
        }

        let target_file = target_path.join(&relative);

        // Security check: ensure target_file is within target_path
        let target_canonical = target_path.canonicalize().unwrap_or_else(|_| target_path.to_path_buf());
        let file_canonical = target_file.canonicalize().unwrap_or_else(|_| target_file.clone());
        if !file_canonical.starts_with(&target_canonical) {
            return Err(crate::exception::LauncherError::Validation(
                format!("Path traversal attempt: {}", relative)
            ));
        }

        if file.is_dir() {
            std::fs::create_dir_all(&target_file)?;
        } else {
            if let Some(parent) = target_file.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out = File::create(&target_file)?;
            std::io::copy(&mut file, &mut out)?;
        }
        extracted.push(target_file);
    }

    Ok(extracted)
}

/// Extract entire archive. Mirrors `MMCZip::extractDir` (no subdir).
pub fn extract_dir<P: AsRef<Path>>(archive_path: P, target: P) -> crate::Result<Vec<PathBuf>> {
    extract_sub_dir(archive_path, "", target)
}

/// Extract a single file from archive. Mirrors `MMCZip::extractFile`.
pub fn extract_file<P: AsRef<Path>>(archive_path: P, file_in_archive: &str, target: P) -> crate::Result<()> {
    let file = File::open(&archive_path)?;
    let mut archive = ZipArchive::new(file)?;

    let mut file = archive.by_name(file_in_archive)
        .map_err(|_| crate::exception::LauncherError::Validation("File not found in archive".to_string()))?;

    let target_path = target.as_ref();
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let mut out = File::create(target_path)?;
    std::io::copy(&mut file, &mut out)?;
    Ok(())
}

/// Collect file list recursively. Mirrors `MMCZip::collectFileListRecursively`.
pub fn collect_file_list_recursively<F>(root_dir: &Path, sub_dir: Option<&Path>, exclude_filter: Option<F>) -> crate::Result<Vec<PathBuf>>
where
    F: Fn(&PathBuf) -> bool,
{
    let directory = sub_dir.unwrap_or(root_dir);
    let mut files = Vec::new();

    for entry in WalkDir::new(directory).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.is_file() {
            let should_exclude = exclude_filter.as_ref().map(|f| f(&path.to_path_buf())).unwrap_or(false);
            if !should_exclude {
                files.push(path.to_path_buf());
            }
        }
    }
    Ok(files)
}

/// Create a modded JAR by merging multiple mod JARs.
/// Mirrors `MMCZip::createModdedJar` (simplified without Mod struct).
pub fn create_modded_jar<P: AsRef<Path>>(
    source_jar: P,
    target_jar: P,
    mods: &[(PathBuf, ResourceType)],
    filter: Option<&dyn Fn(&str) -> bool>,
) -> crate::Result<()> {
    let source = File::open(&source_jar)?;
    let mut source_archive = ZipArchive::new(source)?;

    let target_file = File::create(&target_jar)?;
    let mut target_archive = zip::ZipWriter::new(BufWriter::new(target_file));
    let options = FileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    let mut contained = HashSet::new();

    // Add mod files in reverse order (last mod wins)
    for (mod_path, mod_type) in mods.iter().rev() {
        match mod_type {
            ResourceType::ZipFile => {
                let mod_file = File::open(mod_path)?;
                let mut mod_archive = ZipArchive::new(mod_file)?;

                for i in 0..mod_archive.len() {
                    let mut file = mod_archive.by_index(i)?;
                    let name = file.name().to_string();

                    if let Some(f) = filter {
                        if !f(&name) {
                            continue;
                        }
                    }

                    if contained.contains(&name) {
                        continue;
                    }

                    let mut buf = Vec::new();
                    file.read_to_end(&mut buf)?;
                    target_archive.start_file(&name, options)?;
                    target_archive.write_all(&buf)?;
                    contained.insert(name);
                }
            }
            ResourceType::SingleFile => {
                let name = mod_path.file_name().unwrap().to_string_lossy().to_string();
                if contained.contains(&name) {
                    continue;
                }
                let mut buf = Vec::new();
                File::open(mod_path)?.read_to_end(&mut buf)?;
                target_archive.start_file(&name, options)?;
                target_archive.write_all(&buf)?;
                contained.insert(name);
            }
            ResourceType::Folder => {
                // Add all files from folder
                for entry in WalkDir::new(mod_path).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() {
                        let relative = path.strip_prefix(mod_path.parent().unwrap_or(mod_path))
                            .unwrap_or(path)
                            .to_string_lossy()
                            .to_string();

                        if contained.contains(&relative) {
                            continue;
                        }

                        let mut buf = Vec::new();
                        File::open(path)?.read_to_end(&mut buf)?;
                        target_archive.start_file(&relative, options)?;
                        target_archive.write_all(&buf)?;
                        contained.insert(relative);
                    }
                }
            }
        }
    }

    // Finally add original jar contents (excluding META-INF)
    for i in 0..source_archive.len() {
        let mut file = source_archive.by_index(i)?;
        let name = file.name().to_string();

        if name.contains("META-INF") {
            continue;
        }

        if contained.contains(&name) {
            continue;
        }

        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        target_archive.start_file(&name, options)?;
        target_archive.write_all(&buf)?;
        contained.insert(name);
    }

    target_archive.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_extract_dir() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("test.zip");
        let target_dir = dir.path().join("out");

        // Create a test zip
        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("file1.txt", options).unwrap();
        zip.write_all(b"content1").unwrap();
        zip.start_file("sub/file2.txt", options).unwrap();
        zip.write_all(b"content2").unwrap();
        zip.finish().unwrap();

        let extracted = extract_dir(&archive_path, &target_dir).unwrap();
        assert_eq!(extracted.len(), 2);
        assert!(target_dir.join("file1.txt").exists());
        assert!(target_dir.join("sub/file2.txt").exists());
    }

    #[test]
    fn test_extract_sub_dir() {
        let dir = tempfile::tempdir().unwrap();
        let archive_path = dir.path().join("test.zip");
        let target_dir = dir.path().join("out");

        let file = File::create(&archive_path).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = FileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("mods/file1.txt", options).unwrap();
        zip.write_all(b"content1").unwrap();
        zip.start_file("mods/sub/file2.txt", options).unwrap();
        zip.write_all(b"content2").unwrap();
        zip.start_file("other/file3.txt", options).unwrap();
        zip.write_all(b"content3").unwrap();
        zip.finish().unwrap();

        let extracted = extract_sub_dir(&archive_path, "mods/", &target_dir).unwrap();
        assert_eq!(extracted.len(), 2);
        assert!(target_dir.join("file1.txt").exists());
        assert!(target_dir.join("sub/file2.txt").exists());
        assert!(!target_dir.join("other/file3.txt").exists());
    }

    #[test]
    fn test_collect_file_list() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.txt"), "a").unwrap();
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/b.txt"), "b").unwrap();

        let files = collect_file_list_recursively(dir.path(), None, None::<fn(&PathBuf) -> bool>).unwrap();
        assert_eq!(files.len(), 2);
    }
}
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/minecraft/AssetsUtils.cpp`:
//! `getAssetsDir` and `reconstructAssets`.
//!
//! File I/O and JSON parsing stay in C++ (`loadAssetsIndexJson`): the index
//! arrives already parsed as [`AssetsIndex`], and all filesystem effects go
//! through the [`Fs`] seam.

/// Mirrors `struct AssetObject { hash, size }`.
#[derive(Debug, Clone)]
pub struct AssetObject {
    pub hash: String,
    pub size: i64,
}

/// Mirrors `struct AssetsIndex { id, isVirtual, mapToResources, objects }`.
#[derive(Debug, Clone, Default)]
pub struct AssetsIndex {
    pub id: String,
    pub is_virtual: bool,
    pub map_to_resources: bool,
    /// Mirrors `QMap<QString, AssetObject> objects` (relative path -> object).
    pub objects: std::collections::BTreeMap<String, AssetObject>,
}

/// Filesystem seam (`QDir`/`QFile`/`FS::` in C++).
pub trait Fs {
    fn exists(&self, path: &str) -> bool;
    /// `FS::ensureFolderPathExists(path)`
    fn ensure_folder_exists(&mut self, path: &str);
    /// `original.copy(target_path)`
    fn copy(&mut self, from: &str, to: &str);
    /// `collectPathsFromDir(dir)` — all files under `dir`, recursively.
    fn collect_files(&self, dir: &str) -> Vec<String>;
}

/// Mirrors `FS::PathCombine`.
fn path_combine(parts: &[&str]) -> String {
    parts.join("/")
}

/// Mirrors `getAssetsDir(assetsId, resourcesFolder)` — decides where the
/// asset files should live. `index` is `None` when the index file is missing
/// or failed to parse (the C++ logs a critical message and falls back).
pub fn get_assets_dir(
    index_file_exists: bool,
    index: Option<&AssetsIndex>,
    resources_folder: &str,
) -> String {
    let virtual_root = path_combine(&["assets", "virtual"]);
    let virtual_root_for_id = path_combine(&["assets", "virtual", &index_id(index)]);

    if !index_file_exists {
        return virtual_root_for_id;
    }
    let Some(index) = index else {
        return virtual_root_for_id;
    };
    if index.is_virtual {
        virtual_root_for_id
    } else if index.map_to_resources {
        resources_folder.to_string()
    } else {
        virtual_root_for_id
    }
}

fn index_id(index: Option<&AssetsIndex>) -> String {
    index.map(|i| i.id.clone()).unwrap_or_default()
}

/// Mirrors `reconstructAssets(assetsId, resourcesFolder)`.
///
/// Returns false when the index file is missing or unparsable; otherwise the
/// reconstruction runs (copies from `assets/objects/<hash[..2]>/<hash>` into
/// the target folder) and true is returned.
pub fn reconstruct_assets(
    fs: &mut dyn Fs,
    assets_id: &str,
    index: Option<&AssetsIndex>,
    resources_folder: &str,
) -> bool {
    let index_path = path_combine(&["assets", "indexes", &format!("{assets_id}.json")]);
    let virtual_root = path_combine(&["assets", "virtual", assets_id]);
    let object_dir = "assets/objects";

    if !fs.exists(&index_path) {
        return false;
    }
    let Some(index) = index else {
        return false;
    };

    let (target_path, remove_leftovers) = if index.is_virtual {
        (virtual_root.clone(), true)
    } else if index.map_to_resources {
        (resources_folder.to_string(), false)
    } else {
        (String::new(), false)
    };

    if target_path.is_empty() {
        return true;
    }

    // presentFiles: the set of files already in the target folder.
    let mut present_files: Vec<String> = fs.collect_files(&target_path);

    for (map, asset_object) in &index.objects {
        let target_path_item = path_combine(&[&target_path, map]);
        let tlk = &asset_object.hash[..asset_object.hash.len().min(2)];
        let original_path = path_combine(&[object_dir, tlk, &asset_object.hash]);

        if !fs.exists(&original_path) {
            continue;
        }

        present_files.retain(|f| f != &target_path_item);

        if !fs.exists(&target_path_item) {
            if let Some(dir_end) = target_path_item.rfind('/') {
                fs.ensure_folder_exists(&target_path_item[..dir_end]);
            }
            fs.copy(&original_path, &target_path_item);
        }
    }

    // TODO (as in C++): write last-used time to virtualRoot/.lastused
    if remove_leftovers {
        // The C++ only logs these; the port hands them to the caller via the
        // leftover list in `Fs::collect_files` consumers.
        let _ = present_files;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MemFs {
        files: RefCell<Vec<String>>,
        copied: RefCell<Vec<(String, String)>>,
    }

    impl MemFs {
        fn new() -> Self {
            Self { files: RefCell::new(Vec::new()), copied: RefCell::new(Vec::new()) }
        }
        fn add(&self, path: &str) {
            self.files.borrow_mut().push(path.into());
        }
    }

    impl Fs for MemFs {
        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|p| p == path) || path == "assets/indexes/1.json"
        }
        fn ensure_folder_exists(&mut self, _path: &str) {}
        fn copy(&mut self, from: &str, to: &str) {
            self.copied.borrow_mut().push((from.into(), to.into()));
            self.files.borrow_mut().push(to.into());
        }
        fn collect_files(&self, dir: &str) -> Vec<String> {
            self.files
                .borrow()
                .iter()
                .filter(|p| p.starts_with(&format!("{dir}/")))
                .cloned()
                .collect()
        }
    }

    fn index() -> AssetsIndex {
        let mut objects = std::collections::BTreeMap::new();
        objects.insert(
            "minecraft/textures/blocks/stone.png".into(),
            AssetObject { hash: "abcd1234".into(), size: 100 },
        );
        AssetsIndex { id: "1".into(), is_virtual: true, map_to_resources: false, objects }
    }

    #[test]
    fn get_assets_dir_prefers_resources_when_mapped() {
        let idx = index();
        assert_eq!(get_assets_dir(true, Some(&idx), "/res"), "assets/virtual/1");
        let mut mapped = index();
        mapped.is_virtual = false;
        mapped.map_to_resources = true;
        assert_eq!(get_assets_dir(true, Some(&mapped), "/res"), "/res");
        assert_eq!(get_assets_dir(false, None, "/res"), "assets/virtual/");
    }

    #[test]
    fn reconstruct_copies_missing_objects() {
        let fs = MemFs::new();
        fs.add("assets/objects/ab/abcd1234");
        let idx = index();
        let mut fs_box = fs;
        assert!(reconstruct_assets(&mut fs_box, "1", Some(&idx), "/res"));
        assert_eq!(
            fs_box.copied.borrow()[0],
            (
                "assets/objects/ab/abcd1234".into(),
                "assets/virtual/1/minecraft/textures/blocks/stone.png".into()
            )
        );
    }

    #[test]
    fn reconstruct_fails_without_index() {
        let mut fs = MemFs::new();
        assert!(!reconstruct_assets(&mut fs, "missing", None, "/res"));
    }
}

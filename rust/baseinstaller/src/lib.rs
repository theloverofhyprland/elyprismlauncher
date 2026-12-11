// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/BaseInstaller.cpp` — the patch-file bookkeeping half:
//! `isApplied`, `filename`, `patchesDir`, and the `add` decision flow.
//!
//! `QFile`/`QDir` I/O and the actual install/remove tasks stay in C++; the
//! filesystem goes through the [`Fs`] seam. `id()` stays abstract, matching
//! the C++ pure virtual.

/// Filesystem seam (`QFile`/`QDir`/`FS::` in C++).
pub trait Fs {
    fn exists(&self, path: &str) -> bool;
    /// `QDir(root).mkdir("patches")`
    fn mkdir(&mut self, path: &str);
    /// `FS::deletePath(path)`
    fn delete_path(&mut self, path: &str) -> bool;
}

/// Mirrors `class BaseInstaller` as a mixin over an installer id.
///
/// C++ subclasses override `id()` and the task factories; here the id is a
/// field and the factories stay C++-side.
#[derive(Debug, Clone)]
pub struct BaseInstaller {
    pub id: String,
}

impl BaseInstaller {
    pub fn new(id: &str) -> Self {
        Self { id: id.to_string() }
    }

    /// Mirrors `QString BaseInstaller::filename(const QString& root) const`
    /// (`QDir::absoluteFilePath` swallows the double slash; here we don't add one).
    pub fn filename(&self, root: &str) -> String {
        let patches = self.patches_dir(root);
        format!("{patches}{}.json", self.id)
    }

    /// Mirrors `QDir BaseInstaller::patchesDir(const QString& root) const`.
    pub fn patches_dir(&self, root: &str) -> String {
        format!("{root}/patches/")
    }

    /// Mirrors `bool BaseInstaller::isApplied(MinecraftInstance* on)`.
    pub fn is_applied(&self, fs: &dyn Fs, instance_root: &str) -> bool {
        fs.exists(&self.filename(instance_root))
    }

    /// Mirrors the decision flow of `bool BaseInstaller::add(MinecraftInstance*)`:
    /// ensure the patches dir exists, remove an already-applied patch first.
    /// The actual install task launch stays in C++ (`createInstallTask`).
    pub fn add(&self, fs: &mut dyn Fs, instance_root: &str, remove_existing: impl FnOnce(&mut dyn Fs, &str) -> bool) -> bool {
        if !fs.exists(&self.patches_dir(instance_root)) {
            fs.mkdir(instance_root);
        }
        if self.is_applied(fs, instance_root) && !remove_existing(fs, instance_root) {
            return false;
        }
        true
    }

    /// Mirrors `bool BaseInstaller::remove(MinecraftInstance* from)`.
    pub fn remove(&self, fs: &mut dyn Fs, instance_root: &str) -> bool {
        fs.delete_path(&self.filename(instance_root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MemFs {
        files: RefCell<Vec<String>>,
        dirs: RefCell<Vec<String>>,
        delete_ok: bool,
    }

    impl MemFs {
        fn new() -> Self {
            Self { files: RefCell::new(Vec::new()), dirs: RefCell::new(Vec::new()), delete_ok: true }
        }
        fn add_file(&self, path: &str) {
            self.files.borrow_mut().push(path.into());
        }
    }

    impl Fs for MemFs {
        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|p| p == path) || self.dirs.borrow().iter().any(|d| d == path)
        }
        fn mkdir(&mut self, root: &str) {
            self.dirs.borrow_mut().push(format!("{root}/patches/"));
        }
        fn delete_path(&mut self, path: &str) -> bool {
            self.files.borrow_mut().retain(|p| p != path);
            self.delete_ok
        }
    }

    #[test]
    fn filename_lands_in_patches_dir() {
        let inst = BaseInstaller::new("forge");
        assert_eq!(inst.filename("/mc/inst"), "/mc/inst/patches/forge.json");
        assert_eq!(inst.patches_dir("/mc/inst"), "/mc/inst/patches/");
    }

    #[test]
    fn is_applied_checks_the_patch_file() {
        let inst = BaseInstaller::new("forge");
        let fs = MemFs::new();
        assert!(!inst.is_applied(&fs, "/mc/inst"));
        fs.add_file("/mc/inst/patches/forge.json");
        assert!(inst.is_applied(&fs, "/mc/inst"));
    }

    #[test]
    fn add_creates_patches_dir_and_removes_existing() {
        let inst = BaseInstaller::new("forge");
        let mut fs = MemFs::new();
        fs.add_file("/mc/inst/patches/forge.json");

        let mut remove_called_with = None;
        let ok = inst.add(&mut fs, "/mc/inst", |fs, root| {
            remove_called_with = Some(root.to_string());
            inst.remove(fs, root)
        });
        assert!(ok);
        assert_eq!(remove_called_with.unwrap(), "/mc/inst");
        assert!(!fs.exists("/mc/inst/patches/forge.json"));
    }

    #[test]
    fn add_fails_when_existing_removal_fails() {
        let inst = BaseInstaller::new("forge");
        let mut fs = MemFs::new();
        fs.add_file("/mc/inst/patches/forge.json");
        fs.delete_ok = false;
        assert!(!inst.add(&mut fs, "/mc/inst", |fs, root| inst.remove(fs, root)));
    }
}

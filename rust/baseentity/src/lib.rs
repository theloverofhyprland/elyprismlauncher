// SPDX-License-Identifier: GPL-3.0-only

//! Port of the portable half of `launcher/meta/BaseEntity.cpp`.
//!
//! The NetJob half of `BaseEntityLoadTask::executeTask` (cache entry,
//! download, ParsingValidator) stays in C++; what's ported is:
//! - `BaseEntity::url()` meta-override resolution,
//! - `BaseEntity::isLoaded()` checksum/status decision,
//! - the local-file stage of the load task: read, sha256, checksum-mismatch
//!   throw (caught -> delete the file and reset to NotLoaded), parse into
//!   the entity, and the offline/`forceReload` short-circuit that decides
//!   between "succeeded" and "needs the network step".

use ely_json::require_object;
use serde_json::{Map, Value};

/// Mirrors `enum class BaseEntity::LoadStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LoadStatus {
    #[default]
    NotLoaded,
    Local,
    Remote,
}

/// The load-related state of a `BaseEntity`.
#[derive(Debug, Clone, Default)]
pub struct BaseEntityData {
    pub sha256: String,
    pub file_sha256: String,
    pub load_status: LoadStatus,
}

impl BaseEntityData {
    /// Mirrors `bool BaseEntity::isLoaded() const`.
    pub fn is_loaded(&self) -> bool {
        if self.sha256.is_empty() {
            self.load_status == LoadStatus::Remote
        } else {
            self.load_status != LoadStatus::NotLoaded && self.sha256 == self.file_sha256
        }
    }
}

/// The entity hooks the load logic needs (`localFilename`, `parse`).
pub trait BaseEntity {
    fn local_filename(&self) -> String;
    fn parse(&mut self, obj: &Map<String, Value>) -> Result<(), String>;
    fn data(&mut self) -> &mut BaseEntityData;
}

/// Mirrors `QUrl BaseEntity::url() const`: with a `MetaURLOverride` the
/// override base is used, otherwise `BuildConfig.META_URL`; the local
/// filename is resolved against it (relative-path join).
pub fn url(meta_url: &str, meta_override: &str, local_filename: &str) -> String {
    let base = if meta_override.is_empty() { meta_url } else { meta_override };
    if local_filename.contains("://") {
        return local_filename.to_string();
    }
    let trimmed = base.trim_end_matches('/');
    format!("{trimmed}/{local_filename}")
}

/// The filesystem surface of the local stage (QFile/FS:: in C++).
pub trait LocalFs {
    fn exists(&self, fname: &str) -> bool;
    fn read(&self, fname: &str) -> Result<Vec<u8>, String>;
    fn delete(&self, fname: &str);
}

/// Mirrors the outcome branching at the end of `executeTask`: `Succeeded`
/// is `emitSucceeded()`, `NeedsDownload` continues into the NetJob half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    NeedsDownload,
}

use crate::LoadStatus::{Local, NotLoaded};

/// Mirrors the local-file half of `BaseEntityLoadTask::executeTask`.
/// `mode_online` mirrors `Net::Mode`; `meta/` prefixing of `localFilename`
/// is the caller's concern (the C++ does `QDir("meta").absoluteFilePath`).
pub fn execute_local_stage(
    entity: &mut dyn BaseEntity,
    fs: &dyn LocalFs,
    fname: &str,
    mode_online: bool,
    force_reload: bool,
) -> Outcome {
    let mut hash_matches = false;
    if fs.exists(fname) {
        // try { ... } catch (Exception) -> delete file, NotLoaded
        let stage = (|entity: &mut dyn BaseEntity| -> Result<(), String> {
            let data = entity.data();
            if data.load_status == NotLoaded || data.file_sha256.is_empty() {
                // setStatus("Loading local file")
                let file_data = fs.read(fname)?;
                data.file_sha256 = ely_hashutils::hash(&file_data, ely_hashutils::Algorithm::Sha256);
            }
            let data = entity.data();
            hash_matches = data.sha256 == data.file_sha256;
            if mode_online && !data.sha256.is_empty() && !hash_matches {
                return Err(format!(
                    "Checksum mismatch, expected sha256: {}, got: {}",
                    data.sha256, data.file_sha256
                ));
            }
            if data.load_status == NotLoaded {
                let file_data = fs.read(fname).map_err(|e| e)?;
                let doc = serde_json::from_slice::<Value>(&file_data)
                    .map_err(|e| format!("JSON document parse error: {e}"))?;
                let obj = require_object(&doc, fname).map_err(|e| e.0)?;
                entity.parse(obj)?;
                entity.data().load_status = Local;
            }
            Ok(())
        })(entity);

        if let Err(cause) = stage {
            // qDebug() << "Unable to parse file ..." ; FS::deletePath ; NotLoaded
            entity.data().load_status = NotLoaded;
            fs.delete(fname);
            let _ = cause;
        }
    }
    let was_loaded_offline =
        entity.data().load_status != NotLoaded && !mode_online;
    let was_loaded_remote = if entity.data().sha256.is_empty() {
        entity.data().load_status == LoadStatus::Remote
    } else {
        hash_matches
    };
    if was_loaded_offline || (was_loaded_remote && !force_reload) {
        return Outcome::Succeeded;
    }
    Outcome::NeedsDownload
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::rc::Rc;

    struct FakeEntity {
        data: BaseEntityData,
        parsed: u32,
        fail_parse: bool,
    }

    impl FakeEntity {
        fn new() -> Self {
            Self { data: BaseEntityData::default(), parsed: 0, fail_parse: false }
        }
    }

    impl BaseEntity for FakeEntity {
        fn local_filename(&self) -> String {
            "net.minecraft/index.json".into()
        }
        fn parse(&mut self, _obj: &Map<String, Value>) -> Result<(), String> {
            self.parsed += 1;
            if self.fail_parse {
                Err("boom".into())
            } else {
                Ok(())
            }
        }
        fn data(&mut self) -> &mut BaseEntityData {
            &mut self.data
        }
    }

    #[derive(Clone)]
    struct FakeFs {
        files: Rc<RefCell<BTreeMap<String, Vec<u8>>>>,
        deleted: Rc<RefCell<Vec<String>>>,
    }

    impl FakeFs {
        fn new() -> Self {
            Self { files: Rc::new(RefCell::new(BTreeMap::new())), deleted: Rc::new(RefCell::new(vec![])) }
        }
    }

    impl LocalFs for FakeFs {
        fn exists(&self, fname: &str) -> bool {
            self.files.borrow().contains_key(fname)
        }
        fn read(&self, fname: &str) -> Result<Vec<u8>, String> {
            self.files.borrow().get(fname).cloned().ok_or_else(|| "missing".into())
        }
        fn delete(&self, fname: &str) {
            self.deleted.borrow_mut().push(fname.to_string());
            self.files.borrow_mut().remove(fname);
        }
    }

    fn store(sha: &str) -> Vec<u8> {
        format!(r#"{{"sha": "{sha}"}}"#).into_bytes()
    }

    fn sha256(data: &[u8]) -> String {
        ely_hashutils::hash(data, ely_hashutils::Algorithm::Sha256)
    }

    #[test]
    fn url_resolution_with_and_without_override() {
        assert_eq!(
            url("https://meta.prismlauncher.org/v1/", "", "net.minecraft/index.json"),
            "https://meta.prismlauncher.org/v1/net.minecraft/index.json"
        );
        assert_eq!(
            url("https://meta.prismlauncher.org/v1/", "https://mirror.example/", "net.minecraft/index.json"),
            "https://mirror.example/net.minecraft/index.json"
        );
    }

    #[test]
    fn fresh_entity_needs_download() {
        let fs = FakeFs::new();
        let mut e = FakeEntity::new();
        assert_eq!(execute_local_stage(&mut e, &fs, "f", true, false), Outcome::NeedsDownload);
        assert!(!e.data().is_loaded());
    }

    #[test]
    fn local_file_parses_and_succeeds_offline() {
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), store("x"));
        let mut e = FakeEntity::new();
        assert_eq!(execute_local_stage(&mut e, &fs, "f", false, false), Outcome::Succeeded);
        assert_eq!(e.parsed, 1);
        assert_eq!(e.data().load_status, Local);
    }

    #[test]
    fn online_with_matching_sha_is_final() {
        let raw = store("x");
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), raw.clone());
        let mut e = FakeEntity::new();
        e.data().sha256 = sha256(&raw);
        assert_eq!(execute_local_stage(&mut e, &fs, "f", true, false), Outcome::Succeeded);
        assert!(e.data().is_loaded());
    }

    #[test]
    fn checksum_mismatch_deletes_file_and_downloads() {
        let raw = store("x");
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), raw.clone());
        let mut e = FakeEntity::new();
        e.data().sha256 = "deadbeef".into(); // mismatch
        assert_eq!(execute_local_stage(&mut e, &fs, "f", true, false), Outcome::NeedsDownload);
        assert_eq!(*fs.deleted.borrow(), vec!["f".to_string()]);
        assert_eq!(e.data().load_status, NotLoaded);
        assert_eq!(e.parsed, 0); // the mismatch aborted before parsing
    }

    #[test]
    fn parse_failure_deletes_file_but_offline_succeeds_after_deletion() {
        // NOTE: after a parse failure the status is NotLoaded, so the
        // offline short-circuit does NOT fire (wasLoadedOffline false) and
        // the task goes on to download — matching the C++.
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), store("x"));
        let mut e = FakeEntity::new();
        e.fail_parse = true;
        assert_eq!(execute_local_stage(&mut e, &fs, "f", false, false), Outcome::NeedsDownload);
        assert_eq!(*fs.deleted.borrow(), vec!["f".to_string()]);
    }

    #[test]
    fn force_reload_skips_the_local_shortcircuit() {
        let raw = store("x");
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), raw.clone());
        let mut e = FakeEntity::new();
        e.data().sha256 = sha256(&raw);
        // hash matches, but forceReload still goes to the network step
        assert_eq!(execute_local_stage(&mut e, &fs, "f", true, true), Outcome::NeedsDownload);
    }

    #[test]
    fn file_sha256_is_cached_between_runs() {
        let raw = store("x");
        let fs = FakeFs::new();
        fs.files.borrow_mut().insert("f".into(), raw);
        let mut e = FakeEntity::new();
        let _ = execute_local_stage(&mut e, &fs, "f", false, false);
        let first_hash = e.data().file_sha256.clone();
        assert!(!first_hash.is_empty());
        // second run: status is Local, so the hash is not recomputed
        e.data().file_sha256 = "changed".into();
        let _ = execute_local_stage(&mut e, &fs, "f", false, true);
        assert_eq!(e.data().file_sha256, "changed"); // untouched
    }

    #[test]
    fn empty_sha_loaded_remote_counts() {
        let mut d = BaseEntityData { load_status: LoadStatus::Remote, ..Default::default() };
        assert!(d.is_loaded());
        d.load_status = Local;
        assert!(!d.is_loaded()); // empty sha requires Remote
    }
}

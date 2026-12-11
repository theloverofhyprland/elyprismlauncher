// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/modplatform/EnsureMetadataTask.cpp` — the response
//! handling and bookkeeping. The hashing/NetJob/LocalResourceUpdateTask
//! machinery stays in C++; the port models the resource set keyed by hash,
//! the temp-versions map, and every decision:
//!
//! - the `executeTask` pre-pass: invalid -> fail, already-has-metadata
//!   (with matching provider) -> ready, folder -> ready; all of these
//!   REMOVE the resource from the pending list (default RemoveFromList::Yes)
//! - Modrinth versions response: one entry per hash; a missing/invalid
//!   entry fails that resource but not the others
//! - Flame versions response: `data.exactMatches`; an empty match array or
//!   an empty match object aborts the whole pass (qWarning + return)
//! - projects responses: single-project requests unwrap the object,
//!   multi-project ones read the array; the Flame path keeps the quirk
//!   that after a per-entry parse failure `updateMetadata` is still called
//! - `updateMetadata`: `.disabled` suffix chopped (9 chars) and the update
//!   callback decision: valid metadata -> ready, invalid -> fail

use ely_json::{require_array, require_in_object, require_integer, require_object};
use ely_modindex::{IndexedPack, IndexedVersion, ResourceProvider};
use serde_json::{Map, Value};

/// Mirrors `Resource` fields the task touches.
#[derive(Debug, Clone, Default)]
pub struct ResourceState {
    pub name: String,
    pub valid: bool,
    /// `metadata && metadata->provider == m_provider`
    pub metadata_provider: Option<ResourceProvider>,
    pub is_folder: bool,
    pub file_name: String,
    /// set by a successful `updateMetadataCallback`
    pub metadata_slug: Option<String>,
    pub ready: bool,
    pub failed: bool,
}

/// Mirrors `enum class RemoveFromList`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveFromList {
    Yes,
    No,
}

/// The ported task state (m_resources, m_tempVersions, in-flight updates).
#[derive(Debug, Clone)]
pub struct EnsureMetadata {
    pub provider: ResourceProvider,
    /// hash -> resource index (C++: QHash<QString, Resource*>)
    pub resources: std::collections::BTreeMap<String, usize>,
    pub states: Vec<ResourceState>,
    /// hash -> version from the versions response
    pub temp_versions: std::collections::BTreeMap<String, IndexedVersion>,
    /// update-key -> resource index (m_updateMetadataTasks)
    pub pending_updates: std::collections::BTreeMap<String, usize>,
}

impl EnsureMetadata {
    pub fn new(provider: ResourceProvider, resources: Vec<(String, ResourceState)>) -> Self {
        let mut m = Self {
            provider,
            resources: Default::default(),
            states: Vec::new(),
            temp_versions: Default::default(),
            pending_updates: Default::default(),
        };
        for (hash, state) in resources {
            m.states.push(state);
            m.resources.insert(hash, m.states.len() - 1);
        }
        m
    }

    /// Mirrors `getExistingHash(resource)` — reverse lookup.
    pub fn get_existing_hash(&self, idx: usize) -> String {
        for (hash, i) in &self.resources {
            if *i == idx {
                return hash.clone();
            }
        }
        String::new()
    }

    /// Mirrors `emitReady(resource, key, remove)`.
    pub fn emit_ready(&mut self, idx: usize, key: &str, remove: RemoveFromList) {
        self.states[idx].ready = true;
        if remove == RemoveFromList::Yes {
            let key = if key.is_empty() { self.get_existing_hash(idx) } else { key.to_string() };
            self.resources.remove(&key);
        }
    }

    /// Mirrors `emitFail(resource, key, remove)`.
    pub fn emit_fail(&mut self, idx: usize, key: &str, remove: RemoveFromList) {
        self.states[idx].failed = true;
        if remove == RemoveFromList::Yes {
            let key = if key.is_empty() { self.get_existing_hash(idx) } else { key.to_string() };
            self.resources.remove(&key);
        }
    }

    /// Mirrors the pre-pass of `executeTask()`: returns the statuses it set
    /// (invalid -> fail, metadata present with the same provider -> ready,
    /// folder -> ready). Everything removed here does not reach the API.
    pub fn pre_pass(&mut self) {
        let provider = self.provider;
        let mut to_fail = Vec::new();
        let mut to_ready = Vec::new();
        for (hash, idx) in &self.resources {
            let s = &self.states[*idx];
            if !s.valid {
                to_fail.push((hash.clone(), *idx));
            } else if s.metadata_provider == Some(provider) {
                to_ready.push((hash.clone(), *idx));
            } else if s.is_folder {
                to_ready.push((hash.clone(), *idx));
            }
        }
        for (hash, idx) in to_fail {
            self.emit_fail(idx, &hash, RemoveFromList::Yes);
        }
        for (hash, idx) in to_ready {
            self.emit_ready(idx, &hash, RemoveFromList::Yes);
        }
    }

    /// Mirrors the `succeeded` handler of `modrinthVersionsTask`.
    pub fn modrinth_versions_response(&mut self, entries: &Map<String, Value>) {
        let hashes: Vec<String> = self.resources.keys().cloned().collect();
        for hash in hashes {
            let idx = self.resources[&hash];
            match require_object(
                ely_json::get_value(entries, &hash),
                &format!("'{hash}'"),
            ) {
                Ok(entry) => match ely_modrinth::load_indexed_pack_version(entry, "sha512", "") {
                    Ok(Some(v)) => {
                        self.temp_versions.insert(hash, v);
                    }
                    Ok(None) => self.emit_fail(idx, "", RemoveFromList::No),
                    Err(_) => self.emit_fail(idx, "", RemoveFromList::No),
                },
                Err(_) => self.emit_fail(idx, "", RemoveFromList::No),
            }
        }
    }

    /// Mirrors the `succeeded` handler of `modrinthProjectsTask`.
    /// `single` mirrors the one-vs-many request shape.
    pub fn modrinth_projects_response(&mut self, doc: &Value, single: bool) {
        let entries: Vec<Value> = if single {
            vec![doc.clone()]
        } else {
            match require_array(doc, "projects") {
                Ok(a) => a.clone(),
                Err(_) => return,
            }
        };
        for entry in entries {
            let mut pack = IndexedPack::default();
            let Ok(entry_obj) = require_object(&entry, "Value") else {
                continue;
            };
            if ely_modrinth::load_indexed_pack(&mut pack, entry_obj).is_err() {
                continue;
            }
            // hash = addonIds.find(pack.addonId)
            let hash = self
                .temp_versions
                .iter()
                .find(|(_, v)| v.addon_id == pack.addon_id)
                .map(|(h, _)| h.clone());
            let Some(hash) = hash else {
                // qWarning: "Invalid project id from the API response."
                continue;
            };
            let Some(&idx) = self.resources.get(&hash) else {
                continue;
            };
            let mut ver = self.temp_versions.remove(&hash).unwrap_or_default();
            self.update_metadata(idx, &pack, &mut ver);
            self.temp_versions.insert(hash, ver);
        }
    }

    /// Mirrors the `succeeded` handler of `flameVersionsTask`.
    pub fn flame_versions_response(&mut self, doc: &Value) {
        let Ok(doc_obj) = require_object(doc, "Value") else { return };
        let Ok(data_obj) = require_object(ely_json::get_value(doc_obj, "data"), "'data'") else {
            return;
        };
        let Ok(data_arr) = require_array(ely_json::get_value(data_obj, "exactMatches"), "'exactMatches'") else {
            return;
        };
        if data_arr.is_empty() {
            // qWarning: "No matches found for fingerprint search!"
            return;
        }
        for m in data_arr {
            let empty = Map::new();
            let match_obj = m.as_object().unwrap_or(&empty);
            let file_obj = ely_json::get_value(match_obj, "file");
            if match_obj.is_empty() || !file_obj.is_object() || file_obj.as_object().unwrap().is_empty() {
                // qWarning: "Fingerprint match is empty!" — aborts the pass
                return;
            }
            let file_obj = file_obj.as_object().unwrap();
            let fingerprint = ely_json::get_value(file_obj, "fileFingerprint")
                .as_i64()
                .unwrap_or(0)
                .to_string();
            let Some(&idx) = self.resources.get(&fingerprint) else {
                // qWarning: "Invalid fingerprint from the API response."
                continue;
            };
            if let Ok(v) = ely_flame::load_indexed_pack_version(file_obj, None) {
                self.temp_versions.insert(fingerprint, v);
            }
        }
    }

    /// Mirrors the `succeeded` handler of `flameProjectsTask`.
    pub fn flame_projects_response(&mut self, doc: &Value, single: bool) {
        let entries: Vec<Value> = if single {
            // entries = { requireObject(requireObject(doc))["data"] }
            match doc.as_object().and_then(|o| o.get("data")) {
                Some(d) => vec![d.clone()],
                None => return,
            }
        } else {
            match doc.as_object().and_then(|o| o.get("data")).and_then(Value::as_array) {
                Some(a) => a.clone(),
                None => return,
            }
        };
        for entry in entries {
            let Ok(entry_obj) = require_object(&entry, "Value") else { return };
            let Ok(id) = require_integer(ely_json::get_value(entry_obj, "id"), "Value") else {
                return;
            };
            let id_str = id.to_string();
            // hash = addonIds.find(id)
            let hash = self
                .temp_versions
                .iter()
                .find(|(_, v)| v.addon_id == id_str)
                .map(|(h, _)| h.clone());
            let Some(hash) = hash else { return };
            let Some(&idx) = self.resources.get(&hash) else { return };
            let mut pack = IndexedPack::default();
            // the C++ catch calls emitFail but STILL falls through to
            // updateMetadata with the partially filled pack
            if ely_flame::load_indexed_pack(&mut pack, entry_obj).is_err() {
                self.emit_fail(idx, "", RemoveFromList::No);
            }
            let mut ver = self.temp_versions.remove(&hash).unwrap_or_default();
            self.update_metadata(idx, &pack, &mut ver);
            self.temp_versions.insert(hash, ver);
        }
    }

    /// Mirrors `updateMetadata(pack, ver, resource)`: the `.disabled`
    /// suffix is chopped, and the LocalResourceUpdateTask is recorded as an
    /// in-flight update keyed by `provider.name + addonId`. The actual
    /// write is the FS seam; `finish_update` plays the callback.
    pub fn update_metadata(&mut self, idx: usize, pack: &IndexedPack, ver: &mut IndexedVersion) {
        ver.file_name = self.states[idx].file_name.clone();
        if ver.file_name.ends_with(".disabled") {
            ver.file_name.truncate(ver.file_name.len() - 9);
        }
        let key = format!(
            "{}{}",
            pack.provider.map(ely_modindex::provider_capabilities::name).unwrap_or(""),
            pack.addon_id
        );
        self.pending_updates.insert(key, idx);
    }

    /// Mirrors `updateMetadataCallback`: `Metadata::get(dir, pack.slug)`
    /// validity decides ready vs fail (both remove from the list).
    pub fn finish_update(&mut self, key: &str, metadata_slug: Option<String>) {
        let Some(idx) = self.pending_updates.remove(key) else { return };
        match metadata_slug {
            Some(slug) => {
                self.states[idx].metadata_slug = Some(slug);
                self.emit_ready(idx, "", RemoveFromList::Yes);
            }
            None => {
                // qCritical: "Failed to generate metadata at last step!"
                self.emit_fail(idx, "", RemoveFromList::Yes);
            }
        }
    }

    /// Mirrors `invalidade_leftover` — every remaining resource fails and
    /// the list clears.
    pub fn invalidate_leftover(&mut self) {
        let leftovers: Vec<usize> = self.resources.values().copied().collect();
        for idx in leftovers {
            let hash = self.get_existing_hash(idx);
            self.emit_fail(idx, &hash, RemoveFromList::No);
        }
        self.resources.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn res(name: &str) -> ResourceState {
        ResourceState { name: name.into(), valid: true, file_name: format!("{name}.jar"), ..Default::default() }
    }

    fn modrinth_entry(hash: &str, addon: &str, slug: &str) -> Value {
        json!({
            "project_id": addon, "id": "ver1", "date_published": "2024-01-01",
            "name": "n", "version_number": "1.0", "version_type": "release",
            "game_versions": ["1.20.1"], "loaders": ["fabric"],
            "files": [{"primary": true, "filename": format!("{slug}.jar"),
                       "url": format!("https://cdn/{slug}.jar"), "hashes": {"sha512": hash}}]
        })
    }

    #[test]
    fn pre_pass_routes_and_removes() {
        let mut m = EnsureMetadata::new(
            ResourceProvider::Modrinth,
            vec![
                ("h1".into(), res("good")),
                ("h2".into(), ResourceState { valid: false, name: "bad".into(), ..Default::default() }),
                ("h3".into(), ResourceState { metadata_provider: Some(ResourceProvider::Modrinth), name: "meta".into(), valid: true, ..Default::default() }),
                ("h4".into(), ResourceState { is_folder: true, name: "dir".into(), valid: true, ..Default::default() }),
                ("h5".into(), ResourceState { metadata_provider: Some(ResourceProvider::Flame), name: "other".into(), valid: true, ..Default::default() }),
            ],
        );
        m.pre_pass();
        assert!(m.states[1].failed); // invalid
        assert!(m.states[2].ready); // same-provider metadata
        assert!(m.states[3].ready); // folder
        assert!(!m.states[4].ready); // metadata from ANOTHER provider: stays pending
        // only h1 and h5 remain pending
        assert!(m.resources.contains_key("h1"));
        assert!(m.resources.contains_key("h5"));
        assert!(!m.resources.contains_key("h2"));
        assert!(!m.resources.contains_key("h3"));
        assert!(!m.resources.contains_key("h4"));
    }

    #[test]
    fn modrinth_versions_parse_per_hash() {
        let mut m = EnsureMetadata::new(
            ResourceProvider::Modrinth,
            vec![("hash1".into(), res("a")), ("missing".into(), res("b"))],
        );
        let entries = json!({ "hash1": modrinth_entry("hash1", "proj1", "a") });
        m.modrinth_versions_response(entries.as_object().unwrap());
        assert!(m.temp_versions.contains_key("hash1"));
        assert_eq!(m.temp_versions["hash1"].addon_id, "proj1");
        // missing hash failed that resource only
        assert!(m.states[1].failed);
        assert!(!m.states[0].failed);
    }

    #[test]
    fn modrinth_projects_single_and_multi() {
        let mut m = EnsureMetadata::new(
            ResourceProvider::Modrinth,
            vec![("hash1".into(), res("a")), ("hash2".into(), res("b"))],
        );
        let versions = json!({
            "hash1": modrinth_entry("hash1", "proj1", "a"),
            "hash2": modrinth_entry("hash2", "proj2", "b")
        });
        m.modrinth_versions_response(versions.as_object().unwrap());

        // single: the whole doc is the project
        let doc = json!({"slug": "a", "title": "A", "project_id": "proj1", "body": "", "versions": []});
        m.modrinth_projects_response(&doc, true);
        // update recorded for proj1's resource
        assert!(m.pending_updates.values().any(|&i| i == 0));

        // multi: doc is the array
        let mut m2 = EnsureMetadata::new(
            ResourceProvider::Modrinth,
            vec![("hash1".into(), res("a")), ("hash2".into(), res("b"))],
        );
        let versions = json!({
            "hash1": modrinth_entry("hash1", "proj1", "a"),
            "hash2": modrinth_entry("hash2", "proj2", "b")
        });
        m2.modrinth_versions_response(versions.as_object().unwrap());
        let doc = json!([
            {"slug": "a", "title": "A", "project_id": "proj1"},
            {"slug": "b", "title": "B", "project_id": "proj2"}
        ]);
        m2.modrinth_projects_response(&doc, false);
        assert_eq!(m2.pending_updates.len(), 2);
    }

    #[test]
    fn modrinth_projects_invalid_project_id_skipped() {
        let mut m = EnsureMetadata::new(ResourceProvider::Modrinth, vec![("hash1".into(), res("a"))]);
        let versions = json!({ "hash1": modrinth_entry("hash1", "proj1", "a") });
        m.modrinth_versions_response(versions.as_object().unwrap());
        // a project with an unknown addonId
        let doc = json!([{"slug": "x", "project_id": "unknown"}]);
        m.modrinth_projects_response(&doc, false);
        assert!(m.pending_updates.is_empty());
    }

    #[test]
    fn flame_versions_fingerprint_flow() {
        let mut m = EnsureMetadata::new(
            ResourceProvider::Flame,
            vec![("12345".into(), res("a")), ("99999".into(), res("b"))],
        );
        let doc = json!({"data": {"exactMatches": [
            {"id": 1, "file": {"id": 2, "fileFingerprint": 12345, "modId": 7,
                               "displayName": "f", "fileName": "f.jar", "fileDate": "2024",
                               "downloadUrl": "https://x", "gameVersions": ["1.20.1"], "releaseType": 1,
                               "hashes": [{"value": "h", "algo": 1}]}},
            {"id": 2, "file": {"id": 3, "fileFingerprint": 88888}}
        ]}});
        m.flame_versions_response(&doc);
        assert!(m.temp_versions.contains_key("12345"));
        assert_eq!(m.temp_versions["12345"].addon_id, "7");
        // unknown fingerprint 88888 warned and skipped
        assert!(!m.temp_versions.contains_key("88888"));
    }

    #[test]
    fn flame_versions_empty_matches_aborts() {
        let mut m = EnsureMetadata::new(ResourceProvider::Flame, vec![("1".into(), res("a"))]);
        let doc = json!({"data": {"exactMatches": []}});
        m.flame_versions_response(&doc);
        assert!(m.temp_versions.is_empty());
        // empty match object aborts before inserting anything
        let doc = json!({"data": {"exactMatches": [{}] }});
        m.flame_versions_response(&doc);
        assert!(m.temp_versions.is_empty());
    }

    #[test]
    fn flame_projects_single_unwraps_data_and_keeps_update_on_parse_fail() {
        let mut m = EnsureMetadata::new(ResourceProvider::Flame, vec![("12345".into(), res("a"))]);
        m.temp_versions.insert(
            "12345".into(),
            IndexedVersion { addon_id: "7".into(), ..Default::default() },
        );
        // single: doc.data is the project — but with a broken shape for
        // loadIndexedPack (missing required fields)
        let doc = json!({"data": {"id": 7}});
        m.flame_projects_response(&doc, true);
        // loadIndexedPack fails -> emitFail, but updateMetadata still runs
        assert!(m.states[0].failed);
        assert!(m.pending_updates.contains_key("curseforge7")); // provider name "" + addonId
    }

    #[test]
    fn flame_projects_multi_reads_data_array() {
        let mut m = EnsureMetadata::new(ResourceProvider::Flame, vec![("12345".into(), res("a"))]);
        m.temp_versions.insert(
            "12345".into(),
            IndexedVersion { addon_id: "7".into(), ..Default::default() },
        );
        let doc = json!({"data": [
            {"id": 7, "name": "Pack", "slug": "pack", "summary": "s", "links": {},
             "latestFilesIndexes": [], "latestFiles": []}
        ]});
        m.flame_projects_response(&doc, false);
        assert!(!m.states[0].failed);
        assert!(m.pending_updates.contains_key("curseforge7"));
    }

    #[test]
    fn update_metadata_chops_disabled_suffix() {
        let disabled = ResourceState { file_name: "a.jar.disabled".into(), ..res("a") };
        let mut m = EnsureMetadata::new(ResourceProvider::Flame, vec![("h".into(), disabled)]);
        let pack = IndexedPack { addon_id: "7".into(), provider: Some(ResourceProvider::Flame), ..Default::default() };
        // the file name comes from the RESOURCE, so it carries .disabled
        let mut ver = IndexedVersion::default();
        m.update_metadata(0, &pack, &mut ver);
        assert_eq!(ver.file_name, "a.jar"); // 9 chars chopped
        assert!(m.pending_updates.contains_key("curseforge7"));
    }

    #[test]
    fn finish_update_ready_or_fail() {
        let mut m = EnsureMetadata::new(ResourceProvider::Flame, vec![("h".into(), res("a"))]);
        let pack = IndexedPack { addon_id: "7".into(), provider: Some(ResourceProvider::Flame), ..Default::default() };
        let mut ver = IndexedVersion::default();
        m.update_metadata(0, &pack, &mut ver);
        m.finish_update("curseforge7", Some("pack-slug".into()));
        assert!(m.states[0].ready);
        assert_eq!(m.states[0].metadata_slug.as_deref(), Some("pack-slug"));
        assert!(m.resources.is_empty()); // removed

        // invalid metadata -> fail
        let mut m2 = EnsureMetadata::new(ResourceProvider::Flame, vec![("h".into(), res("a"))]);
        m2.update_metadata(0, &pack, &mut ver);
        m2.finish_update("curseforge7", None);
        assert!(m2.states[0].failed);
    }

    #[test]
    fn invalidate_leftover_fails_everything_remaining() {
        let mut m = EnsureMetadata::new(
            ResourceProvider::Modrinth,
            vec![("h1".into(), res("a")), ("h2".into(), res("b"))],
        );
        m.invalidate_leftover();
        assert!(m.states.iter().all(|s| s.failed));
        assert!(m.resources.is_empty());
    }

    #[test]
    fn existing_hash_reverse_lookup() {
        let m = EnsureMetadata::new(ResourceProvider::Modrinth, vec![("h1".into(), res("a")), ("h2".into(), res("b"))]);
        assert_eq!(m.get_existing_hash(1), "h2");
        assert_eq!(m.get_existing_hash(0), "h1");
    }
}

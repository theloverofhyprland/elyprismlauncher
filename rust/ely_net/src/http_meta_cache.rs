// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `HttpMetaCache` and `MetaEntry` from `launcher/net/HttpMetaCache.h`.
//! HTTP metadata cache for conditional requests (ETag, Last-Modified, etc.).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Meta entry for cached HTTP resources.
/// Mirrors `MetaEntry`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaEntry {
    pub base_id: String,
    pub base_path: String,
    pub relative_path: String,
    pub md5sum: String,
    pub etag: String,
    pub local_changed_timestamp: i64,
    pub remote_changed_timestamp: String, // RFC 2822 format
    pub current_age: i64,
    pub max_age: i64,
    pub is_eternal: bool,
    pub stale: bool,
}

impl MetaEntry {
    pub fn new(base_id: String, base_path: String, relative_path: String) -> Self {
        Self {
            base_id,
            base_path,
            relative_path,
            md5sum: String::new(),
            etag: String::new(),
            local_changed_timestamp: 0,
            remote_changed_timestamp: String::new(),
            current_age: 0,
            max_age: 0,
            is_eternal: false,
            stale: true,
        }
    }

    pub fn is_stale(&self) -> bool {
        self.stale
    }

    pub fn set_stale(&mut self, stale: bool) {
        self.stale = stale;
    }

    pub fn full_path(&self) -> PathBuf {
        PathBuf::from(&self.base_path).join(&self.relative_path)
    }

    pub fn is_expired(&self, offset: i64) -> bool {
        if self.is_eternal {
            return false;
        }
        self.current_age >= self.max_age - offset
    }

    pub fn make_eternal(&mut self, eternal: bool) {
        self.is_eternal = eternal;
    }

    pub fn is_eternal(&self) -> bool {
        self.is_eternal
    }
}

/// Type alias for shared meta entry.
pub type MetaEntryPtr = Arc<MetaEntry>;

/// Entry map for a cache base.
#[derive(Debug, Default, Serialize, Deserialize)]
struct EntryMap {
    base_path: String,
    entry_list: HashMap<String, MetaEntryPtr>,
}

/// HTTP metadata cache. Mirrors `HttpMetaCache`.
pub struct HttpMetaCache {
    entries: HashMap<String, EntryMap>, // base_id -> EntryMap
    index_file: PathBuf,
    dirty: Arc<RwLock<bool>>,
}

impl HttpMetaCache {
    pub fn new(index_file: PathBuf) -> Self {
        Self {
            entries: HashMap::new(),
            index_file,
            dirty: Arc::new(RwLock::new(false)),
        }
    }

    /// Load cache from disk.
    pub fn load(&mut self) -> Result<(), std::io::Error> {
        if self.index_file.exists() {
            let data = std::fs::read_to_string(&self.index_file)?;
            let loaded: HashMap<String, EntryMap> = serde_json::from_str(&data)?;
            self.entries = loaded;
        }
        Ok(())
    }

    /// Save cache to disk.
    pub fn save_now(&self) -> Result<(), std::io::Error> {
        let data = serde_json::to_string_pretty(&self.entries)?;
        std::fs::write(&self.index_file, data)?;
        Ok(())
    }

    /// Schedule save (batch writes).
    pub fn save_eventually(&self) {
        *self.dirty.write() = true;
        // In real impl, would start a timer
    }

    /// Get entry from cache only.
    pub fn get_entry(&self, base: &str, resource_path: &str) -> Option<MetaEntryPtr> {
        let map = self.entries.get(base)?;
        map.entry_list.get(resource_path).cloned()
    }

    /// Resolve entry, checking if stale.
    pub fn resolve_entry(&self, base: &str, resource_path: &str, expected_etag: Option<&str>) -> Option<MetaEntryPtr> {
        let entry = self.get_entry(base, resource_path)?;
        
        if entry.stale {
            return None;
        }
        
        if let Some(etag) = expected_etag {
            if entry.etag != etag {
                return None;
            }
        }
        
        Some(entry)
    }

    /// Update a stale entry with fresh metadata.
    pub fn update_entry(&mut self, stale_entry: &MetaEntryPtr) -> bool {
        let key = format!("{}/{}", stale_entry.base_id, stale_entry.relative_path);
        if let Some(map) = self.entries.get_mut(&stale_entry.base_id) {
            map.entry_list.insert(key, stale_entry.clone());
            *self.dirty.write() = true;
            true
        } else {
            false
        }
    }

    /// Evict an entry.
    pub fn evict_entry(&mut self, entry: &MetaEntryPtr) -> bool {
        if let Some(map) = self.entries.get_mut(&entry.base_id) {
            let key = format!("{}/{}", entry.base_id, entry.relative_path);
            map.entry_list.remove(&key).is_some()
        } else {
            false
        }
    }

    /// Evict all entries.
    pub fn evict_all(&mut self) -> bool {
        self.entries.clear();
        *self.dirty.write() = true;
        true
    }

    /// Soft evict (meta only).
    pub fn soft_evict(&mut self) -> bool {
        for map in self.entries.values_mut() {
            map.entry_list.clear();
        }
        *self.dirty.write() = true;
        true
    }

    /// Add a base path.
    pub fn add_base(&mut self, base_id: String, base_root: String) {
        self.entries.insert(base_id, EntryMap {
            base_path: base_root,
            entry_list: HashMap::new(),
        });
    }

    /// Get base path.
    pub fn get_base_path(&self, base: &str) -> Option<String> {
        self.entries.get(base).map(|m| m.base_path.clone())
    }

    /// Create a stale entry.
    pub fn stale_entry(&self, base: &str, resource_path: &str) -> MetaEntryPtr {
        Arc::new(MetaEntry::new(
            base.to_string(),
            self.entries.get(base).map(|m| m.base_path.clone()).unwrap_or_default(),
            resource_path.to_string(),
        ))
    }
}
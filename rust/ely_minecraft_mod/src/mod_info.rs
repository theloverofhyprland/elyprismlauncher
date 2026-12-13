// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Mod` from `launcher/minecraft/mod/Mod.h`.
//! Mod resource with detailed metadata.

use crate::resource::{Resource, ModDetails, ModDependency, ModLicense, ModSide, ReleaseType, ModMetadata, ResourceType, ResourceStatus};
use crate::metadata_handler::ModMetadataHandler;
use std::sync::Arc;
use std::collections::HashMap;
use std::path::PathBuf;

/// Mod resource. Mirrors `Mod`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mod {
    base: Resource,
    local_details: ModDetails,
    required_by_count: u32,
    requires_count: u32,
    pack_image_cache_key: Option<String>,
    pack_image_cache_used: bool,
    pack_image_read_attempt: bool,
}

impl Mod {
    pub fn new(file_info: PathBuf) -> Self {
        let mut base = Resource::new(file_info);
        base.resource_type = ResourceType::ZipFile; // Mods are typically JAR/ZIP
        
        Self {
            base,
            local_details: ModDetails::default(),
            required_by_count: 0,
            requires_count: 0,
            pack_image_cache_key: None,
            pack_image_cache_used: false,
            pack_image_read_attempt: false,
        }
    }

    pub fn from_file(file_path: &str) -> Self {
        Self::new(PathBuf::from(file_path))
    }

    // Delegate to base
    pub fn fileinfo(&self) -> &PathBuf {
        self.base.fileinfo()
    }

    pub fn name(&self) -> &str {
        if !self.local_details.name.is_empty() {
            &self.local_details.name
        } else {
            self.base.name()
        }
    }

    pub fn mod_id(&self) -> &str {
        &self.local_details.mod_id
    }

    pub fn version(&self) -> &str {
        &self.local_details.version
    }

    pub fn homepage(&self) -> String {
        self.local_details.custom.get("homepage")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn description(&self) -> &str {
        &self.local_details.description
    }

    pub fn authors(&self) -> Vec<String> {
        self.local_details.authors.clone()
    }

    pub fn licenses(&self) -> &[ModLicense] {
        &self.local_details.licenses
    }

    pub fn issue_tracker(&self) -> &str {
        &self.local_details.issue_tracker
    }

    pub fn side(&self) -> ModSide {
        self.local_details.side
    }

    pub fn loaders(&self) -> &[String] {
        &self.local_details.loaders
    }

    pub fn mc_versions(&self) -> &[String] {
        &self.local_details.mc_versions
    }

    pub fn mc_versions_string(&self) -> String {
        self.local_details.mc_versions.join(", ")
    }

    pub fn release_type(&self) -> ReleaseType {
        self.local_details.release_type
    }

    pub fn dependencies(&self) -> &[ModDependency] {
        &self.local_details.dependencies
    }

    pub fn required_by_count(&self) -> u32 {
        self.required_by_count
    }

    pub fn requires_count(&self) -> u32 {
        self.requires_count
    }

    pub fn set_required_by_count(&mut self, value: u32) {
        self.required_by_count = value;
    }

    pub fn set_requires_count(&mut self, value: u32) {
        self.requires_count = value;
    }

    pub fn icon_path(&self) -> &str {
        &self.local_details.icon_file
    }

    pub fn set_details(&mut self, details: ModDetails) {
        self.local_details = details;
    }

    pub fn valid(&self) -> bool {
        self.base.valid() && !self.local_details.mod_id.is_empty()
    }

    pub fn compare(&self, other: &Resource, sort_type: crate::resource::SortType) -> i32 {
        // Custom mod comparison logic
        if let Some(other_mod) = other.as_any().downcast_ref::<Mod>() {
            match sort_type {
                crate::resource::SortType::Version => {
                    self.local_details.version.cmp(&other_mod.local_details.version) as i32
                }
                crate::resource::SortType::ReleaseType => {
                    (self.local_details.release_type as i32) - (other_mod.local_details.release_type as i32)
                }
                crate::resource::SortType::Side => {
                    (self.local_details.side as i32) - (other_mod.local_details.side as i32)
                }
                crate::resource::SortType::McVersions => {
                    self.local_details.mc_versions.len().cmp(&other_mod.local_details.mc_versions.len()) as i32
                }
                crate::resource::SortType::Loaders => {
                    self.local_details.loaders.len().cmp(&other_mod.local_details.loaders.len()) as i32
                }
                crate::resource::SortType::ReleaseType => {
                    (self.local_details.release_type as i32) - (other_mod.local_details.release_type as i32)
                }
                crate::resource::SortType::Requires => {
                    self.requires_count.cmp(&other_mod.requires_count) as i32
                }
                crate::resource::SortType::RequiredBy => {
                    self.required_by_count.cmp(&other_mod.required_by_count) as i32
                }
                _ => self.base.compare(other, sort_type)
            }
        } else {
            self.base.compare(other, sort_type)
        }
    }

    pub fn apply_filter(&self, filter: &regex::Regex) -> bool {
        self.base.apply_filter(filter) ||
        filter.is_match(&self.local_details.mod_id) ||
        filter.is_match(&self.local_details.description)
    }

    pub async fn finish_resolving_with_details(&mut self, details: ModDetails) {
        self.local_details = details;
        self.base.is_resolved = true;
        self.base.is_resolving = false;
    }

    pub fn icon(&self, _size: (u32, u32)) -> Option<Vec<u8>> {
        // Would load and scale icon
        None
    }

    pub fn set_icon(&self, _image: Vec<u8>) {
        // Would cache icon
    }
}

/// Helper trait for downcasting
trait AsAny {
    fn as_any(&self) -> &dyn std::any::Any;
}

impl AsAny for Resource {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
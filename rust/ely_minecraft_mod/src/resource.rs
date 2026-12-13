// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Resource` and related types from `launcher/minecraft/mod/Resource.h`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Resource type. Mirrors `ResourceType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum ResourceType {
    Unknown = 0,
    ZipFile = 1,
    SingleFile = 2,
    Folder = 3,
    LiteMod = 4,
}

impl Default for ResourceType {
    fn default() -> Self {
        ResourceType::Unknown
    }
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceType::Unknown => write!(f, "Unknown"),
            ResourceType::ZipFile => write!(f, "ZipFile"),
            ResourceType::SingleFile => write!(f, "SingleFile"),
            ResourceType::Folder => write!(f, "Folder"),
            ResourceType::LiteMod => write!(f, "LiteMod"),
        }
    }
}

/// Resource installation status. Mirrors `ResourceStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ResourceStatus {
    Installed = 0,
    NotInstalled = 1,
    NoMetadata = 2,
    Unknown = 3,
}

impl Default for ResourceStatus {
    fn default() -> Self {
        ResourceStatus::Unknown
    }
}

/// Sort type. Mirrors `SortType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SortType {
    Name = 0,
    Date = 1,
    Version = 2,
    Enabled = 3,
    PackFormat = 4,
    Provider = 5,
    Size = 6,
    Side = 7,
    McVersions = 8,
    Loaders = 9,
    ReleaseType = 10,
    Requires = 11,
    RequiredBy = 12,
    Filename = 13,
}

/// Enable action. Mirrors `EnableAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum EnableAction {
    Enable = 0,
    Disable = 1,
    Toggle = 2,
}

/// Mod metadata structure. Mirrors `Metadata::ModStruct`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModMetadata {
    pub name: String,
    pub version: String,
    pub mc_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub dependencies: Vec<ModDependency>,
    pub provides: Vec<String>,
    pub custom: HashMap<String, serde_json::Value>,
}

/// Mod dependency.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModDependency {
    pub mod_id: String,
    pub version_range: String,
    pub mandatory: bool,
    pub side: String, // "client", "server", "both"
}

/// Mod side. Mirrors side detection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ModSide {
    Unknown = 0,
    Client = 1,
    Server = 2,
    Both = 3,
}

impl Default for ModSide {
    fn default() -> Self {
        ModSide::Unknown
    }
}

/// Mod release type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ReleaseType {
    Release = 0,
    Beta = 1,
    Alpha = 2,
}

impl Default for ReleaseType {
    fn default() -> Self {
        ReleaseType::Release
    }
}

/// Mod license.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModLicense {
    pub name: String,
    pub url: String,
}

/// Base resource. Mirrors `Resource`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resource {
    /// File path info.
    pub file_info: PathBuf,
    /// Last modified time.
    pub changed_date_time: DateTime<Utc>,
    /// Internal ID.
    pub internal_id: String,
    /// Display name.
    pub name: String,
    /// Resource type.
    pub resource_type: ResourceType,
    /// Installation status.
    pub status: ResourceStatus,
    /// Mod metadata (if applicable).
    pub metadata: Option<Arc<ModMetadata>>,
    /// Enabled state.
    pub enabled: bool,
    /// Issues.
    pub issues: Vec<String>,
    /// Resolving state.
    pub is_resolving: bool,
    pub is_resolved: bool,
    pub resolution_ticket: u32,
    /// Size info.
    pub size_str: String,
    pub size_info: i64,
    /// Provider (CurseForge, Modrinth, etc.)
    pub provider: String,
    /// File hash for deduplication.
    pub file_hash: Option<String>,
}

impl Resource {
    pub fn new(file_info: PathBuf) -> Self {
        let internal_id = Uuid::new_v4().to_string();
        let name = file_info.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown")
            .to_string();
        
        Self {
            file_info,
            changed_date_time: Utc::now(),
            internal_id,
            name,
            resource_type: ResourceType::Unknown,
            status: ResourceStatus::Unknown,
            metadata: None,
            enabled: true,
            issues: Vec::new(),
            is_resolving: false,
            is_resolved: false,
            resolution_ticket: 0,
            size_str: String::new(),
            size_info: 0,
            provider: String::new(),
            file_hash: None,
        }
    }

    pub fn fileinfo(&self) -> &PathBuf {
        &self.file_info
    }

    pub fn date_time_changed(&self) -> DateTime<Utc> {
        self.changed_date_time
    }

    pub fn internal_id(&self) -> &str {
        &self.internal_id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn resource_type(&self) -> ResourceType {
        self.resource_type
    }

    pub fn status(&self) -> ResourceStatus {
        self.status
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn size_str(&self) -> &str {
        &self.size_str
    }

    pub fn size_info(&self) -> i64 {
        self.size_info
    }

    pub fn provider(&self) -> &str {
        &self.provider
    }

    pub fn set_status(&mut self, status: ResourceStatus) {
        self.status = status;
    }

    pub fn set_metadata(&mut self, metadata: ModMetadata) {
        self.metadata = Some(Arc::new(metadata));
    }

    pub fn metadata(&self) -> Option<&ModMetadata> {
        self.metadata.as_deref()
    }

    pub fn valid(&self) -> bool {
        self.resource_type != ResourceType::Unknown
    }

    pub fn homepage(&self) -> String {
        self.metadata.as_ref()
            .and_then(|m| m.custom.get("homepage"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn update_issues(&mut self, _instance: &crate::ely_launcher_core::base_instance::BaseInstanceData) {
        // Override in subclasses
        self.issues.clear();
    }

    pub fn has_issues(&self) -> bool {
        !self.issues.is_empty()
    }

    pub fn issues(&self) -> &[String] {
        &self.issues
    }

    pub fn compare(&self, other: &Resource, sort_type: SortType) -> i32 {
        match sort_type {
            SortType::Name => self.name.cmp(&other.name) as i32,
            SortType::Date => self.changed_date_time.cmp(&other.changed_date_time) as i32,
            SortType::Version => {
                let self_ver = self.metadata.as_ref().map(|m| &m.version).unwrap_or(&String::new());
                let other_ver = other.metadata.as_ref().map(|m| &m.version).unwrap_or(&String::new());
                self_ver.cmp(other_ver) as i32
            }
            SortType::Enabled => (other.enabled as i32) - (self.enabled as i32),
            SortType::Size => self.size_info.cmp(&other.size_info) as i32,
            SortType::Filename => self.file_info.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .cmp(other.file_info.file_name().and_then(|n| n.to_str()).unwrap_or("")) as i32,
            _ => 0,
        }
    }

    pub fn apply_filter(&self, filter: &regex::Regex) -> bool {
        filter.is_match(&self.name) || 
        filter.is_match(&self.file_info.to_string_lossy())
    }

    pub fn enable(&mut self, action: EnableAction) -> bool {
        let new_enabled = match action {
            EnableAction::Enable => true,
            EnableAction::Disable => false,
            EnableAction::Toggle => !self.enabled,
        };
        if new_enabled != self.enabled {
            self.enabled = new_enabled;
            true
        } else {
            false
        }
    }

    pub fn should_resolve(&self) -> bool {
        !self.is_resolving && !self.is_resolved
    }

    pub fn is_resolving(&self) -> bool {
        self.is_resolving
    }

    pub fn is_resolved(&self) -> bool {
        self.is_resolved
    }

    pub fn resolution_ticket(&self) -> u32 {
        self.resolution_ticket
    }

    pub fn set_resolving(&mut self, resolving: bool, ticket: u32) {
        self.is_resolving = resolving;
        self.resolution_ticket = ticket;
    }

    pub fn get_original_file_name(&self) -> String {
        self.file_info.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string()
    }

    pub fn destroy(&self, _index_dir: &Path, _preserve_metadata: bool, _attempt_trash: bool) -> bool {
        // Implementation would delete files
        true
    }

    pub fn destroy_metadata(&self, _index_dir: &Path) {
        // Implementation would delete metadata
    }

    pub fn is_sym_link(&self) -> bool {
        self.file_info.symlink_metadata().is_ok()
    }

    pub fn is_sym_link_under(&self, _inst_path: &Path) -> bool {
        false // Simplified
    }

    pub fn is_more_than_one_hard_link(&self) -> bool {
        std::fs::metadata(&self.file_info)
            .map(|m| m.nlink() > 1)
            .unwrap_or(false)
    }
}

impl Default for Resource {
    fn default() -> Self {
        Self::new(PathBuf::new())
    }
}

/// Mod details. Mirrors `ModDetails`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModDetails {
    pub mod_id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub authors: Vec<String>,
    pub licenses: Vec<ModLicense>,
    pub issue_tracker: String,
    pub side: ModSide,
    pub loaders: Vec<String>,
    pub mc_versions: Vec<String>,
    pub release_type: ReleaseType,
    pub dependencies: Vec<ModDependency>,
    pub icon_file: String,
    pub custom: HashMap<String, serde_json::Value>,
}

impl ModDetails {
    pub fn mc_versions_string(&self) -> String {
        self.mc_versions.join(", ")
    }

    pub fn loaders_string(&self) -> String {
        self.loaders.join(", ")
    }

    pub fn dependencies_string(&self) -> String {
        self.dependencies.iter()
            .map(|d| format!("{} ({})", d.mod_id, d.version_range))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
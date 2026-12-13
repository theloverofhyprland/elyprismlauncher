// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `WorldSave` from `launcher/minecraft/mod/WorldSave.h`.
//! Minecraft world save with level.dat metadata.

use crate::resource::{Resource, ResourceType, ResourceStatus};
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// World save metadata from level.dat.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldSaveMetadata {
    pub level_name: String,
    pub game_type: u8, // 0=survival, 1=creative, 2=adventure, 3=spectator
    pub hardcore: bool,
    pub allow_commands: bool,
    pub version: WorldVersion,
    pub last_played: i64,
    pub size_on_disk: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldVersion {
    pub name: String,
    pub id: u32,
    pub snapshot: bool,
}

/// World save resource. Mirrors `WorldSave`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSave {
    base: Resource,
    metadata: Option<WorldSaveMetadata>,
}

impl WorldSave {
    pub fn new(file_info: PathBuf) -> Self {
        let mut base = Resource::new(file_info);
        base.resource_type = ResourceType::Folder; // World saves are folders
        
        Self {
            base,
            metadata: None,
        }
    }

    pub fn from_file(file_path: &str) -> Self {
        Self::new(PathBuf::from(file_path))
    }

    pub fn level_name(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.level_name.as_str())
            .unwrap_or("")
    }

    pub fn game_type(&self) -> u8 {
        self.metadata.as_ref().map(|m| m.game_type).unwrap_or(0)
    }

    pub fn game_type_str(&self) -> &str {
        match self.game_type() {
            0 => "Survival",
            1 => "Creative",
            2 => "Adventure",
            3 => "Spectator",
            _ => "Unknown",
        }
    }

    pub fn is_hardcore(&self) -> bool {
        self.metadata.as_ref().map(|m| m.hardcore).unwrap_or(false)
    }

    pub fn allow_commands(&self) -> bool {
        self.metadata.as_ref().map(|m| m.allow_commands).unwrap_or(true)
    }

    pub fn version_name(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.version.name.as_str())
            .unwrap_or("")
    }

    pub fn version_id(&self) -> u32 {
        self.metadata.as_ref().map(|m| m.version.id).unwrap_or(0)
    }

    pub fn is_snapshot(&self) -> bool {
        self.metadata.as_ref().map(|m| m.version.snapshot).unwrap_or(false)
    }

    pub fn last_played(&self) -> DateTime<Utc> {
        let ts = self.metadata.as_ref().map(|m| m.last_played).unwrap_or(0);
        DateTime::from_timestamp(ts / 1000, 0).unwrap_or_else(Utc::now)
    }

    pub fn size_on_disk(&self) -> u64 {
        self.metadata.as_ref().map(|m| m.size_on_disk).unwrap_or(0)
    }

    pub fn size_on_disk_str(&self) -> String {
        crate::ely_launcher_core::string_utils::human_readable_file_size(
            self.size_on_disk() as f64, false, 1
        )
    }

    // Delegate to base
    pub fn fileinfo(&self) -> &PathBuf {
        self.base.fileinfo()
    }

    pub fn name(&self) -> &str {
        if let Some(meta) = &self.metadata {
            &meta.level_name
        } else {
            self.base.name()
        }
    }

    pub fn valid(&self) -> bool {
        self.base.valid() && self.metadata.is_some()
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ResourcePack` from `launcher/minecraft/mod/ResourcePack.h`.
//! Resource pack with pack.mcmeta metadata.

use crate::resource::{Resource, ResourceType, ResourceStatus};
use std::path::PathBuf;

/// Resource pack metadata from pack.mcmeta.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResourcePackMetadata {
    pub pack: PackMetadata,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct PackMetadata {
    pub pack_format: u32,
    pub description: String,
    pub supported_formats: Option<SupportedFormats>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SupportedFormats {
    pub min_inclusive: u32,
    pub max_inclusive: u32,
}

/// Resource pack resource. Mirrors `ResourcePack`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourcePack {
    base: Resource,
    metadata: Option<ResourcePackMetadata>,
}

impl ResourcePack {
    pub fn new(file_info: PathBuf) -> Self {
        let mut base = Resource::new(file_info);
        base.resource_type = ResourceType::ZipFile; // Resource packs are ZIP
        
        Self {
            base,
            metadata: None,
        }
    }

    pub fn from_file(file_path: &str) -> Self {
        Self::new(PathBuf::from(file_path))
    }

    pub fn pack_format(&self) -> Option<u32> {
        self.metadata.as_ref().map(|m| m.pack.pack_format)
    }

    pub fn description(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.pack.description.as_str())
            .unwrap_or("")
    }

    pub fn supported_formats(&self) -> Option<(u32, u32)> {
        self.metadata.as_ref().and_then(|m| m.pack.supported_formats.as_ref())
            .map(|f| (f.min_inclusive, f.max_inclusive))
    }

    pub fn is_compatible(&self, game_pack_format: u32) -> bool {
        if let Some((min, max)) = self.supported_formats() {
            game_pack_format >= min && game_pack_format <= max
        } else {
            self.pack_format().map(|f| f == game_pack_format).unwrap_or(false)
        }
    }

    // Delegate to base
    pub fn fileinfo(&self) -> &PathBuf {
        self.base.fileinfo()
    }

    pub fn name(&self) -> &str {
        self.base.name()
    }

    pub fn valid(&self) -> bool {
        self.base.valid() && self.metadata.is_some()
    }
}
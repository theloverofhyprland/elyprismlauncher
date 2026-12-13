// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `TexturePack` from `launcher/minecraft/mod/TexturePack.h`.
//! Texture pack with pack.mcmeta metadata.

use crate::resource::{Resource, ResourceType, ResourceStatus};
use std::path::PathBuf;

/// Texture pack metadata (same as resource pack).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TexturePackMetadata {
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

/// Texture pack resource. Mirrors `TexturePack`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TexturePack {
    base: Resource,
    metadata: Option<TexturePackMetadata>,
}

impl TexturePack {
    pub fn new(file_info: PathBuf) -> Self {
        let mut base = Resource::new(file_info);
        base.resource_type = ResourceType::ZipFile;
        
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
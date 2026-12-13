// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `DataPack` from `launcher/minecraft/mod/DataPack.h`.
//! Data pack with pack.mcmeta metadata.

use crate::resource::{Resource, ResourceType, ResourceStatus};
use std::path::PathBuf;

/// Data pack metadata from pack.mcmeta.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DataPackMetadata {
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

/// Data pack resource. Mirrors `DataPack`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DataPack {
    base: Resource,
    metadata: Option<DataPackMetadata>,
}

impl DataPack {
    pub fn new(file_info: PathBuf) -> Self {
        let mut base = Resource::new(file_info);
        base.resource_type = ResourceType::ZipFile; // Data packs are ZIP
        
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

    pub fn is_compatible(&self, game_pack_format: u32) -> bool {
        if let Some(meta) = &self.metadata {
            if let Some(formats) = &meta.pack.supported_formats {
                return game_pack_format >= formats.min_inclusive && game_pack_format <= formats.max_inclusive;
            }
            meta.pack.pack_format == game_pack_format
        } else {
            false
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
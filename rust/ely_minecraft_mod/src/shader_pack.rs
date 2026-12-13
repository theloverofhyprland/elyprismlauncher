// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ShaderPack` from `launcher/minecraft/mod/ShaderPack.h`.
//! Shader pack with shaderpack.mcmeta metadata.

use crate::resource::{Resource, ResourceType, ResourceStatus};
use std::path::PathBuf;

/// Shader pack metadata from shaderpack.mcmeta.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ShaderPackMetadata {
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub supports: Vec<String>, // e.g., "IRIS", "OPTIFINE"
}

impl ShaderPackMetadata {
    pub fn supports_iris(&self) -> bool {
        self.supports.iter().any(|s| s.eq_ignore_ascii_case("iris"))
    }

    pub fn supports_optifine(&self) -> bool {
        self.supports.iter().any(|s| s.eq_ignore_ascii_case("optifine"))
    }
}

/// Shader pack resource. Mirrors `ShaderPack`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ShaderPack {
    base: Resource,
    metadata: Option<ShaderPackMetadata>,
}

impl ShaderPack {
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

    pub fn shader_name(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.name.as_str())
            .unwrap_or("")
    }

    pub fn shader_version(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.version.as_str())
            .unwrap_or("")
    }

    pub fn author(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.author.as_str())
            .unwrap_or("")
    }

    pub fn description(&self) -> &str {
        self.metadata.as_ref()
            .map(|m| m.description.as_str())
            .unwrap_or("")
    }

    pub fn supports_iris(&self) -> bool {
        self.metadata.as_ref().map(|m| m.supports_iris()).unwrap_or(false)
    }

    pub fn supports_optifine(&self) -> bool {
        self.metadata.as_ref().map(|m| m.supports_optifine()).unwrap_or(false)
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
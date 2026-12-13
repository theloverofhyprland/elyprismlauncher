// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ShaderPackFolderModel` from `launcher/minecraft/mod/ShaderPackFolderModel.h`.
//! Model for displaying shader packs with Iris/OptiFine support filtering.

use crate::resource::Resource;
use crate::shader_pack::ShaderPack;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

/// Shader pack specific filter.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ShaderPackFilter {
    pub base: crate::resource_folder_model::ResourceFilter,
    pub require_iris: bool,
    pub require_optifine: bool,
    pub author_filter: String,
}

impl ShaderPackFilter {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Shader pack folder model. Mirrors `ShaderPackFolderModel`.
#[derive(Debug, Clone)]
pub struct ShaderPackFolderModel {
    base: crate::resource_folder_model::ResourceFolderModel,
    shader_filter: RwLock<ShaderPackFilter>,
    support_stats: RwLock<HashMap<String, usize>>, // "iris", "optifine", "both", "neither"
    author_stats: RwLock<HashMap<String, usize>>,
}

impl ShaderPackFolderModel {
    pub fn new(root_path: std::path::PathBuf) -> Self {
        Self {
            base: crate::resource_folder_model::ResourceFolderModel::new(root_path),
            shader_filter: RwLock::default(),
            support_stats: RwLock::default(),
            author_stats: RwLock::default(),
        }
    }

    pub fn add_shader_pack(&self, pack: Arc<ShaderPack>) {
        self.base.add_resource(pack.clone() as Arc<Resource>);
        
        let supports_iris = pack.supports_iris();
        let supports_optifine = pack.supports_optifine();
        
        let support_key = match (supports_iris, supports_optifine) {
            (true, true) => "both",
            (true, false) => "iris",
            (false, true) => "optifine",
            (false, false) => "neither",
        };
        
        *self.support_stats.write().entry(support_key.to_string()).or_insert(0) += 1;
        *self.author_stats.write().entry(pack.author().to_string()).or_insert(0) += 1;
    }

    pub fn get_shader_packs(&self) -> Vec<Arc<ShaderPack>> {
        let filter = self.shader_filter.read().clone();
        let resources = self.base.get_resources();
        
        resources.into_iter()
            .filter_map(|r| r.as_any().downcast_ref::<ShaderPack>())
            .filter(|p| self.matches_shader_filter(p, &filter))
            .cloned()
            .collect()
    }

    fn matches_shader_filter(&self, pack: &ShaderPack, filter: &ShaderPackFilter) -> bool {
        if !self.base.matches_filter(pack, &filter.base) {
            return false;
        }
        
        if filter.require_iris && !pack.supports_iris() {
            return false;
        }
        
        if filter.require_optifine && !pack.supports_optifine() {
            return false;
        }
        
        if !filter.author_filter.is_empty() {
            if !pack.author().to_lowercase().contains(&filter.author_filter.to_lowercase()) {
                return false;
            }
        }
        
        true
    }

    pub fn set_shader_filter(&self, filter: ShaderPackFilter) {
        *self.shader_filter.write() = filter;
    }

    pub fn support_stats(&self) -> HashMap<String, usize> {
        self.support_stats.read().clone()
    }

    pub fn author_stats(&self) -> HashMap<String, usize> {
        self.author_stats.read().clone()
    }

    // Delegate to base
    pub fn count(&self) -> usize {
        self.base.count()
    }

    pub fn filtered_count(&self) -> usize {
        self.get_shader_packs().len()
    }
}
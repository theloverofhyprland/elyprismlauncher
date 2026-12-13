// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ModFolderModel` from `launcher/minecraft/mod/ModFolderModel.h`.
//! Model for displaying mods with mod-specific filtering/sorting.

use crate::resource::Resource;
use crate::mod_info::Mod;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

/// Mod-specific filter.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ModFilter {
    pub base: crate::resource_folder_model::ResourceFilter,
    pub loader_filter: Vec<String>,      // Fabric, Forge, NeoForge, Quilt
    pub side_filter: Vec<String>,        // Client, Server, Both
    pub version_filter: Vec<String>,     // Minecraft versions
    pub release_type_filter: Vec<String>, // Release, Beta, Alpha
    pub dependency_filter: String,       // Mod ID to filter by requires/requiredBy
}

impl ModFilter {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Mod folder model. Mirrors `ModFolderModel`.
#[derive(Debug, Clone)]
pub struct ModFolderModel {
    base: crate::resource_folder_model::ResourceFolderModel,
    mod_filter: RwLock<ModFilter>,
    loader_stats: RwLock<HashMap<String, usize>>,
    version_stats: RwLock<HashMap<String, usize>>,
    side_stats: RwLock<HashMap<String, usize>>,
}

impl ModFolderModel {
    pub fn new(root_path: std::path::PathBuf) -> Self {
        Self {
            base: crate::resource_folder_model::ResourceFolderModel::new(root_path),
            mod_filter: RwLock::default(),
            loader_stats: RwLock::default(),
            version_stats: RwLock::default(),
            side_stats: RwLock::default(),
        }
    }

    pub fn add_mod(&self, mod_: Arc<Mod>) {
        self.base.add_resource(mod_ as Arc<Resource>);
        self.update_stats(&mod_);
    }

    fn update_stats(&self, mod_: &Mod) {
        for loader in mod_.loaders() {
            *self.loader_stats.write().entry(loader.clone()).or_insert(0) += 1;
        }
        for version in mod_.mc_versions() {
            *self.version_stats.write().entry(version.clone()).or_insert(0) += 1;
        }
        *self.side_stats.write().entry(format!("{:?}", mod_.side())).or_insert(0) += 1;
    }

    pub fn get_mods(&self) -> Vec<Arc<Mod>> {
        let filter = self.mod_filter.read().clone();
        let resources = self.base.get_resources();
        
        resources.into_iter()
            .filter_map(|r| r.as_any().downcast_ref::<Mod>())
            .filter(|m| self.matches_mod_filter(m, &filter))
            .cloned()
            .collect()
    }

    fn matches_mod_filter(&self, mod_: &Mod, filter: &ModFilter) -> bool {
        if !self.base.matches_filter(mod_, &filter.base) {
            return false;
        }
        
        if !filter.loader_filter.is_empty() {
            if !mod_.loaders().iter().any(|l| filter.loader_filter.contains(l)) {
                return false;
            }
        }
        
        if !filter.side_filter.is_empty() {
            if !filter.side_filter.contains(&format!("{:?}", mod_.side())) {
                return false;
            }
        }
        
        if !filter.version_filter.is_empty() {
            if !mod_.mc_versions().iter().any(|v| filter.version_filter.contains(v)) {
                return false;
            }
        }
        
        if !filter.release_type_filter.is_empty() {
            if !filter.release_type_filter.contains(&format!("{:?}", mod_.release_type())) {
                return false;
            }
        }
        
        if !filter.dependency_filter.is_empty() {
            let dep_filter = &filter.dependency_filter;
            let has_dep = mod_.dependencies().iter().any(|d| d.mod_id.contains(dep_filter)) ||
                         mod_.mod_id().contains(dep_filter);
            if !has_dep {
                return false;
            }
        }
        
        true
    }

    pub fn set_mod_filter(&self, filter: ModFilter) {
        *self.mod_filter.write() = filter;
    }

    pub fn loader_stats(&self) -> HashMap<String, usize> {
        self.loader_stats.read().clone()
    }

    pub fn version_stats(&self) -> HashMap<String, usize> {
        self.version_stats.read().clone()
    }

    pub fn side_stats(&self) -> HashMap<String, usize> {
        self.side_stats.read().clone()
    }

    // Delegate to base
    pub fn count(&self) -> usize {
        self.base.count()
    }

    pub fn filtered_count(&self) -> usize {
        self.get_mods().len()
    }
}
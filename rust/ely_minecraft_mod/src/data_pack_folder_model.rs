// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `DataPackFolderModel` from `launcher/minecraft/mod/DataPackFolderModel.h`.
//! Model for displaying data packs with pack format filtering.

use crate::resource::Resource;
use crate::data_pack::DataPack;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

/// Data pack specific filter.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct DataPackFilter {
    pub base: crate::resource_folder_model::ResourceFilter,
    pub pack_format_filter: Vec<u32>,
    pub compatibility_filter: Option<u32>, // Game pack format to check compatibility
}

impl DataPackFilter {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Data pack folder model. Mirrors `DataPackFolderModel`.
#[derive(Debug, Clone)]
pub struct DataPackFolderModel {
    base: crate::resource_folder_model::ResourceFolderModel,
    pack_filter: RwLock<DataPackFilter>,
    format_stats: RwLock<HashMap<u32, usize>>,
}

impl DataPackFolderModel {
    pub fn new(root_path: std::path::PathBuf) -> Self {
        Self {
            base: crate::resource_folder_model::ResourceFolderModel::new(root_path),
            pack_filter: RwLock::default(),
            format_stats: RwLock::default(),
        }
    }

    pub fn add_data_pack(&self, pack: Arc<DataPack>) {
        self.base.add_resource(pack.clone() as Arc<Resource>);
        if let Some(fmt) = pack.pack_format() {
            *self.format_stats.write().entry(fmt).or_insert(0) += 1;
        }
    }

    pub fn get_data_packs(&self) -> Vec<Arc<DataPack>> {
        let filter = self.pack_filter.read().clone();
        let resources = self.base.get_resources();
        
        resources.into_iter()
            .filter_map(|r| r.as_any().downcast_ref::<DataPack>())
            .filter(|p| self.matches_pack_filter(p, &filter))
            .cloned()
            .collect()
    }

    fn matches_pack_filter(&self, pack: &DataPack, filter: &DataPackFilter) -> bool {
        if !self.base.matches_filter(pack, &filter.base) {
            return false;
        }
        
        if !filter.pack_format_filter.is_empty() {
            if let Some(fmt) = pack.pack_format() {
                if !filter.pack_format_filter.contains(&fmt) {
                    return false;
                }
            } else {
                return false;
            }
        }
        
        if let Some(game_format) = filter.compatibility_filter {
            if !pack.is_compatible(game_format) {
                return false;
            }
        }
        
        true
    }

    pub fn set_pack_filter(&self, filter: DataPackFilter) {
        *self.pack_filter.write() = filter;
    }

    pub fn format_stats(&self) -> HashMap<u32, usize> {
        self.format_stats.read().clone()
    }

    // Delegate to base
    pub fn count(&self) -> usize {
        self.base.count()
    }

    pub fn filtered_count(&self) -> usize {
        self.get_data_packs().len()
    }
}
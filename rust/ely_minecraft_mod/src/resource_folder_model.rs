// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ResourceFolderModel` from `launcher/minecraft/mod/ResourceFolderModel.h`.
//! Model for displaying resources in a folder view.

use crate::resource::Resource;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::RwLock;

/// Filter for resource folder.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ResourceFilter {
    pub name_filter: String,
    pub type_filter: Option<crate::resource::ResourceType>,
    pub status_filter: Option<crate::resource::ResourceStatus>,
    pub enabled_only: bool,
    pub show_hidden: bool,
}

/// Sort configuration.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResourceSort {
    pub sort_type: crate::resource::SortType,
    pub ascending: bool,
}

impl Default for ResourceSort {
    fn default() -> Self {
        Self {
            sort_type: crate::resource::SortType::Name,
            ascending: true,
        }
    }
}

/// Resource folder model. Mirrors `ResourceFolderModel`.
#[derive(Debug, Clone)]
pub struct ResourceFolderModel {
    pub root_path: PathBuf,
    pub resources: RwLock<Vec<Arc<Resource>>>,
    pub filter: RwLock<ResourceFilter>,
    pub sort: RwLock<ResourceSort>,
    pub groups: RwLock<HashMap<String, Vec<Arc<Resource>>>>, // Grouped by type/provider
}

impl ResourceFolderModel {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
            resources: RwLock::new(Vec::new()),
            filter: RwLock::default(),
            sort: RwLock::default(),
            groups: RwLock::new(HashMap::new()),
        }
    }

    pub fn add_resource(&self, resource: Arc<Resource>) {
        self.resources.write().push(resource);
        self.invalidate_groups();
    }

    pub fn remove_resource(&self, internal_id: &str) -> bool {
        let mut resources = self.resources.write();
        let idx = resources.iter().position(|r| r.internal_id() == internal_id);
        if let Some(idx) = idx {
            resources.remove(idx);
            self.invalidate_groups();
            true
        } else {
            false
        }
    }

    pub fn get_resources(&self) -> Vec<Arc<Resource>> {
        let filter = self.filter.read().clone();
        let sort = self.sort.read().clone();
        let resources = self.resources.read();
        
        let mut filtered: Vec<_> = resources.iter()
            .filter(|r| self.matches_filter(r, &filter))
            .cloned()
            .collect();
        
        filtered.sort_by(|a, b| {
            let cmp = a.compare(b, sort.sort_type);
            if sort.ascending { cmp } else { -cmp }
        });
        
        filtered
    }

    fn matches_filter(&self, resource: &Resource, filter: &ResourceFilter) -> bool {
        if !filter.name_filter.is_empty() {
            let name_lower = resource.name().to_lowercase();
            if !name_lower.contains(&filter.name_filter.to_lowercase()) {
                return false;
            }
        }
        
        if let Some(t) = filter.type_filter {
            if resource.resource_type() != t {
                return false;
            }
        }
        
        if let Some(s) = filter.status_filter {
            if resource.status() != s {
                return false;
            }
        }
        
        if filter.enabled_only && !resource.enabled() {
            return false;
        }
        
        true
    }

    fn invalidate_groups(&self) {
        // Rebuild groups
        let resources = self.resources.read();
        let mut groups = HashMap::new();
        for r in resources.iter() {
            let key = format!("{:?}", r.resource_type());
            groups.entry(key).or_insert_with(Vec::new).push(r.clone());
        }
        *self.groups.write() = groups;
    }

    pub fn set_filter(&self, filter: ResourceFilter) {
        *self.filter.write() = filter;
    }

    pub fn set_sort(&self, sort: ResourceSort) {
        *self.sort.write() = sort;
    }

    pub fn get_groups(&self) -> HashMap<String, Vec<Arc<Resource>>> {
        self.groups.read().clone()
    }

    pub fn count(&self) -> usize {
        self.resources.read().len()
    }

    pub fn filtered_count(&self) -> usize {
        let filter = self.filter.read();
        self.resources.read().iter()
            .filter(|r| self.matches_filter(r, &filter))
            .count()
    }
}
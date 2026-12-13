// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `InstanceList` data structures from `launcher/InstanceList.h`.
//! Qt model/view and signals/slots deferred to Phase 3 (cxx-qt).

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::base_instance::{BaseInstanceData, ShortcutData};

/// Instance creation error. Mirrors `InstCreateError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstCreateError {
    NoCreateError = 0,
    NoSuchVersion = 1,
    UnknownCreateError = 2,
    InstExists = 3,
    CantCreateDir = 4,
}

/// Groups state. Mirrors `GroupsState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum GroupsState {
    NotLoaded = 0,
    Steady = 1,
    Dirty = 2,
}

/// Trash shortcut item. Mirrors `TrashShortcutItem`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrashShortcutItem {
    pub data: ShortcutData,
    pub trash_path: PathBuf,
}

/// Trash history item. Mirrors `TrashHistoryItem`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrashHistoryItem {
    pub id: String,
    pub path: PathBuf,
    pub trash_path: PathBuf,
    pub group_name: String,
    pub shortcuts: Vec<TrashShortcutItem>,
}

/// Instance list error. Mirrors `InstListError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstListError {
    NoError = 0,
    UnknownError = 1,
}

/// Instance list data (without Qt model). Mirrors `InstanceList` data members.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceListData {
    pub instances: Vec<BaseInstanceData>,
    pub group_name_cache: HashMap<String, usize>, // group -> count
    pub collapsed_groups: HashSet<String>,
    pub instance_group_index: HashMap<String, String>, // instance_id -> group_id
    pub instance_set: HashSet<String>,
    pub groups_loaded: bool,
    pub instances_probed: bool,
    pub trash_history: Vec<TrashHistoryItem>,
    pub inst_dir: PathBuf,
    pub total_play_time: i32,
    pub dirty: bool,
}

impl InstanceListData {
    pub fn new(inst_dir: PathBuf) -> Self {
        Self {
            inst_dir,
            ..Default::default()
        }
    }

    pub fn count(&self) -> usize {
        self.instances.len()
    }

    pub fn get_instance_by_id(&self, id: &str) -> Option<&BaseInstanceData> {
        self.instances.iter().find(|i| i.id() == id)
    }

    pub fn get_instance_mut_by_id(&mut self, id: &str) -> Option<&mut BaseInstanceData> {
        self.instances.iter_mut().find(|i| i.id() == id)
    }

    pub fn get_instance_index_by_id(&self, id: &str) -> Option<usize> {
        self.instances.iter().position(|i| i.id() == id)
    }

    pub fn get_groups(&self) -> Vec<String> {
        let mut groups: Vec<_> = self.group_name_cache.keys().cloned().collect();
        groups.sort();
        groups
    }

    pub fn is_group_collapsed(&self, group_name: &str) -> bool {
        self.collapsed_groups.contains(group_name)
    }

    pub fn get_instance_group(&self, instance_id: &str) -> Option<&String> {
        self.instance_group_index.get(instance_id)
    }

    pub fn set_instance_group(&mut self, instance_id: String, group_id: String) {
        // Remove from old group
        if let Some(old_group) = self.instance_group_index.get(&instance_id) {
            if let Some(count) = self.group_name_cache.get_mut(old_group) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    self.group_name_cache.remove(old_group);
                }
            }
        }

        // Add to new group
        *self.group_name_cache.entry(group_id.clone()).or_insert(0) += 1;
        self.instance_group_index.insert(instance_id, group_id);
    }

    pub fn delete_group(&mut self, group_name: &str) {
        // Move all instances in this group to ungrouped
        let instance_ids: Vec<_> = self.instance_group_index
            .iter()
            .filter(|(_, g)| *g == group_name)
            .map(|(id, _)| id.clone())
            .collect();

        for id in instance_ids {
            self.instance_group_index.remove(&id);
        }
        self.group_name_cache.remove(group_name);
    }

    pub fn rename_group(&mut self, src: &str, dst: &str) {
        if let Some(count) = self.group_name_cache.remove(src) {
            *self.group_name_cache.entry(dst.to_string()).or_insert(0) += count;
            for group in self.instance_group_index.values_mut() {
                if *group == src {
                    *group = dst.to_string();
                }
            }
        }
    }

    pub fn add_instance(&mut self, instance: BaseInstanceData) {
        let id = instance.id();
        self.instance_set.insert(id.clone());
        self.instances.push(instance);
    }

    pub fn remove_instance(&mut self, id: &str) -> bool {
        if let Some(pos) = self.instances.iter().position(|i| i.id() == id) {
            self.instances.remove(pos);
            self.instance_set.remove(id);
            self.instance_group_index.remove(id);
            true
        } else {
            false
        }
    }

    pub fn trash_instance(&mut self, id: &str) -> bool {
        if let Some(pos) = self.instances.iter().position(|i| i.id() == id) {
            let instance = self.instances.remove(pos);
            self.instance_set.remove(id);
            self.instance_group_index.remove(id);

            // Create trash history item
            let trash_item = TrashHistoryItem {
                id: instance.id(),
                path: instance.instance_root().clone(),
                trash_path: PathBuf::new(), // Would be set by actual trash operation
                group_name: instance.get_variable("group").cloned().unwrap_or_default(),
                shortcuts: instance.shortcuts().iter().map(|s| TrashShortcutItem {
                    data: s.clone(),
                    trash_path: PathBuf::new(),
                }).collect(),
            };
            self.trash_history.push(trash_item);
            true
        } else {
            false
        }
    }

    pub fn trashed_something(&self) -> bool {
        !self.trash_history.is_empty()
    }

    pub fn undo_trash_instance(&mut self) -> bool {
        if let Some(trash_item) = self.trash_history.pop() {
            // Restore would happen here
            true
        } else {
            false
        }
    }

    pub fn get_total_play_time(&self) -> i32 {
        self.total_play_time
    }

    pub fn update_total_play_time(&mut self) {
        self.total_play_time = self.instances.iter().map(|i| i.total_time_played() as i32).sum();
    }

    pub fn get_linked_instances_by_id(&self, id: &str) -> Vec<String> {
        if let Some(inst) = self.get_instance_by_id(id) {
            inst.linked_instances.clone()
        } else {
            Vec::new()
        }
    }

    pub fn get_staged_instance_path(&self) -> PathBuf {
        self.inst_dir.join("staging").join(uuid::Uuid::new_v4().to_string())
    }
}

/// Instance list model roles (for future cxx-qt bridge). Mirrors `AdditionalRoles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum InstanceListRole {
    GroupRole = 256, // Qt::UserRole
    InstancePointerRole = 0x34B1CB48,
    InstanceIDRole = 0x34B1CB49,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_instance_list_data() {
        let mut list = InstanceListData::new(PathBuf::from("/tmp/instances"));
        let inst = BaseInstanceData::new(PathBuf::from("/tmp/instances/test"));
        inst.set_name("Test".to_string());
        list.add_instance(inst);

        assert_eq!(list.count(), 1);
        assert!(list.get_instance_by_id("test").is_some());
    }

    #[test]
    fn test_group_management() {
        let mut list = InstanceListData::new(PathBuf::from("/tmp/instances"));
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/instances/test"));
        inst.set_name("Test".to_string());
        list.add_instance(inst);

        let id = "test".to_string();
        list.set_instance_group(id.clone(), "group1".to_string());
        assert_eq!(list.get_instance_group(&id), Some(&"group1".to_string()));

        list.rename_group("group1", "group2");
        assert_eq!(list.get_instance_group(&id), Some(&"group2".to_string()));

        list.delete_group("group2");
        assert!(list.get_instance_group(&id).is_none());
    }

    #[test]
    fn test_trash() {
        let mut list = InstanceListData::new(PathBuf::from("/tmp/instances"));
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/instances/test"));
        inst.set_name("Test".to_string());
        list.add_instance(inst);

        assert!(list.trash_instance("test"));
        assert!(list.trashed_something());
        assert!(list.undo_trash_instance());
    }
}
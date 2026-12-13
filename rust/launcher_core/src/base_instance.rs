// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `BaseInstance` data structures from `launcher/BaseInstance.h`.
//! Qt-specific parts (QObject, signals/slots) are deferred to Phase 3 (cxx-qt).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc};

use crate::message_level::MessageLevel;

/// Shortcut target. Mirrors `ShortcutTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ShortcutTarget {
    Desktop = 0,
    Applications = 1,
    Other = 2,
}

impl Default for ShortcutTarget {
    fn default() -> Self {
        ShortcutTarget::Other
    }
}

/// Shortcut data. Mirrors `ShortcutData`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ShortcutData {
    pub name: String,
    pub file_path: PathBuf,
    pub target: ShortcutTarget,
}

/// Instance status. Mirrors `BaseInstance::Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstanceStatus {
    Present = 0,
    Gone = 1,
}

impl Default for InstanceStatus {
    fn default() -> Self {
        InstanceStatus::Present
    }
}

/// Console settings functions. Mirrors `getConsoleMaxLines` / `shouldStopOnConsoleOverflow`.
pub fn get_console_max_lines(settings: &crate::settings::SettingsObject) -> i32 {
    settings.get("ConsoleMaxLines").and_then(|v| v.as_i64()).unwrap_or(1000) as i32
}

pub fn should_stop_on_console_overflow(settings: &crate::settings::SettingsObject) -> bool {
    settings.get("StopOnConsoleOverflow").and_then(|v| v.as_bool()).unwrap_or(false)
}

/// Base instance data (pure data, no Qt).
/// Mirrors the data members of `BaseInstance`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaseInstanceData {
    pub root_dir: PathBuf,
    pub name: String,
    pub icon_key: String,
    pub notes: String,
    pub pre_launch_command: String,
    pub post_exit_command: String,
    pub wrapper_command: String,
    pub is_running: bool,
    pub total_time_played: i64,
    pub last_time_played: i64,
    pub last_launch: DateTime<Utc>,
    pub status: InstanceStatus,
    pub crashed: bool,
    pub has_update: bool,
    pub has_broken_version: bool,
    pub shortcuts: Vec<ShortcutData>,
    pub linked_instances: Vec<String>,
    pub managed_pack: Option<ManagedPackInfo>,
    pub variables: HashMap<String, String>,
    pub legacy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ManagedPackInfo {
    pub pack_type: String,
    pub pack_id: String,
    pub pack_name: String,
    pub version_id: String,
    pub version_name: String,
}

impl BaseInstanceData {
    pub fn new(root_dir: PathBuf) -> Self {
        Self {
            root_dir,
            last_launch: Utc::now(),
            ..Default::default()
        }
    }

    pub fn id(&self) -> String {
        // In C++, ID is determined by launcher internally
        // Here we use the directory name as a simple identifier
        self.root_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string()
    }

    pub fn instance_root(&self) -> &PathBuf {
        &self.root_dir
    }

    pub fn game_root(&self) -> &PathBuf {
        &self.root_dir
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }

    pub fn window_title(&self) -> String {
        if self.name.is_empty() {
            "Unnamed Instance".to_string()
        } else {
            self.name.clone()
        }
    }

    pub fn icon_key(&self) -> &str {
        &self.icon_key
    }

    pub fn set_icon_key(&mut self, key: String) {
        self.icon_key = key;
    }

    pub fn notes(&self) -> &str {
        &self.notes
    }

    pub fn set_notes(&mut self, notes: String) {
        self.notes = notes;
    }

    pub fn register_shortcut(&mut self, shortcut: ShortcutData) {
        self.shortcuts.push(shortcut);
    }

    pub fn shortcuts(&self) -> &[ShortcutData] {
        &self.shortcuts
    }

    pub fn set_shortcuts(&mut self, shortcuts: Vec<ShortcutData>) {
        self.shortcuts = shortcuts;
    }

    pub fn set_managed_pack(
        &mut self,
        pack_type: String,
        pack_id: String,
        pack_name: String,
        version_id: String,
        version_name: String,
    ) {
        self.managed_pack = Some(ManagedPackInfo {
            pack_type,
            pack_id,
            pack_name,
            version_id,
            version_name,
        });
    }

    pub fn is_managed_pack(&self) -> bool {
        self.managed_pack.is_some()
    }

    pub fn last_launch(&self) -> DateTime<Utc> {
        self.last_launch
    }

    pub fn set_last_launch(&mut self, time: DateTime<Utc>) {
        self.last_launch = time;
    }

    pub fn total_time_played(&self) -> i64 {
        self.total_time_played
    }

    pub fn last_time_played(&self) -> i64 {
        self.last_time_played
    }

    pub fn reset_time_played(&mut self) {
        self.total_time_played = 0;
        self.last_time_played = 0;
    }

    pub fn add_linked_instance(&mut self, id: String) {
        if !self.linked_instances.contains(&id) {
            self.linked_instances.push(id);
        }
    }

    pub fn remove_linked_instance(&mut self, id: &str) -> bool {
        let len = self.linked_instances.len();
        self.linked_instances.retain(|x| x != id);
        self.linked_instances.len() != len
    }

    pub fn is_linked_to(&self, id: &str) -> bool {
        self.linked_instances.contains(&id.to_string())
    }

    pub fn get_variable(&self, key: &str) -> Option<&String> {
        self.variables.get(key)
    }

    pub fn set_variable(&mut self, key: String, value: String) {
        self.variables.insert(key, value);
    }
}

/// Trait for instance-specific behavior (to be implemented by concrete instance types).
/// Mirrors the pure virtual functions of `BaseInstance`.
pub trait InstanceImpl {
    fn instance_type(&self) -> &str;
    fn mods_root(&self) -> &PathBuf;
    fn traits(&self) -> std::collections::HashSet<String>;
    fn extra_arguments(&self) -> Vec<String>;
    fn instance_config_folder(&self) -> PathBuf;
    fn get_log_file_search_paths(&self) -> Vec<PathBuf>;
    fn get_statusbar_description(&self) -> String;
    fn get_variables(&self) -> HashMap<String, String>;
    fn can_launch(&self) -> bool;
    fn can_edit(&self) -> bool;
    fn can_export(&self) -> bool;
    fn type_name(&self) -> &str;
    fn verbose_description(&self, session: &AuthSession, target: Option<&MinecraftTarget>) -> Vec<String>;
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AuthSession {
    pub username: String,
    pub uuid: String,
    pub access_token: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MinecraftTarget {
    pub host: String,
    pub port: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_instance_data() {
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/test-instance"));
        inst.set_name("Test Instance".to_string());
        inst.set_icon_key("test_icon".to_string());

        assert_eq!(inst.id(), "test-instance");
        assert_eq!(inst.name(), "Test Instance");
        assert_eq!(inst.window_title(), "Test Instance");
    }

    #[test]
    fn test_shortcuts() {
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/test"));
        inst.register_shortcut(ShortcutData {
            name: "Desktop Shortcut".to_string(),
            file_path: PathBuf::from("/home/user/Desktop/test.desktop"),
            target: ShortcutTarget::Desktop,
        });
        assert_eq!(inst.shortcuts().len(), 1);
    }

    #[test]
    fn test_managed_pack() {
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/test"));
        inst.set_managed_pack(
            "modrinth".to_string(),
            "pack123".to_string(),
            "Test Pack".to_string(),
            "ver456".to_string(),
            "1.0.0".to_string(),
        );
        assert!(inst.is_managed_pack());
    }

    #[test]
    fn test_linked_instances() {
        let mut inst = BaseInstanceData::new(PathBuf::from("/tmp/test"));
        inst.add_linked_instance("instance1".to_string());
        inst.add_linked_instance("instance2".to_string());
        assert!(inst.is_linked_to("instance1"));
        assert!(inst.remove_linked_instance("instance1"));
        assert!(!inst.is_linked_to("instance1"));
    }
}
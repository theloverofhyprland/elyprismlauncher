// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `InstanceName` and `InstanceTask` from `launcher/InstanceTask.h/cpp`.
//! UI dialog functions (askForChangingInstanceName, askIfShouldUpdate, askIfShouldDeleteSaves)
//! are deferred to Phase 3 (cxx-qt).

use serde::{Deserialize, Serialize};

/// Instance name change result. Mirrors `InstanceNameChange`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum InstanceNameChange {
    ShouldChange = 0,
    ShouldKeep = 1,
}

/// Update decision. Mirrors `ShouldUpdate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ShouldUpdate {
    Update = 0,
    SkipUpdating = 1,
    Cancel = 2,
}

/// Delete saves decision. Mirrors `ShouldDeleteSaves`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ShouldDeleteSaves {
    NotAsked = 0,
    Yes = 1,
    No = 2,
}

/// Instance name container. Mirrors `InstanceName`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceName {
    original_name: String,
    original_version: String,
    modified_name: String,
}

impl InstanceName {
    pub fn new(name: String, version: String) -> Self {
        Self {
            original_name: name,
            original_version: version,
            modified_name: String::new(),
        }
    }

    pub fn modified_name(&self) -> &str {
        if !self.modified_name.is_empty() {
            &self.modified_name
        } else {
            &self.original_name
        }
    }

    pub fn original_name(&self) -> &str {
        &self.original_name
    }

    pub fn name(&self) -> String {
        if !self.modified_name.is_empty() {
            self.modified_name()
        } else if !self.original_version.is_empty() {
            format!("{} {}", self.original_name, self.original_version)
        } else {
            self.original_name.clone()
        }
    }

    pub fn version(&self) -> &str {
        &self.original_version
    }

    pub fn set_name(&mut self, name: String) {
        self.modified_name = name;
    }

    pub fn copy_from(&mut self, other: &InstanceName) {
        self.original_name = other.original_name.clone();
        self.original_version = other.original_version.clone();
        self.modified_name = other.modified_name.clone();
    }
}

/// Instance task base. Mirrors `InstanceTask` data members (without QObject/Task).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceTaskData {
    pub instance_name: InstanceName,
    pub global_settings: Option<String>, // Path to settings object
    pub inst_icon: String,
    pub inst_group: String,
    pub staging_path: String,
    pub confirm_update: bool,
    pub override_existing: bool,
    pub original_instance_id: String,
}

impl InstanceTaskData {
    pub fn new() -> Self {
        Self {
            confirm_update: true,
            ..Default::default()
        }
    }

    pub fn set_parent_settings(&mut self, settings: String) {
        self.global_settings = Some(settings);
    }

    pub fn set_staging_path(&mut self, path: String) {
        self.staging_path = path;
    }

    pub fn set_icon(&mut self, icon: String) {
        self.inst_icon = icon;
    }

    pub fn set_group(&mut self, group: String) {
        self.inst_group = group;
    }

    pub fn group(&self) -> &str {
        &self.inst_group
    }

    pub fn should_confirm_update(&self) -> bool {
        self.confirm_update
    }

    pub fn set_confirm_update(&mut self, confirm: bool) {
        self.confirm_update = confirm;
    }

    pub fn should_override(&self) -> bool {
        self.override_existing
    }

    pub fn original_instance_id(&self) -> &str {
        &self.original_instance_id
    }

    pub fn set_override(&mut self, override_: bool, instance_id: Option<String>) {
        self.override_existing = override_;
        if let Some(id) = instance_id {
            self.original_instance_id = id;
        }
    }
}

/// Pure logic functions (UI dialogs need cxx-qt bridge in Phase 3)

/// Determine if instance name should be changed (pure logic version).
/// The actual UI dialog is in Phase 3.
pub fn should_change_instance_name_logic(old_name: &str, new_name: &str) -> bool {
    // Logic: if new_name differs from old_name and includes version info
    old_name != new_name && !new_name.is_empty()
}

/// Determine update behavior (pure logic version).
pub fn should_update_logic(original_version_name: &str, skip_prompt: bool) -> ShouldUpdate {
    if skip_prompt {
        return ShouldUpdate::SkipUpdating;
    }
    // Default to creating new instance (safer)
    ShouldUpdate::SkipUpdating
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_instance_name() {
        let mut name = InstanceName::new("MyInstance".to_string(), "1.20.1".to_string());
        assert_eq!(name.name(), "MyInstance 1.20.1");
        assert_eq!(name.original_name(), "MyInstance");
        assert_eq!(name.version(), "1.20.1");

        name.set_name("CustomName".to_string());
        assert_eq!(name.name(), "CustomName");
        assert_eq!(name.modified_name(), "CustomName");
    }

    #[test]
    fn test_instance_name_no_version() {
        let name = InstanceName::new("SimpleInstance".to_string(), String::new());
        assert_eq!(name.name(), "SimpleInstance");
    }

    #[test]
    fn test_instance_task_data() {
        let mut task = InstanceTaskData::new();
        task.set_group("TestGroup".to_string());
        task.set_icon("icon.png".to_string());
        assert_eq!(task.group(), "TestGroup");
        assert!(task.should_confirm_update());
        task.set_confirm_update(false);
        assert!(!task.should_confirm_update());
    }

    #[test]
    fn test_should_change_logic() {
        assert!(should_change_instance_name_logic("Old", "New"));
        assert!(!should_change_instance_name_logic("Same", "Same"));
        assert!(!should_change_instance_name_logic("Old", ""));
    }
}
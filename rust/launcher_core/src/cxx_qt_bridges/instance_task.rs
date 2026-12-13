// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `InstanceTask` — mirrors `launcher/InstanceTask.h`.
//! Base class for instance manipulation tasks.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        // Forward declarations
        type SettingsObject;
        type Task;
        type InstanceName;
    }

    #[cxx_name = "InstanceNameChange"]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum InstanceNameChange {
        ShouldChange = 0,
        ShouldKeep = 1,
    }

    #[cxx_name = "ShouldUpdate"]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum ShouldUpdate {
        Update = 0,
        SkipUpdating = 1,
        Cancel = 2,
    }

    #[cxx_name = "ShouldDeleteSaves"]
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[repr(i32)]
    pub enum ShouldDeleteSaves {
        NotAsked = 0,
        Yes = 1,
        No = 2,
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        #[base = Task]
        type InstanceTask = super::InstanceTaskRust;

        // Properties
        #[qproperty(QString, instIcon)]
        #[qproperty(QString, instGroup)]
        #[qproperty(QString, stagingPath)]
        #[qproperty(bool, confirmUpdate)]
        #[qproperty(bool, overrideExisting)]

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "setParentSettings"]
        fn set_parent_settings(self: Pin<&mut Self>, settings: &SettingsObject);

        #[qinvokable]
        #[cxx_name = "setStagingPath"]
        fn set_staging_path(self: Pin<&mut Self>, path: &QString);

        #[qinvokable]
        #[cxx_name = "setIcon"]
        fn set_icon(self: Pin<&mut Self>, icon: &QString);

        #[qinvokable]
        #[cxx_name = "setGroup"]
        fn set_group(self: Pin<&mut Self>, group: &QString);

        #[qinvokable]
        #[cxx_name = "group"]
        fn group(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "shouldConfirmUpdate"]
        fn should_confirm_update(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "setConfirmUpdate"]
        fn set_confirm_update(self: Pin<&mut Self>, confirm: bool);

        #[qinvokable]
        #[cxx_name = "shouldOverride"]
        fn should_override(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "originalInstanceID"]
        fn original_instance_id(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setOverride"]
        fn set_override(self: Pin<&mut Self>, override_: bool, instance_id: &QString);

        // InstanceName methods
        #[qinvokable]
        #[cxx_name = "name"]
        fn name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "originalName"]
        fn original_name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "modifiedName"]
        fn modified_name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "version"]
        fn version(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setName"]
        fn set_name(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        #[cxx_name = "setNameFromOther"]
        fn set_name_from_other(self: Pin<&mut Self>, other: &InstanceTask);
    }

    #[derive(Debug, Clone)]
    struct InstanceName {
        original_name: QString,
        original_version: QString,
        modified_name: QString,
    }

    #[derive(Debug, Clone)]
    struct SettingsObject {
        // Settings object
    }

    #[derive(Debug, Clone)]
    struct Task {
        // Base task
    }
}

// Rust implementation
use super::super::instance_task::{InstanceTaskData, InstanceNameChange, ShouldUpdate, ShouldDeleteSaves};

#[derive(Default)]
pub struct InstanceTaskRust {
    data: InstanceTaskData,
}

impl ffi::InstanceTask {
    pub fn new() -> Self {
        Self {
            data: InstanceTaskData::new(),
        }
    }

    pub fn set_parent_settings(mut self: Pin<&mut Self>, _settings: &ffi::SettingsObject) {
        // Store settings reference
    }

    pub fn set_staging_path(mut self: Pin<&mut Self>, path: &QString) {
        self.as_mut().rust_mut().data.set_staging_path(path.to_string());
    }

    pub fn set_icon(mut self: Pin<&mut Self>, icon: &QString) {
        self.as_mut().rust_mut().data.set_icon(icon.to_string());
    }

    pub fn set_group(mut self: Pin<&mut Self>, group: &QString) {
        self.as_mut().rust_mut().data.set_group(group.to_string());
    }

    pub fn group(&self) -> QString {
        self.rust().data.group().into()
    }

    pub fn should_confirm_update(&self) -> bool {
        self.rust().data.should_confirm_update()
    }

    pub fn set_confirm_update(mut self: Pin<&mut Self>, confirm: bool) {
        self.as_mut().rust_mut().data.set_confirm_update(confirm);
    }

    pub fn should_override(&self) -> bool {
        self.rust().data.should_override()
    }

    pub fn original_instance_id(&self) -> QString {
        self.rust().data.original_instance_id().into()
    }

    pub fn set_override(mut self: Pin<&mut Self>, override_: bool, instance_id: &QString) {
        self.as_mut().rust_mut().data.set_override(override_, Some(instance_id.to_string()));
    }

    // InstanceName methods
    pub fn name(&self) -> QString {
        self.rust().data.instance_name.name().into()
    }

    pub fn original_name(&self) -> QString {
        self.rust().data.instance_name.original_name().into()
    }

    pub fn modified_name(&self) -> QString {
        self.rust().data.instance_name.modified_name().into()
    }

    pub fn version(&self) -> QString {
        self.rust().data.instance_name.version().into()
    }

    pub fn set_name(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().rust_mut().data.instance_name.set_name(name.to_string());
    }

    pub fn set_name_from_other(mut self: Pin<&mut Self>, other: &ffi::InstanceTask) {
        self.as_mut().rust_mut().data.instance_name.copy_from(&other.rust().data.instance_name);
    }
}

// Pure logic functions (UI dialogs in Phase 3 cxx-qt)
pub fn ask_for_changing_instance_name(_parent: &ffi::QObject, old_name: &QString, new_name: &QString) -> ffi::InstanceNameChange {
    if old_name != new_name && !new_name.is_empty() {
        ffi::InstanceNameChange::ShouldChange
    } else {
        ffi::InstanceNameChange::ShouldKeep
    }
}

pub fn ask_if_should_update(_parent: &ffi::QObject, _original_version_name: &QString, skip_prompt: bool) -> ffi::ShouldUpdate {
    if skip_prompt {
        ffi::ShouldUpdate::SkipUpdating
    } else {
        ffi::ShouldUpdate::SkipUpdating // Default to creating new instance
    }
}

pub fn ask_if_should_delete_saves(_parent: &ffi::QObject) -> ffi::ShouldDeleteSaves {
    ffi::ShouldDeleteSaves::No
}
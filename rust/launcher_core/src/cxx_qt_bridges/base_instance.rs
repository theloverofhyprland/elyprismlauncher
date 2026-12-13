// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `BaseInstance` — mirrors `launcher/BaseInstance.h`.
//! QObject with signals/slots for instance management.

use std::pin::Pin;
use cxx_qt_lib::{QString, QDateTime, QUrl};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qdatetime.h");
        type QDateTime = cxx_qt_lib::QDateTime;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;

        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;

        // Forward declarations
        type SettingsObject;
        type AuthSession;
        type MinecraftTarget;
        type BaseVersionList;
        type LaunchTask;
        type BaseInstance;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type BaseInstance = super::BaseInstanceRust;

        // Properties
        #[qproperty(QString, id)]
        #[qproperty(QString, name)]
        #[qproperty(QString, icon_key)]
        #[qproperty(QString, notes)]
        #[qproperty(bool, is_running)]
        #[qproperty(qint64, total_time_played)]
        #[qproperty(qint64, last_time_played)]
        #[qproperty(QDateTime, last_launch)]
        #[qproperty(QString, instance_root)]
        #[qproperty(QString, game_root)]
        #[qproperty(QString, mods_root)]
        #[qproperty(QString, instance_type)]
        #[qproperty(QString, window_title)]
        #[qproperty(QString, pre_launch_command)]
        #[qproperty(QString, post_exit_command)]
        #[qproperty(QString, wrapper_command)]
        #[qproperty(bool, is_managed_pack)]
        #[qproperty(QString, managed_pack_type)]
        #[qproperty(QString, managed_pack_id)]
        #[qproperty(QString, managed_pack_name)]
        #[qproperty(QString, managed_pack_version_id)]
        #[qproperty(QString, managed_pack_version_name)]
        #[qproperty(bool, has_version_broken)]
        #[qproperty(bool, has_update_available)]
        #[qproperty(bool, has_crashed)]
        #[qproperty(bool, can_launch)]
        #[qproperty(bool, can_edit)]
        #[qproperty(bool, can_export)]

        // Signals
        #[qsignal]
        fn propertiesChanged(self: Pin<&mut Self>, inst: &BaseInstance);

        #[qsignal]
        fn launchTaskChanged(self: Pin<&mut Self>, task: &LaunchTask);

        #[qsignal]
        fn runningStatusChanged(self: Pin<&mut Self>, running: bool);

        #[qsignal]
        fn profilerChanged(self: Pin<&mut Self>);

        #[qsignal]
        fn statusChanged(self: Pin<&mut Self>, from: i32, to: i32);

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "saveNow"]
        fn save_now(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "invalidate"]
        fn invalidate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "setName"]
        fn set_name(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        #[cxx_name = "syncInstanceDirName"]
        fn sync_instance_dir_name(self: Pin<&mut Self>, new_root: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "registerShortcut"]
        fn register_shortcut(self: Pin<&mut Self>, data: &ShortcutData);

        #[qinvokable]
        #[cxx_name = "setIconKey"]
        fn set_icon_key(self: Pin<&mut Self>, key: &QString);

        #[qinvokable]
        #[cxx_name = "setNotes"]
        fn set_notes(self: Pin<&mut Self>, notes: &QString);

        #[qinvokable]
        #[cxx_name = "setManagedPack"]
        fn set_managed_pack(self: Pin<&mut Self>, pack_type: &QString, id: &QString, name: &QString, version_id: &QString, version: &QString);

        #[qinvokable]
        #[cxx_name = "copyManagedPack"]
        fn copy_managed_pack(self: Pin<&mut Self>, other: &BaseInstance);

        #[qinvokable]
        #[cxx_name = "setLastLaunch"]
        fn set_last_launch(self: Pin<&mut Self>, val: qint64);

        #[qinvokable]
        #[cxx_name = "setVersionBroken"]
        fn set_version_broken(self: Pin<&mut Self>, value: bool);

        #[qinvokable]
        #[cxx_name = "setUpdateAvailable"]
        fn set_update_available(self: Pin<&mut Self>, value: bool);

        #[qinvokable]
        #[cxx_name = "setCrashed"]
        fn set_crashed(self: Pin<&mut Self>, value: bool);

        #[qinvokable]
        #[cxx_name = "reloadSettings"]
        fn reload_settings(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "getLogFileSearchPaths"]
        fn get_log_file_search_paths(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "getStatusbarDescription"]
        fn get_statusbar_description(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "instanceConfigFolder"]
        fn instance_config_folder(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "getVariables"]
        fn get_variables(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "typeName"]
        fn type_name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "updateRuntimeContext"]
        fn update_runtime_context(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "runtimeContext"]
        fn runtime_context(&self) -> RuntimeContext;

        #[qinvokable]
        #[cxx_name = "traits"]
        fn traits(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "extraArguments"]
        fn extra_arguments(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "createEnvironment"]
        fn create_environment(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "createLaunchEnvironment"]
        fn create_launch_environment(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "createUpdateTask"]
        fn create_update_task(&self) -> Vec<Box<Task>>;

        #[qinvokable]
        #[cxx_name = "createLaunchTask"]
        fn create_launch_task(self: Pin<&mut Self>, account: &AuthSession, target: &MinecraftTarget) -> Box<LaunchTask>;

        #[qinvokable]
        #[cxx_name = "getLaunchTask"]
        fn get_launch_task(&self) -> Option<Box<LaunchTask>>;

        #[qinvokable]
        #[cxx_name = "populateLaunchMenu"]
        fn populate_launch_menu(self: Pin<&mut Self>, menu: &mut QMenu);

        #[qinvokable]
        #[cxx_name = "verboseDescription"]
        fn verbose_description(&self, session: &AuthSession, target: &MinecraftTarget) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "currentStatus"]
        fn current_status(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "getLinkedInstances"]
        fn get_linked_instances(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "setLinkedInstances"]
        fn set_linked_instances(self: Pin<&mut Self>, list: &Vec<QString>);

        #[qinvokable]
        #[cxx_name = "addLinkedInstanceId"]
        fn add_linked_instance_id(self: Pin<&mut Self>, id: &QString);

        #[qinvokable]
        #[cxx_name = "removeLinkedInstanceId"]
        fn remove_linked_instance_id(self: Pin<&mut Self>, id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "isLinkedToInstanceId"]
        fn is_linked_to_instance_id(&self, id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "isLegacy"]
        fn is_legacy(&self) -> bool;
    }

    // Helper types
    #[derive(Debug, Clone)]
    struct ShortcutData {
        name: QString,
        file_path: QString,
        target: i32, // ShortcutTarget enum
    }

    #[derive(Debug, Clone)]
    struct RuntimeContext {
        java_architecture: QString,
        java_real_architecture: QString,
        system: QString,
    }

    #[derive(Debug, Clone)]
    struct AuthSession {
        username: QString,
        uuid: QString,
        access_token: QString,
    }

    #[derive(Debug, Clone)]
    struct MinecraftTarget {
        host: QString,
        port: i32,
    }

    #[derive(Debug, Clone)]
    struct Task {
        // Base task
    }

    #[derive(Debug, Clone)]
    struct LaunchTask {
        // Launch task
    }

    #[derive(Debug, Clone)]
    struct QMenu {
        // Menu
    }
}

// Rust implementation
use super::super::base_instance::{BaseInstanceData, ShortcutData as RustShortcutData, InstanceStatus};

#[derive(Default)]
pub struct BaseInstanceRust {
    data: BaseInstanceData,
}

impl BaseInstanceRust {
    pub fn new(root_dir: String) -> Self {
        Self {
            data: BaseInstanceData::new(std::path::PathBuf::from(root_dir)),
        }
    }

    pub fn data(&self) -> &BaseInstanceData {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut BaseInstanceData {
        &mut self.data
    }
}

impl ffi::BaseInstance {
    // Property getters
    pub fn id(&self) -> QString {
        self.rust().data.id().into()
    }

    pub fn name(&self) -> QString {
        self.rust().data.name().into()
    }

    pub fn set_name(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().rust_mut().data.set_name(name.to_string());
    }

    pub fn icon_key(&self) -> QString {
        self.rust().data.icon_key().into()
    }

    pub fn set_icon_key(mut self: Pin<&mut Self>, key: &QString) {
        self.as_mut().rust_mut().data.set_icon_key(key.to_string());
    }

    pub fn notes(&self) -> QString {
        self.rust().data.notes().into()
    }

    pub fn set_notes(mut self: Pin<&mut Self>, notes: &QString) {
        self.as_mut().rust_mut().data.set_notes(notes.to_string());
    }

    pub fn is_running(&self) -> bool {
        self.rust().data.is_running
    }

    pub fn total_time_played(&self) -> i64 {
        self.rust().data.total_time_played
    }

    pub fn last_time_played(&self) -> i64 {
        self.rust().data.last_time_played
    }

    pub fn last_launch(&self) -> cxx_qt_lib::QDateTime {
        // Convert chrono DateTime to QDateTime
        let dt = self.rust().data.last_launch;
        let msecs = dt.timestamp_millis();
        cxx_qt_lib::QDateTime::fromMSecsSinceEpoch(msecs)
    }

    pub fn set_last_launch(mut self: Pin<&mut Self>, val: i64) {
        use chrono::{DateTime, Utc, TimeZone};
        let dt = Utc.timestamp_millis_opt(val).single().unwrap_or_else(Utc::now);
        self.as_mut().rust_mut().data.set_last_launch(dt);
    }

    pub fn instance_root(&self) -> QString {
        self.rust().data.instance_root().to_string_lossy().into()
    }

    pub fn game_root(&self) -> QString {
        self.rust().data.game_root().to_string_lossy().into()
    }

    pub fn mods_root(&self) -> QString {
        // Pure virtual in C++, return instance_root as default
        self.instance_root()
    }

    pub fn instance_type(&self) -> QString {
        // Pure virtual, return base type
        "BaseInstance".into()
    }

    pub fn window_title(&self) -> QString {
        self.rust().data.window_title().into()
    }

    pub fn pre_launch_command(&self) -> QString {
        self.rust().data.pre_launch_command.clone().into()
    }

    pub fn post_exit_command(&self) -> QString {
        self.rust().data.post_exit_command.clone().into()
    }

    pub fn wrapper_command(&self) -> QString {
        self.rust().data.wrapper_command.clone().into()
    }

    pub fn is_managed_pack(&self) -> bool {
        self.rust().data.is_managed_pack()
    }

    pub fn managed_pack_type(&self) -> QString {
        self.rust().data.managed_pack.as_ref().map(|m| m.pack_type.clone()).unwrap_or_default().into()
    }

    pub fn managed_pack_id(&self) -> QString {
        self.rust().data.managed_pack.as_ref().map(|m| m.pack_id.clone()).unwrap_or_default().into()
    }

    pub fn managed_pack_name(&self) -> QString {
        self.rust().data.managed_pack.as_ref().map(|m| m.pack_name.clone()).unwrap_or_default().into()
    }

    pub fn managed_pack_version_id(&self) -> QString {
        self.rust().data.managed_pack.as_ref().map(|m| m.version_id.clone()).unwrap_or_default().into()
    }

    pub fn managed_pack_version_name(&self) -> QString {
        self.rust().data.managed_pack.as_ref().map(|m| m.version_name.clone()).unwrap_or_default().into()
    }

    pub fn set_managed_pack(mut self: Pin<&mut Self>, pack_type: &QString, id: &QString, name: &QString, version_id: &QString, version: &QString) {
        self.as_mut().rust_mut().data.set_managed_pack(
            pack_type.to_string(),
            id.to_string(),
            name.to_string(),
            version_id.to_string(),
            version.to_string(),
        );
    }

    pub fn copy_managed_pack(mut self: Pin<&mut Self>, other: &ffi::BaseInstance) {
        if let Some(pack) = other.rust().data.managed_pack.clone() {
            self.as_mut().rust_mut().data.set_managed_pack(
                pack.pack_type, pack.pack_id, pack.pack_name, pack.version_id, pack.version_name
            );
        }
    }

    pub fn has_version_broken(&self) -> bool {
        self.rust().data.has_broken_version
    }

    pub fn set_version_broken(mut self: Pin<&mut Self>, value: bool) {
        self.as_mut().rust_mut().data.has_broken_version = value;
        // Emit propertiesChanged
    }

    pub fn has_update_available(&self) -> bool {
        self.rust().data.has_update
    }

    pub fn set_update_available(mut self: Pin<&mut Self>, value: bool) {
        self.as_mut().rust_mut().data.has_update = value;
    }

    pub fn has_crashed(&self) -> bool {
        self.rust().data.crashed
    }

    pub fn set_crashed(mut self: Pin<&mut Self>, value: bool) {
        self.as_mut().rust_mut().data.crashed = value;
    }

    pub fn can_launch(&self) -> bool {
        self.rust().data.can_launch()
    }

    pub fn can_edit(&self) -> bool {
        // Pure virtual
        true
    }

    pub fn can_export(&self) -> bool {
        // Pure virtual
        true
    }

    pub fn save_now(self: Pin<&mut Self>) {
        // Pure virtual - implemented by subclass
    }

    pub fn invalidate(self: Pin<&mut Self>) {
        self.as_mut().rust_mut().data.status = InstanceStatus::Gone;
    }

    pub fn sync_instance_dir_name(&self, _new_root: &QString) -> bool {
        // Pure virtual
        true
    }

    pub fn register_shortcut(mut self: Pin<&mut Self>, data: &ffi::ShortcutData) {
        let shortcut = RustShortcutData {
            name: data.name.to_string(),
            file_path: std::path::PathBuf::from(data.file_path.to_string()),
            target: match data.target {
                0 => super::super::base_instance::ShortcutTarget::Desktop,
                1 => super::super::base_instance::ShortcutTarget::Applications,
                _ => super::super::base_instance::ShortcutTarget::Other,
            },
        };
        self.as_mut().rust_mut().data.register_shortcut(shortcut);
    }

    pub fn reload_settings(&self) -> bool {
        // Pure virtual
        true
    }

    pub fn get_log_file_search_paths(&self) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn get_statusbar_description(&self) -> QString {
        // Pure virtual
        "Base Instance".into()
    }

    pub fn instance_config_folder(&self) -> QString {
        // Pure virtual
        self.instance_root()
    }

    pub fn get_variables(&self) -> Vec<QString> {
        self.rust().data.variables.iter()
            .map(|(k, v)| format!("{}={}", k, v).into())
            .collect()
    }

    pub fn type_name(&self) -> QString {
        // Pure virtual
        "BaseInstance".into()
    }

    pub fn update_runtime_context(mut self: Pin<&mut Self>) {
        // Implemented in subclass
    }

    pub fn runtime_context(&self) -> ffi::RuntimeContext {
        let ctx = &self.rust().data.runtime_context;
        ffi::RuntimeContext {
            java_architecture: ctx.java_architecture.clone().into(),
            java_real_architecture: ctx.java_real_architecture.clone().into(),
            system: ctx.system.clone().into(),
        }
    }

    pub fn traits(&self) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn extra_arguments(&self) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn create_environment(&self) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn create_launch_environment(&self) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn create_update_task(&self) -> Vec<Box<ffi::Task>> {
        // Pure virtual
        Vec::new()
    }

    pub fn create_launch_task(mut self: Pin<&mut Self>, _account: &ffi::AuthSession, _target: &ffi::MinecraftTarget) -> Box<ffi::LaunchTask> {
        // Pure virtual
        Box::new(ffi::LaunchTask::default())
    }

    pub fn get_launch_task(&self) -> Option<Box<ffi::LaunchTask>> {
        None
    }

    pub fn populate_launch_menu(self: Pin<&mut Self>, _menu: &mut ffi::QMenu) {
        // Pure virtual
    }

    pub fn verbose_description(&self, _session: &ffi::AuthSession, _target: &ffi::MinecraftTarget) -> Vec<QString> {
        // Pure virtual
        Vec::new()
    }

    pub fn current_status(&self) -> i32 {
        match self.rust().data.status {
            InstanceStatus::Present => 0,
            InstanceStatus::Gone => 1,
        }
    }

    pub fn get_linked_instances(&self) -> Vec<QString> {
        self.rust().data.linked_instances.iter().map(|s| s.clone().into()).collect()
    }

    pub fn set_linked_instances(mut self: Pin<&mut Self>, list: &Vec<QString>) {
        self.as_mut().rust_mut().data.linked_instances = list.iter().map(|s| s.to_string()).collect();
    }

    pub fn add_linked_instance_id(mut self: Pin<&mut Self>, id: &QString) {
        self.as_mut().rust_mut().data.add_linked_instance(id.to_string());
    }

    pub fn remove_linked_instance_id(mut self: Pin<&mut Self>, id: &QString) -> bool {
        self.as_mut().rust_mut().data.remove_linked_instance(&id.to_string())
    }

    pub fn is_linked_to_instance_id(&self, id: &QString) -> bool {
        self.rust().data.is_linked_to(&id.to_string())
    }

    pub fn is_legacy(&self) -> bool {
        self.rust().data.legacy
    }
}
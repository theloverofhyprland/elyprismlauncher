// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `InstanceList` — mirrors `launcher/InstanceList.h`.
//! QAbstractListModel for instance listing and grouping.

use std::pin::Pin;
use cxx_qt_lib::{QString, QVariant, QModelIndex, QSet, QMap};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QAbstractListModel >);
        type QAbstractListModel;

        include!(< QModelIndex >);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(< QVariant >);
        type QVariant = cxx_qt_lib::QVariant;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qset.h");
        type QSet = cxx_qt_lib::QSet;

        include!("cxx-qt-lib/qmap.h");
        type QMap = cxx_qt_lib::QMap;

        include!(< QMimeData >);
        type QMimeData;

        // Forward declarations
        type BaseInstance;
        type SettingsObject;
        type InstanceTask;
        type Task;
        type InstanceName;
        type ShortcutData;
        type GroupId;
        type InstanceId;

        #[cxx_name = "InstCreateError"]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(i32)]
        pub enum InstCreateError {
            NoCreateError = 0,
            NoSuchVersion = 1,
            UnknownCreateError = 2,
            InstExists = 3,
            CantCreateDir = 4,
        }

        #[cxx_name = "InstListError"]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(i32)]
        pub enum InstListError {
            NoError = 0,
            UnknownError = 1,
        }
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        type InstanceList = super::InstanceListRust;

        // Properties
        #[qproperty(int, count)]

        // Signals
        #[qsignal]
        fn dataIsInvalid(self: Pin<&mut Self>);

        #[qsignal]
        fn instancesChanged(self: Pin<&mut Self>);

        #[qsignal]
        fn instanceSelectRequest(self: Pin<&mut Self>, instance_id: &QString);

        #[qsignal]
        fn groupsChanged(self: Pin<&mut Self>, groups: &QSet<QString>);

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "loadList"]
        fn load_list(self: Pin<&mut Self>) -> i32; // InstListError

        #[qinvokable]
        #[cxx_name = "saveNow"]
        fn save_now(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "getInstanceById"]
        fn get_instance_by_id(&self, id: &QString) -> Option<Box<BaseInstance>>;

        #[qinvokable]
        #[cxx_name = "getInstanceByManagedName"]
        fn get_instance_by_managed_name(&self, managed_name: &QString) -> Option<Box<BaseInstance>>;

        #[qinvokable]
        #[cxx_name = "getInstanceIndexById"]
        fn get_instance_index_by_id(&self, id: &QString) -> QModelIndex;

        #[qinvokable]
        #[cxx_name = "getGroups"]
        fn get_groups(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "isGroupCollapsed"]
        fn is_group_collapsed(&self, group_name: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "getInstanceGroup"]
        fn get_instance_group(&self, id: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "setInstanceGroup"]
        fn set_instance_group(self: Pin<&mut Self>, id: &QString, name: &QString);

        #[qinvokable]
        #[cxx_name = "deleteGroup"]
        fn delete_group(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        #[cxx_name = "renameGroup"]
        fn rename_group(self: Pin<&mut Self>, src: &QString, dst: &QString);

        #[qinvokable]
        #[cxx_name = "trashInstance"]
        fn trash_instance(self: Pin<&mut Self>, id: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "trashedSomething"]
        fn trashed_something(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "undoTrashInstance"]
        fn undo_trash_instance(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        #[cxx_name = "deleteInstance"]
        fn delete_instance(self: Pin<&mut Self>, id: &QString);

        #[qinvokable]
        #[cxx_name = "wrapInstanceTask"]
        fn wrap_instance_task(&self, task: &InstanceTask) -> Box<Task>;

        #[qinvokable]
        #[cxx_name = "getStagedInstancePath"]
        fn get_staged_instance_path(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "commitStagedInstance"]
        fn commit_staged_instance(self: Pin<&mut Self>, key_path: &QString, instance_name: &InstanceName, group_name: &QString, task: &InstanceTask) -> bool;

        #[qinvokable]
        #[cxx_name = "destroyStagingPath"]
        fn destroy_staging_path(self: Pin<&mut Self>, key_path: &QString) -> bool;

        #[qinvokable]
        #[cxx_name = "getTotalPlayTime"]
        fn get_total_play_time(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "supportedDragActions"]
        fn supported_drag_actions(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "supportedDropActions"]
        fn supported_drop_actions(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "canDropMimeData"]
        fn can_drop_mime_data(&self, data: &QMimeData, action: i32, row: i32, column: i32, parent: &QModelIndex) -> bool;

        #[qinvokable]
        #[cxx_name = "dropMimeData"]
        fn drop_mime_data(self: Pin<&mut Self>, data: &QMimeData, action: i32, row: i32, column: i32, parent: &QModelIndex) -> bool;

        #[qinvokable]
        #[cxx_name = "mimeTypes"]
        fn mime_types(&self) -> Vec<QString>;

        #[qinvokable]
        #[cxx_name = "mimeData"]
        fn mime_data(&self, indexes: &Vec<QModelIndex>) -> Box<QMimeData>;

        #[qinvokable]
        #[cxx_name = "getLinkedInstancesById"]
        fn get_linked_instances_by_id(&self, id: &QString) -> Vec<QString>;

        // QAbstractListModel overrides
        #[qinvokable]
        #[cxx_name = "rowCount"]
        fn row_count(&self, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_name = "data"]
        fn data(&self, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_name = "setData"]
        fn set_data(self: Pin<&mut Self>, index: &QModelIndex, value: &QVariant, role: i32) -> bool;

        #[qinvokable]
        #[cxx_name = "flags"]
        fn flags(&self, index: &QModelIndex) -> i32;

        // Roles
        #[cxx_name = "GroupRole"]
        const GROUP_ROLE: i32 = 256; // Qt::UserRole

        #[cxx_name = "InstancePointerRole"]
        const INSTANCE_POINTER_ROLE: i32 = 0x34B1CB48;

        #[cxx_name = "InstanceIDRole"]
        const INSTANCE_ID_ROLE: i32 = 0x34B1CB49;
    }

    // Helper types
    #[derive(Debug, Clone)]
    struct InstanceName {
        original_name: QString,
        original_version: QString,
        modified_name: QString,
    }

    #[derive(Debug, Clone)]
    struct ShortcutData {
        name: QString,
        file_path: QString,
        target: i32,
    }

    #[derive(Debug, Clone)]
    struct TrashShortcutItem {
        data: ShortcutData,
        trash_path: QString,
    }

    #[derive(Debug, Clone)]
    struct TrashHistoryItem {
        id: QString,
        path: QString,
        trash_path: QString,
        group_name: QString,
        shortcuts: Vec<TrashShortcutItem>,
    }
}

// Rust implementation
use super::super::instance_list::{InstanceListData, InstListError, GroupsState};

#[derive(Default)]
pub struct InstanceListRust {
    data: InstanceListData,
}

impl InstanceListRust {
    pub fn new(inst_dir: String) -> Self {
        Self {
            data: InstanceListData::new(std::path::PathBuf::from(inst_dir)),
        }
    }
}

impl ffi::InstanceList {
    pub fn count(&self) -> i32 {
        self.rust().data.count() as i32
    }

    pub fn load_list(mut self: Pin<&mut Self>) -> i32 {
        // Load instances from disk
        InstListError::NoError as i32
    }

    pub fn save_now(self: Pin<&mut Self>) {
        // Save to disk
    }

    pub fn get_instance_by_id(&self, id: &QString) -> Option<Box<ffi::BaseInstance>> {
        // Would return a BaseInstance bridge
        None
    }

    pub fn get_instance_by_managed_name(&self, _managed_name: &QString) -> Option<Box<ffi::BaseInstance>> {
        None
    }

    pub fn get_instance_index_by_id(&self, id: &QString) -> cxx_qt_lib::QModelIndex {
        if let Some(idx) = self.rust().data.get_instance_index_by_id(&id.to_string()) {
            cxx_qt_lib::QModelIndex::from_row_col(idx as i32, 0)
        } else {
            cxx_qt_lib::QModelIndex::invalid()
        }
    }

    pub fn get_groups(&self) -> Vec<QString> {
        self.rust().data.get_groups().into_iter().map(|s| s.into()).collect()
    }

    pub fn is_group_collapsed(&self, group_name: &QString) -> bool {
        self.rust().data.is_group_collapsed(&group_name.to_string())
    }

    pub fn get_instance_group(&self, id: &QString) -> QString {
        self.rust().data.get_instance_group(&id.to_string()).cloned().unwrap_or_default().into()
    }

    pub fn set_instance_group(mut self: Pin<&mut Self>, id: &QString, name: &QString) {
        self.as_mut().rust_mut().data.set_instance_group(id.to_string(), name.to_string());
    }

    pub fn delete_group(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().rust_mut().data.delete_group(&name.to_string());
    }

    pub fn rename_group(mut self: Pin<&mut Self>, src: &QString, dst: &QString) {
        self.as_mut().rust_mut().data.rename_group(&src.to_string(), &dst.to_string());
    }

    pub fn trash_instance(mut self: Pin<&mut Self>, id: &QString) -> bool {
        self.as_mut().rust_mut().data.trash_instance(&id.to_string())
    }

    pub fn trashed_something(&self) -> bool {
        self.rust().data.trashed_something()
    }

    pub fn undo_trash_instance(mut self: Pin<&mut Self>) -> bool {
        self.as_mut().rust_mut().data.undo_trash_instance()
    }

    pub fn delete_instance(mut self: Pin<&mut Self>, id: &QString) {
        self.as_mut().rust_mut().data.remove_instance(&id.to_string());
    }

    pub fn wrap_instance_task(&self, _task: &ffi::InstanceTask) -> Box<ffi::Task> {
        Box::new(ffi::Task::default())
    }

    pub fn get_staged_instance_path(&self) -> QString {
        self.rust().data.get_staged_instance_path().to_string_lossy().into()
    }

    pub fn commit_staged_instance(mut self: Pin<&mut Self>, _key_path: &QString, _instance_name: &ffi::InstanceName, _group_name: &QString, _task: &ffi::InstanceTask) -> bool {
        true
    }

    pub fn destroy_staging_path(self: Pin<&mut Self>, _key_path: &QString) -> bool {
        true
    }

    pub fn get_total_play_time(&self) -> i32 {
        self.rust().data.get_total_play_time()
    }

    pub fn supported_drag_actions(&self) -> i32 {
        0 // Qt::CopyAction | Qt::MoveAction
    }

    pub fn supported_drop_actions(&self) -> i32 {
        0
    }

    pub fn can_drop_mime_data(&self, _data: &ffi::QMimeData, _action: i32, _row: i32, _column: i32, _parent: &ffi::QModelIndex) -> bool {
        true
    }

    pub fn drop_mime_data(mut self: Pin<&mut Self>, _data: &ffi::QMimeData, _action: i32, _row: i32, _column: i32, _parent: &ffi::QModelIndex) -> bool {
        true
    }

    pub fn mime_types(&self) -> Vec<QString> {
        vec!["application/x-instance".into()]
    }

    pub fn mime_data(&self, _indexes: &Vec<ffi::QModelIndex>) -> Box<ffi::QMimeData> {
        Box::new(ffi::QMimeData::default())
    }

    pub fn get_linked_instances_by_id(&self, id: &QString) -> Vec<QString> {
        self.rust().data.get_linked_instances_by_id(&id.to_string()).into_iter().map(|s| s.into()).collect()
    }

    pub fn row_count(&self, parent: &ffi::QModelIndex) -> i32 {
        if parent.is_valid() {
            0
        } else {
            self.count()
        }
    }

    pub fn data(&self, index: &ffi::QModelIndex, role: i32) -> ffi::QVariant {
        let row = index.row() as usize;
        if row >= self.rust().data.instances.len() {
            return ffi::QVariant::default();
        }

        let inst = &self.rust().data.instances[row];

        match role {
            r if r == ffi::GROUP_ROLE => {
                if let Some(group) = self.rust().data.get_instance_group(&inst.id()) {
                    return ffi::QVariant::from(group.clone());
                }
            }
            r if r == ffi::INSTANCE_ID_ROLE => {
                return ffi::QVariant::from(inst.id().into());
            }
            r if r == ffi::INSTANCE_POINTER_ROLE => {
                // Would return pointer to BaseInstance bridge
                return ffi::QVariant::default();
            }
            0 => { // DisplayRole
                return ffi::QVariant::from(inst.name().into());
            }
            _ => {}
        }
        ffi::QVariant::default()
    }

    pub fn set_data(mut self: Pin<&mut Self>, index: &ffi::QModelIndex, value: &ffi::QVariant, role: i32) -> bool {
        let row = index.row() as usize;
        if row >= self.rust().data.instances.len() {
            return false;
        }

        if role == ffi::GROUP_ROLE {
            if let Some(group) = value.to_string() {
                let id = self.rust().data.instances[row].id();
                self.as_mut().rust_mut().data.set_instance_group(id, group);
                return true;
            }
        }
        false
    }

    pub fn flags(&self, index: &ffi::QModelIndex) -> i32 {
        if !index.is_valid() {
            return 0;
        }
        // Qt::ItemIsEnabled | Qt::ItemIsSelectable | Qt::ItemIsEditable | Qt::ItemIsDragEnabled | Qt::ItemIsDropEnabled
        0x00000001 | 0x00000002 | 0x00000004 | 0x00000020 | 0x00000040
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ResourceUpdateDialog` — mirrors `launcher/ui/dialogs/ResourceUpdateDialog.h`.
//! Dialog for checking and applying resource updates.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList, QDir};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_ResourceDownloadTaskPtr = cxx_qt_lib::QList<ResourceDownloadTaskPtr>;

        include!("launcher/ui/dialogs/ResourceUpdateDialog.h");
        type ResourceUpdateDialog;
        type BaseInstance;
        type ResourceFolderModel;
        type Resource;
        type CheckUpdateTask_Update;
        type ResourceDownloadTaskPtr;
        type ModrinthCheckUpdate;
        type FlameCheckUpdate;
        type ConcurrentTask;
        type ModPlatform_ModLoaderType;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ResourceUpdateDialogRust = super::ResourceUpdateDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "checkCandidates"]
        fn check_candidates(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "appendResource"]
        fn append_resource(self: Pin<&mut Self>, info: &CheckUpdateTask_Update, required_by: &QList<QString>);

        #[qinvokable]
        #[cxx_name = "getTasks"]
        fn get_tasks(&self) -> QList_ResourceDownloadTaskPtr;

        #[qinvokable]
        #[cxx_name = "indexDir"]
        fn index_dir(&self) -> QDir;

        #[qinvokable]
        #[cxx_name = "noUpdates"]
        fn no_updates(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "aborted"]
        fn aborted(&self) -> bool;

        #[qsignal]
        fn onMetadataEnsured(self: Pin<&mut Self>, resource: &Resource);

        #[qsignal]
        fn onMetadataFailed(self: Pin<&mut Self>, resource: &Resource, try_others: bool, first_choice: i32);
    }
}

#[derive(Default)]
pub struct ResourceUpdateDialogRust {
    parent: Option<Box<ffi::QWidget>>,
    instance: Option<Box<ffi::BaseInstance>>,
    resource_model: Option<Box<ffi::ResourceFolderModel>>,
    candidates: Vec<Box<ffi::Resource>>,
    modrinth_to_update: Vec<Box<ffi::Resource>>,
    flame_to_update: Vec<Box<ffi::Resource>>,
    second_try_metadata: Option<Box<ffi::ConcurrentTask>>,
    failed_metadata: Vec<(Box<ffi::Resource>, String)>,
    failed_check_update: Vec<(Box<ffi::Resource>, String, Box<ffi::QUrl>)>,
    tasks: Vec<(String, Box<ffi::ResourceDownloadTaskPtr>)>,
    no_updates: bool,
    aborted: bool,
    include_deps: bool,
    loaders_list: Vec<i32>,
}

impl ffi::ResourceUpdateDialogRust {
    pub fn new(
        parent: &ffi::QWidget,
        instance: &ffi::BaseInstance,
        resource_model: &ffi::ResourceFolderModel,
        candidates: &ffi::QList<ffi::Resource>,
        include_deps: bool,
        loaders_list: &ffi::QList<ffi::ModPlatform_ModLoaderType>,
    ) -> Self {
        let mut candidates_vec = Vec::new();
        for i in 0..candidates.size() {
            if let Some(res) = candidates.get(i) {
                candidates_vec.push(res.clone());
            }
        }
        let mut loaders = Vec::new();
        for i in 0..loaders_list.size() {
            if let Some(loader) = loaders_list.get(i) {
                loaders.push(loader);
            }
        }
        Self {
            parent: Some(Box::new(parent.clone())),
            instance: Some(Box::new(instance.clone())),
            resource_model: Some(Box::new(resource_model.clone())),
            candidates: candidates_vec,
            include_deps,
            loaders_list: loaders,
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn check_candidates(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn append_resource(mut self: Pin<&mut Self>, info: &ffi::CheckUpdateTask_Update, required_by: &ffi::QList<QString>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn get_tasks(&self) -> ffi::QList_ResourceDownloadTaskPtr {
        ffi::QList_ResourceDownloadTaskPtr::default()
    }

    pub fn index_dir(&self) -> ffi::QDir {
        ffi::QDir::default()
    }

    pub fn no_updates(&self) -> bool {
        self.no_updates
    }

    pub fn aborted(&self) -> bool {
        self.aborted
    }

    pub fn on_metadata_ensured(mut self: Pin<&mut Self>, _resource: &ffi::Resource) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_metadata_failed(mut self: Pin<&mut Self>, _resource: &ffi::Resource, _try_others: bool, _first_choice: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn ensure_metadata(&self) -> bool {
        false
    }
}

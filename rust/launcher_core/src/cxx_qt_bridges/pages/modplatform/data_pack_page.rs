// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `DataPackResourcePage` — mirrors `launcher/ui/pages/modplatform/DataPackPage.h`.
//! Data pack browsing and download page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QMap};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!(<QMap>);
        type QMap = cxx_qt_lib::QMap;

        include!("launcher/ui/pages/modplatform/DataPackPage.h");
        type DataPackResourcePage;

        include!("launcher/ui/pages/modplatform/ResourcePage.h");
        type ResourcePage;

        include!("launcher/ui/pages/modplatform/DataPackModel.h");
        type DataPackResourceModel;

        include!("modplatform/ModIndex.h");
        type IndexedPack;
        type IndexedVersion;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;

        include!("ui/dialogs/ResourceDownloadDialog.h");
        type DataPackDownloadDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type DataPackResourcePageRust = super::DataPackResourcePageRust;

        #[qinvokable]
        fn resourcesString(&self) -> QString;

        #[qinvokable]
        fn resourceString(&self) -> QString;

        #[qinvokable]
        fn supportsFiltering(&self) -> bool;

        #[qinvokable]
        fn urlHandlers(&self) -> QMap<QString, QString>;

        #[qinvokable]
        fn addResourceToPage(self: Pin<&mut Self>, pack: &IndexedPack, version: &IndexedVersion, folder_model: &ResourceFolderModel, download_reason: &QString);

        #[qinvokable]
        fn triggerSearch(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct DataPackResourcePageRust {
    instance_id: String,
}

impl ffi::DataPackResourcePageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn resourcesString(&self) -> QString {
        "data packs".into()
    }

    pub fn resourceString(&self) -> QString {
        "data pack".into()
    }

    pub fn supportsFiltering(&self) -> bool {
        false
    }

    pub fn urlHandlers(&self) -> QMap<QString, QString> {
        QMap::default()
    }

    pub fn addResourceToPage(self: Pin<&mut Self>, _pack: &ffi::IndexedPack, _version: &ffi::IndexedVersion, _folder_model: &ffi::ResourceFolderModel, _download_reason: &QString) {
    }

    pub fn triggerSearch(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ShaderPackResourcePage` — mirrors `launcher/ui/pages/modplatform/ShaderPackPage.h`.
//! Shader pack browsing and download page.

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

        include!("launcher/ui/pages/modplatform/ShaderPackPage.h");
        type ShaderPackResourcePage;

        include!("launcher/ui/pages/modplatform/ResourcePage.h");
        type ResourcePage;

        include!("launcher/ui/pages/modplatform/ShaderPackModel.h");
        type ShaderPackResourceModel;

        include!("modplatform/ModIndex.h");
        type IndexedPack;
        type IndexedVersion;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;

        include!("ui/dialogs/ResourceDownloadDialog.h");
        type ShaderPackDownloadDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ShaderPackResourcePageRust = super::ShaderPackResourcePageRust;

        #[qinvokable]
        fn resourcesString(&self) -> QString;

        #[qinvokable]
        fn resourceString(&self) -> QString;

        #[qinvokable]
        fn supportsFiltering(&self) -> bool;

        #[qinvokable]
        fn urlHandlers(&self) -> QMap<QString, QString>;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn addResourceToPage(self: Pin<&mut Self>, pack: &IndexedPack, version: &IndexedVersion, folder_model: &ResourceFolderModel, download_reason: &QString);

        #[qinvokable]
        fn triggerSearch(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ShaderPackResourcePageRust {
    instance_id: String,
}

impl ffi::ShaderPackResourcePageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn resourcesString(&self) -> QString {
        "shader packs".into()
    }

    pub fn resourceString(&self) -> QString {
        "shader pack".into()
    }

    pub fn supportsFiltering(&self) -> bool {
        false
    }

    pub fn urlHandlers(&self) -> QMap<QString, QString> {
        QMap::default()
    }

    pub fn helpPage(&self) -> QString {
        "shaderpack-platform".into()
    }

    pub fn addResourceToPage(self: Pin<&mut Self>, _pack: &ffi::IndexedPack, _version: &ffi::IndexedVersion, _folder_model: &ffi::ResourceFolderModel, _download_reason: &QString) {
    }

    pub fn triggerSearch(self: Pin<&mut Self>) {
    }
}
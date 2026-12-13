// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ModPage` — mirrors `launcher/ui/pages/modplatform/ModPage.h`.
//! Mod browsing and download page base class.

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

        include!("launcher/ui/pages/modplatform/ModPage.h");
        type ModPage;

        include!("launcher/ui/pages/modplatform/ResourcePage.h");
        type ResourcePage;

        include!("launcher/ui/pages/modplatform/ModModel.h");
        type ModModel;

        include!("launcher/ui/widgets/ModFilterWidget.h");
        type ModFilterWidget;

        include!("modplatform/ModIndex.h");
        type IndexedPack;
        type IndexedVersion;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;

        include!("ui/dialogs/ResourceDownloadDialog.h");
        type ModDownloadDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ModPageRust = super::ModPageRust;

        #[qinvokable]
        fn resourcesString(&self) -> QString;

        #[qinvokable]
        fn resourceString(&self) -> QString;

        #[qinvokable]
        fn urlHandlers(&self) -> QMap<QString, QString>;

        #[qinvokable]
        fn supportsFiltering(&self) -> bool;

        #[qinvokable]
        fn addResourceToPage(self: Pin<&mut Self>, pack: &IndexedPack, version: &IndexedVersion, folder_model: &ResourceFolderModel, download_reason: &QString);

        #[qinvokable]
        fn createFilterWidget(&self) -> Box<ModFilterWidget>;

        #[qinvokable]
        fn getFilter(&self) -> Box<ModFilterWidget::Filter>;

        #[qinvokable]
        fn setFilterWidget(self: Pin<&mut Self>, filter_widget: &ModFilterWidget);

        #[qinvokable]
        fn filterMods(self: Pin<&mut Self>);

        #[qinvokable]
        fn triggerSearch(self: Pin<&mut Self>);

        #[qinvokable]
        fn prepareProviderCategories(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ModPageRust {
    instance_id: String,
}

impl ffi::ModPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn resourcesString(&self) -> QString {
        "mods".into()
    }

    pub fn resourceString(&self) -> QString {
        "mod".into()
    }

    pub fn urlHandlers(&self) -> QMap<QString, QString> {
        QMap::default()
    }

    pub fn supportsFiltering(&self) -> bool {
        true
    }

    pub fn addResourceToPage(self: Pin<&mut Self>, _pack: &ffi::IndexedPack, _version: &ffi::IndexedVersion, _folder_model: &ffi::ResourceFolderModel, _download_reason: &QString) {
    }

    pub fn createFilterWidget(&self) -> Box<ffi::ModFilterWidget> {
        Box::new(ffi::ModFilterWidget::default())
    }

    pub fn getFilter(&self) -> Box<ffi::ModFilterWidget::Filter> {
        Box::new(ffi::ModFilterWidget::Filter::default())
    }

    pub fn setFilterWidget(self: Pin<&mut Self>, _filter_widget: &ffi::ModFilterWidget) {
    }

    pub fn filterMods(self: Pin<&mut Self>) {
    }

    pub fn triggerSearch(self: Pin<&mut Self>) {
    }

    pub fn prepareProviderCategories(self: Pin<&mut Self>) {
    }
}
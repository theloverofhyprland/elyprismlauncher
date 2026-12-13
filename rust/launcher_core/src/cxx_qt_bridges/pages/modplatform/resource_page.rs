// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ResourcePage` — mirrors `launcher/ui/pages/modplatform/ResourcePage.h`.
//! Base resource browsing page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex, QVariant, QUrl, QMap};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(<QVariant>);
        type QVariant = cxx_qt_lib::QVariant;

        include!(<QUrl>);
        type QUrl = cxx_qt_lib::QUrl;

        include!(<QMap>);
        type QMap = cxx_qt_lib::QMap;

        include!("launcher/ui/pages/modplatform/ResourcePage.h");
        type ResourcePage;

        include!("launcher/ui/pages/modplatform/ResourceModel.h");
        type ResourceModel;

        include!("modplatform/ModIndex.h");
        type IndexedPack;
        type IndexedVersion;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;

        include!("ui/dialogs/ResourceDownloadDialog.h");
        type ResourceDownloadDialog;
        type ResourceDownloadTask;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ResourcePageRust = super::ResourcePageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn metaEntryBase(&self) -> QString;

        #[qinvokable]
        fn debugName(&self) -> QString;

        #[qinvokable]
        fn resourcesString(&self) -> QString;

        #[qinvokable]
        fn resourceString(&self) -> QString;

        #[qinvokable]
        fn supportsFiltering(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn eventFilter(self: Pin<&mut Self>, watched: &QObject, event: &cxx_qt_lib::QEvent) -> bool;

        #[qinvokable]
        fn getSearchTerm(&self) -> QString;

        #[qinvokable]
        fn setSearchTerm(self: Pin<&mut Self>, term: &QString);

        #[qinvokable]
        fn setCurrentPack(self: Pin<&mut Self>, pack: &IndexedPack) -> bool;

        #[qinvokable]
        fn getCurrentPack(&self) -> Box<IndexedPack>;

        #[qinvokable]
        fn getDialog(&self) -> Box<ResourceDownloadDialog>;

        #[qinvokable]
        fn getModel(&self) -> Box<ResourceModel>;

        #[qinvokable]
        fn updateUi(self: Pin<&mut Self>, index: &QModelIndex);

        #[qinvokable]
        fn updateSelectionButton(self: Pin<&mut Self>);

        #[qinvokable]
        fn versionListUpdated(self: Pin<&mut Self>, index: &QModelIndex);

        #[qinvokable]
        fn modelReset(self: Pin<&mut Self>);

        #[qinvokable]
        fn addResourceToDialog(self: Pin<&mut Self>, pack: &IndexedPack, version: &IndexedVersion);

        #[qinvokable]
        fn removeResourceFromDialog(self: Pin<&mut Self>, pack_name: &QString);

        #[qinvokable]
        fn removeResourceFromPage(self: Pin<&mut Self>, name: &QString);

        #[qinvokable]
        fn addResourceToPage(self: Pin<&mut Self>, pack: &IndexedPack, version: &IndexedVersion, folder_model: &ResourceFolderModel, download_reason: &QString);

        #[qinvokable]
        fn openProject(self: Pin<&mut Self>, project_id: &QVariant);

        #[qinvokable]
        fn setSuppressInitialSearch(self: Pin<&mut Self>, suppress: bool);

        #[qinvokable]
        fn triggerSearch(self: Pin<&mut Self>);

        #[qinvokable]
        fn onSelectionChanged(self: Pin<&mut Self>, curr: &QModelIndex, prev: &QModelIndex);

        #[qinvokable]
        fn onVersionSelectionChanged(self: Pin<&mut Self>, index: i32);

        #[qinvokable]
        fn onResourceSelected(self: Pin<&mut Self>);

        #[qinvokable]
        fn onResourceToggle(self: Pin<&mut Self>, index: &QModelIndex);

        #[qinvokable]
        fn urlHandlers(&self) -> QMap<QString, QString>;

        #[qinvokable]
        fn openUrl(self: Pin<&mut Self>, url: &QUrl);
    }
}

#[derive(Default)]
pub struct ResourcePageRust {
    instance_id: String,
    search_term: String,
}

impl ffi::ResourcePageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
            search_term: String::new(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Resources".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("folder")
    }

    pub fn id(&self) -> QString {
        "resources".into()
    }

    pub fn helpPage(&self) -> QString {
        "resources".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn metaEntryBase(&self) -> QString {
        "resources".into()
    }

    pub fn debugName(&self) -> QString {
        "ResourcePage".into()
    }

    pub fn resourcesString(&self) -> QString {
        "resources".into()
    }

    pub fn resourceString(&self) -> QString {
        "resource".into()
    }

    pub fn supportsFiltering(&self) -> bool {
        false
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn eventFilter(self: Pin<&mut Self>, _watched: &QObject, _event: &cxx_qt_lib::QEvent) -> bool {
        false
    }

    pub fn getSearchTerm(&self) -> QString {
        self.search_term.clone().into()
    }

    pub fn setSearchTerm(mut self: Pin<&mut Self>, term: &QString) {
        self.as_mut().search_term = term.to_string();
    }

    pub fn setCurrentPack(self: Pin<&mut Self>, _pack: &ffi::IndexedPack) -> bool {
        true
    }

    pub fn getCurrentPack(&self) -> Box<ffi::IndexedPack> {
        Box::new(ffi::IndexedPack::default())
    }

    pub fn getDialog(&self) -> Box<ffi::ResourceDownloadDialog> {
        Box::new(ffi::ResourceDownloadDialog::default())
    }

    pub fn getModel(&self) -> Box<ffi::ResourceModel> {
        Box::new(ffi::ResourceModel::default())
    }

    pub fn updateUi(self: Pin<&mut Self>, _index: &QModelIndex) {
    }

    pub fn updateSelectionButton(self: Pin<&mut Self>) {
    }

    pub fn versionListUpdated(self: Pin<&mut Self>, _index: &QModelIndex) {
    }

    pub fn modelReset(self: Pin<&mut Self>) {
    }

    pub fn addResourceToDialog(self: Pin<&mut Self>, _pack: &ffi::IndexedPack, _version: &ffi::IndexedVersion) {
    }

    pub fn removeResourceFromDialog(self: Pin<&mut Self>, _pack_name: &QString) {
    }

    pub fn removeResourceFromPage(self: Pin<&mut Self>, _name: &QString) {
    }

    pub fn addResourceToPage(self: Pin<&mut Self>, _pack: &ffi::IndexedPack, _version: &ffi::IndexedVersion, _folder_model: &ffi::ResourceFolderModel, _download_reason: &QString) {
    }

    pub fn openProject(self: Pin<&mut Self>, _project_id: &QVariant) {
    }

    pub fn setSuppressInitialSearch(self: Pin<&mut Self>, _suppress: bool) {
    }

    pub fn triggerSearch(self: Pin<&mut Self>) {
    }

    pub fn onSelectionChanged(self: Pin<&mut Self>, _curr: &QModelIndex, _prev: &QModelIndex) {
    }

    pub fn onVersionSelectionChanged(self: Pin<&mut Self>, _index: i32) {
    }

    pub fn onResourceSelected(self: Pin<&mut Self>) {
    }

    pub fn onResourceToggle(self: Pin<&mut Self>, _index: &QModelIndex) {
    }

    pub fn urlHandlers(&self) -> QMap<QString, QString> {
        QMap::default()
    }

    pub fn openUrl(self: Pin<&mut Self>, _url: &QUrl) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ModFolderPage`, `CoreModFolderPage`, `NilModFolderPage` — mirrors `launcher/ui/pages/instance/ModFolderPage.h`.
//! Instance mods folder management pages.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex, QItemSelection};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QMainWindow>);
        type QMainWindow;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(<QItemSelection>);
        type QItemSelection = cxx_qt_lib::QItemSelection;

        include!("launcher/ui/pages/instance/ModFolderPage.h");
        type ModFolderPage;
        type CoreModFolderPage;
        type NilModFolderPage;

        include!("minecraft/mod/ModFolderModel.h");
        type ModFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type ModFolderPageRust = super::ModFolderPageRust;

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
        fn setFilter(self: Pin<&mut Self>, filter: &QString);

        #[qinvokable]
        fn updateFrame(self: Pin<&mut Self>, current: &QModelIndex, previous: &QModelIndex);

        #[qinvokable]
        fn removeItems(self: Pin<&mut Self>, selection: &QItemSelection);

        #[qinvokable]
        fn downloadMods(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadDialogFinished(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        fn updateMods(self: Pin<&mut Self>, include_deps: bool);

        #[qinvokable]
        fn deleteModMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn exportModMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeModVersion(self: Pin<&mut Self>);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type CoreModFolderPageRust = super::CoreModFolderPageRust;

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
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type NilModFolderPageRust = super::NilModFolderPageRust;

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
    }
}

#[derive(Default)]
pub struct ModFolderPageRust {
    instance_id: String,
    filter: String,
}

impl ffi::ModFolderPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
            filter: String::new(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Mods".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("loadermods")
    }

    pub fn id(&self) -> QString {
        "mods".into()
    }

    pub fn helpPage(&self) -> QString {
        "Loader-mods".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn setFilter(mut self: Pin<&mut Self>, filter: &QString) {
        self.as_mut().filter = filter.to_string();
    }

    pub fn updateFrame(self: Pin<&mut Self>, _current: &QModelIndex, _previous: &QModelIndex) {
    }

    pub fn removeItems(self: Pin<&mut Self>, _selection: &QItemSelection) {
    }

    pub fn downloadMods(self: Pin<&mut Self>) {
    }

    pub fn downloadDialogFinished(self: Pin<&mut Self>, _result: i32) {
    }

    pub fn updateMods(self: Pin<&mut Self>, _include_deps: bool) {
    }

    pub fn deleteModMetadata(self: Pin<&mut Self>) {
    }

    pub fn exportModMetadata(self: Pin<&mut Self>) {
    }

    pub fn changeModVersion(self: Pin<&mut Self>) {
    }
}

#[derive(Default)]
pub struct CoreModFolderPageRust {
    instance_id: String,
}

impl ffi::CoreModFolderPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Core Mods".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("coremods")
    }

    pub fn id(&self) -> QString {
        "coremods".into()
    }

    pub fn helpPage(&self) -> QString {
        "Core-mods".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }
}

#[derive(Default)]
pub struct NilModFolderPageRust {
    instance_id: String,
}

impl ffi::NilModFolderPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Nilmods".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("coremods")
    }

    pub fn id(&self) -> QString {
        "nilmods".into()
    }

    pub fn helpPage(&self) -> QString {
        "Nilmods".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }
}
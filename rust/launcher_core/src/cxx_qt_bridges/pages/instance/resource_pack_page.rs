// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ResourcePackPage` — mirrors `launcher/ui/pages/instance/ResourcePackPage.h`.
//! Instance resource packs management page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex};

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

        include!("launcher/ui/pages/instance/ResourcePackPage.h");
        type ResourcePackPage;

        include!("minecraft/mod/ResourcePackFolderModel.h");
        type ResourcePackFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type ResourcePackPageRust = super::ResourcePackPageRust;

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
        fn updateFrame(self: Pin<&mut Self>, current: &QModelIndex, previous: &QModelIndex);

        #[qinvokable]
        fn downloadResourcePacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadDialogFinished(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        fn updateResourcePacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn deleteResourcePackMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeResourcePackVersion(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ResourcePackPageRust {
    instance_id: String,
}

impl ffi::ResourcePackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Resource Packs".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("resourcepacks")
    }

    pub fn id(&self) -> QString {
        "resourcepacks".into()
    }

    pub fn helpPage(&self) -> QString {
        "Resource-packs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn updateFrame(self: Pin<&mut Self>, _current: &QModelIndex, _previous: &QModelIndex) {
    }

    pub fn downloadResourcePacks(self: Pin<&mut Self>) {
    }

    pub fn downloadDialogFinished(self: Pin<&mut Self>, _result: i32) {
    }

    pub fn updateResourcePacks(self: Pin<&mut Self>) {
    }

    pub fn deleteResourcePackMetadata(self: Pin<&mut Self>) {
    }

    pub fn changeResourcePackVersion(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `DataPackPage` and `GlobalDataPackPage` — mirrors `launcher/ui/pages/instance/DataPackPage.h`.
//! Instance data packs management page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QMainWindow>);
        type QMainWindow;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("launcher/ui/pages/instance/DataPackPage.h");
        type DataPackPage;
        type GlobalDataPackPage;

        include!("minecraft/mod/DataPackFolderModel.h");
        type DataPackFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type DataPackPageRust = super::DataPackPageRust;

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
        fn downloadDataPacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadDialogFinished(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        fn updateDataPacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn deleteDataPackMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeDataPackVersion(self: Pin<&mut Self>);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type GlobalDataPackPageRust = super::GlobalDataPackPageRust;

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
        fn apply(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn closedImpl(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct DataPackPageRust {
    instance_id: String,
}

impl ffi::DataPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Data Packs".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("datapacks")
    }

    pub fn id(&self) -> QString {
        "datapacks".into()
    }

    pub fn helpPage(&self) -> QString {
        "Data-packs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn updateFrame(self: Pin<&mut Self>, _current: &QModelIndex, _previous: &QModelIndex) {
    }

    pub fn downloadDataPacks(self: Pin<&mut Self>) {
    }

    pub fn downloadDialogFinished(self: Pin<&mut Self>, _result: i32) {
    }

    pub fn updateDataPacks(self: Pin<&mut Self>) {
    }

    pub fn deleteDataPackMetadata(self: Pin<&mut Self>) {
    }

    pub fn changeDataPackVersion(self: Pin<&mut Self>) {
    }
}

#[derive(Default)]
pub struct GlobalDataPackPageRust {
    instance_id: String,
}

impl ffi::GlobalDataPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Data Packs".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("datapacks")
    }

    pub fn id(&self) -> QString {
        "datapacks".into()
    }

    pub fn helpPage(&self) -> QString {
        "Data-packs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn closedImpl(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `WorldListPage` — mirrors `launcher/ui/pages/instance/WorldListPage.h`.
//! Instance world list management page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex, QPoint, QKeyEvent, QEvent, QObject, QMenu};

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

        include!(<QPoint>);
        type QPoint = cxx_qt_lib::QPoint;

        include!(<QKeyEvent>);
        type QKeyEvent = cxx_qt_lib::QKeyEvent;

        include!(<QEvent>);
        type QEvent = cxx_qt_lib::QEvent;

        include!(<QMenu>);
        type QMenu = cxx_qt_lib::QMenu;

        include!("launcher/ui/pages/instance/WorldListPage.h");
        type WorldListPage;

        type MinecraftInstance;
        type WorldList;
        type LoggedProcess;
        type DataPackFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type WorldListPageRust = super::WorldListPageRust;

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
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn closedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn eventFilter(self: Pin<&mut Self>, obj: &QObject, ev: &QEvent) -> bool;

        #[qinvokable]
        fn worldListFilter(self: Pin<&mut Self>, ev: &QKeyEvent) -> bool;

        #[qinvokable]
        fn createPopupMenu(&self, pos: &QPoint) -> Box<QMenu>;
    }
}

#[derive(Default)]
pub struct WorldListPageRust {
    instance_id: String,
}

impl ffi::WorldListPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Worlds".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("worlds")
    }

    pub fn id(&self) -> QString {
        "worlds".into()
    }

    pub fn helpPage(&self) -> QString {
        "Worlds".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn closedImpl(self: Pin<&mut Self>) {
    }

    pub fn eventFilter(self: Pin<&mut Self>, _obj: &QObject, _ev: &QEvent) -> bool {
        false
    }

    pub fn worldListFilter(self: Pin<&mut Self>, _ev: &QKeyEvent) -> bool {
        false
    }

    pub fn createPopupMenu(&self, _pos: &QPoint) -> Box<QMenu> {
        Box::new(QMenu::default())
    }
}
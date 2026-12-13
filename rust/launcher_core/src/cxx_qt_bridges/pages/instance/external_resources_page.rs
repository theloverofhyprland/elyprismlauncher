// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ExternalResourcesPage` — mirrors `launcher/ui/pages/instance/ExternalResourcesPage.h`.
//! Base page for managing external resources (mods, shaders, resource packs).

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex, QItemSelection, QPoint, QKeyEvent, QEvent, QObject, QMenu};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QMainWindow>);
        type QMainWindow;

        include!(<QSortFilterProxyModel>);
        type QSortFilterProxyModel;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(<QItemSelection>);
        type QItemSelection = cxx_qt_lib::QItemSelection;

        include!(<QPoint>);
        type QPoint = cxx_qt_lib::QPoint;

        include!(<QKeyEvent>);
        type QKeyEvent = cxx_qt_lib::QKeyEvent;

        include!(<QEvent>);
        type QEvent = cxx_qt_lib::QEvent;

        include!(<QMenu>);
        type QMenu = cxx_qt_lib::QMenu;

        include!("launcher/ui/pages/instance/ExternalResourcesPage.h");
        type ExternalResourcesPage;

        include!("minecraft/MinecraftInstance.h");
        type BaseInstance;
        type MinecraftInstance;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type ExternalResourcesPageRust = super::ExternalResourcesPageRust;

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
        fn extraHeaderInfoString(&self) -> QString;

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn closedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn eventFilter(self: Pin<&mut Self>, obj: &QObject, ev: &QEvent) -> bool;

        #[qinvokable]
        fn listFilter(self: Pin<&mut Self>, ev: &QKeyEvent) -> bool;

        #[qinvokable]
        fn createPopupMenu(&self, pos: &QPoint) -> Box<QMenu>;

        #[qinvokable]
        fn updateActions(self: Pin<&mut Self>);

        #[qinvokable]
        fn updateFrame(self: Pin<&mut Self>, current: &QModelIndex, previous: &QModelIndex);

        #[qinvokable]
        fn itemActivated(self: Pin<&mut Self>, index: &QModelIndex);

        #[qinvokable]
        fn filterTextChanged(self: Pin<&mut Self>, new_contents: &QString);

        #[qinvokable]
        fn addItem(self: Pin<&mut Self>);

        #[qinvokable]
        fn removeItem(self: Pin<&mut Self>);

        #[qinvokable]
        fn removeItems(self: Pin<&mut Self>, selection: &QItemSelection);

        #[qinvokable]
        fn enableItem(self: Pin<&mut Self>);

        #[qinvokable]
        fn disableItem(self: Pin<&mut Self>);

        #[qinvokable]
        fn viewHomepage(self: Pin<&mut Self>);

        #[qinvokable]
        fn viewFolder(self: Pin<&mut Self>);

        #[qinvokable]
        fn viewConfigs(self: Pin<&mut Self>);

        #[qinvokable]
        fn ShowContextMenu(self: Pin<&mut Self>, pos: &QPoint);

        #[qinvokable]
        fn ShowHeaderContextMenu(self: Pin<&mut Self>, pos: &QPoint);
    }
}

#[derive(Default)]
pub struct ExternalResourcesPageRust {
    instance_id: String,
    file_selection_filter: String,
    view_filter: String,
}

impl ffi::ExternalResourcesPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
            file_selection_filter: String::new(),
            view_filter: String::new(),
        }
    }

    pub fn displayName(&self) -> QString {
        "External Resources".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("folder")
    }

    pub fn id(&self) -> QString {
        "external_resources".into()
    }

    pub fn helpPage(&self) -> QString {
        "external-resources".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn extraHeaderInfoString(&self) -> QString {
        QString::default()
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn closedImpl(self: Pin<&mut Self>) {
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn eventFilter(self: Pin<&mut Self>, _obj: &QObject, _ev: &QEvent) -> bool {
        false
    }

    pub fn listFilter(self: Pin<&mut Self>, _ev: &QKeyEvent) -> bool {
        false
    }

    pub fn createPopupMenu(&self, _pos: &QPoint) -> Box<QMenu> {
        Box::new(QMenu::default())
    }

    pub fn updateActions(self: Pin<&mut Self>) {
    }

    pub fn updateFrame(self: Pin<&mut Self>, _current: &QModelIndex, _previous: &QModelIndex) {
    }

    pub fn itemActivated(self: Pin<&mut Self>, _index: &QModelIndex) {
    }

    pub fn filterTextChanged(self: Pin<&mut Self>, _new_contents: &QString) {
    }

    pub fn addItem(self: Pin<&mut Self>) {
    }

    pub fn removeItem(self: Pin<&mut Self>) {
    }

    pub fn removeItems(self: Pin<&mut Self>, _selection: &QItemSelection) {
    }

    pub fn enableItem(self: Pin<&mut Self>) {
    }

    pub fn disableItem(self: Pin<&mut Self>) {
    }

    pub fn viewHomepage(self: Pin<&mut Self>) {
    }

    pub fn viewFolder(self: Pin<&mut Self>) {
    }

    pub fn viewConfigs(self: Pin<&mut Self>) {
    }

    pub fn ShowContextMenu(self: Pin<&mut Self>, _pos: &QPoint) {
    }

    pub fn ShowHeaderContextMenu(self: Pin<&mut Self>, _pos: &QPoint) {
    }
}
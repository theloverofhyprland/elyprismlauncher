// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `AccountListPage` — mirrors `launcher/ui/pages/global/AccountListPage.h`.
//! Global accounts management page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QPoint, QMenu};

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

        include!(<QPoint>);
        type QPoint = cxx_qt_lib::QPoint;

        include!(<QMenu>);
        type QMenu = cxx_qt_lib::QMenu;

        include!("launcher/ui/pages/global/AccountListPage.h");
        type AccountListPage;

        include!("minecraft/auth/AccountList.h");
        type AccountList;

        type AuthenticateTask;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type AccountListPageRust = super::AccountListPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionAddMicrosoft_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionAddEly_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionAddOffline_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionRemove_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionRefresh_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionSetDefault_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionNoDefault_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionManageSkins_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionMoveUp_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_actionMoveDown_triggered(self: Pin<&mut Self>);

        #[qinvokable]
        fn listChanged(self: Pin<&mut Self>);

        #[qinvokable]
        fn updateButtonStates(self: Pin<&mut Self>);

        #[qinvokable]
        fn ShowContextMenu(self: Pin<&mut Self>, pos: &QPoint);

        #[qinvokable]
        fn changeEvent(self: Pin<&mut Self>, event: &cxx_qt_lib::QEvent);

        #[qinvokable]
        fn createPopupMenu(&self) -> Box<QMenu>;
    }
}

#[derive(Default)]
pub struct AccountListPageRust {}

impl ffi::AccountListPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Accounts".into()
    }

    pub fn icon(&self) -> QIcon {
        let icon = QIcon::from_theme("accounts");
        if icon.is_null() {
            QIcon::from_theme("noaccount")
        } else {
            icon
        }
    }

    pub fn id(&self) -> QString {
        "accounts".into()
    }

    pub fn helpPage(&self) -> QString {
        "getting-started/adding-an-account".into()
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn on_actionAddMicrosoft_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionAddEly_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionAddOffline_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionRemove_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionRefresh_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionSetDefault_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionNoDefault_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionManageSkins_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionMoveUp_triggered(self: Pin<&mut Self>) {
    }

    pub fn on_actionMoveDown_triggered(self: Pin<&mut Self>) {
    }

    pub fn listChanged(self: Pin<&mut Self>) {
    }

    pub fn updateButtonStates(self: Pin<&mut Self>) {
    }

    pub fn ShowContextMenu(self: Pin<&mut Self>, _pos: &QPoint) {
    }

    pub fn changeEvent(self: Pin<&mut Self>, _event: &cxx_qt_lib::QEvent) {
    }

    pub fn createPopupMenu(&self) -> Box<QMenu> {
        Box::new(QMenu::default())
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LauncherPage` — mirrors `launcher/ui/pages/global/LauncherPage.h`.
//! Global launcher settings page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon};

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

        include!("launcher/ui/pages/global/LauncherPage.h");
        type LauncherPage;

        type SettingsObject;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type LauncherPageRust = super::LauncherPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn apply(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct LauncherPageRust {}

impl ffi::LauncherPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "General".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("settings")
    }

    pub fn id(&self) -> QString {
        "launcher-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Launcher-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
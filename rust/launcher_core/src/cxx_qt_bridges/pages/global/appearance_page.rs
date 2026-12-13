// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `AppearancePage` — mirrors `launcher/ui/pages/global/AppearancePage.h`.
//! Global appearance settings page.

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

        include!("launcher/ui/pages/global/AppearancePage.h");
        type AppearancePage;

        type SettingsObject;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type AppearancePageRust = super::AppearancePageRust;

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
pub struct AppearancePageRust {}

impl ffi::AppearancePageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Appearance".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("appearance")
    }

    pub fn id(&self) -> QString {
        "appearance-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Launcher-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().applySettings();
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
        self.as_mut().retranslateUi();
    }
}

impl ffi::AppearancePage {
    pub fn applySettings(self: Pin<&mut Self>) {
    }

    pub fn retranslateUi(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ExternalToolsPage` — mirrors `launcher/ui/pages/global/ExternalToolsPage.h`.
//! Global external tools settings page.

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

        include!("launcher/ui/pages/global/ExternalToolsPage.h");
        type ExternalToolsPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ExternalToolsPageRust = super::ExternalToolsPageRust;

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
pub struct ExternalToolsPageRust {}

impl ffi::ExternalToolsPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Tools".into()
    }

    pub fn icon(&self) -> QIcon {
        let icon = QIcon::from_theme("externaltools");
        if icon.is_null() {
            QIcon::from_theme("loadermods")
        } else {
            icon
        }
    }

    pub fn id(&self) -> QString {
        "external-tools".into()
    }

    pub fn helpPage(&self) -> QString {
        "Tools".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().applySettings();
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}

impl ffi::ExternalToolsPage {
    pub fn loadSettings(self: Pin<&mut Self>) {
    }

    pub fn applySettings(self: Pin<&mut Self>) {
    }
}
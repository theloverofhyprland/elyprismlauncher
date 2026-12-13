// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LanguagePage` — mirrors `launcher/ui/pages/global/LanguagePage.h`.
//! Global language settings page.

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

        include!("launcher/ui/pages/global/LanguagePage.h");
        type LanguagePage;

        type LanguageSelectionWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type LanguagePageRust = super::LanguagePageRust;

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
pub struct LanguagePageRust {}

impl ffi::LanguagePageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Language".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("language")
    }

    pub fn id(&self) -> QString {
        "language-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Language-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().applySettings();
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}

impl ffi::LanguagePage {
    pub fn applySettings(self: Pin<&mut Self>) {
    }

    pub fn loadSettings(self: Pin<&mut Self>) {
    }
}
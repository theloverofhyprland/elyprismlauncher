// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `APIPage` — mirrors `launcher/ui/pages/global/APIPage.h`.
//! Global API/services settings page.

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

        include!("launcher/ui/pages/global/APIPage.h");
        type APIPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type APIPageRust = super::APIPageRust;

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
pub struct APIPageRust {}

impl ffi::APIPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Services".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("worlds")
    }

    pub fn id(&self) -> QString {
        "apis".into()
    }

    pub fn helpPage(&self) -> QString {
        "APIs".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().applySettings();
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}

impl ffi::APIPage {
    pub fn loadSettings(self: Pin<&mut Self>) {
    }

    pub fn applySettings(self: Pin<&mut Self>) {
    }

    pub fn resetBaseURLNote(self: Pin<&mut Self>) {
    }

    pub fn updateBaseURLNote(self: Pin<&mut Self>, _index: i32) {
    }

    pub fn updateBaseURLPlaceholder(self: Pin<&mut Self>, _index: i32) {
    }

    pub fn onAutoServersChanged(self: Pin<&mut Self>) {
    }
}
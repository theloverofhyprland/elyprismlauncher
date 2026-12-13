// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `JavaPage` — mirrors `launcher/ui/pages/global/JavaPage.h`.
//! Global Java settings page.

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

        include!("launcher/ui/pages/global/JavaPage.h");
        type JavaPage;

        type SettingsObject;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type JavaPageRust = super::JavaPageRust;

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

        #[qinvokable]
        fn on_downloadJavaButton_clicked(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_removeJavaButton_clicked(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_refreshJavaButton_clicked(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct JavaPageRust {}

impl ffi::JavaPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Java".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("java")
    }

    pub fn id(&self) -> QString {
        "java-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Java-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn on_downloadJavaButton_clicked(self: Pin<&mut Self>) {
    }

    pub fn on_removeJavaButton_clicked(self: Pin<&mut Self>) {
    }

    pub fn on_refreshJavaButton_clicked(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProxyPage` — mirrors `launcher/ui/pages/global/ProxyPage.h`.
//! Global proxy settings page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QAbstractButton};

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

        include!(<QAbstractButton>);
        type QAbstractButton = cxx_qt_lib::QAbstractButton;

        include!("launcher/ui/pages/global/ProxyPage.h");
        type ProxyPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type ProxyPageRust = super::ProxyPageRust;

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
        fn proxyGroupChanged(self: Pin<&mut Self>, button: &QAbstractButton);
    }
}

#[derive(Default)]
pub struct ProxyPageRust {}

impl ffi::ProxyPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Proxy".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("proxy")
    }

    pub fn id(&self) -> QString {
        "proxy-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Proxy-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().applySettings();
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn proxyGroupChanged(self: Pin<&mut Self>, _button: &QAbstractButton) {
    }
}

impl ffi::ProxyPage {
    pub fn applySettings(self: Pin<&mut Self>) {
    }

    pub fn loadSettings(self: Pin<&mut Self>) {
    }

    pub fn updateCheckboxStuff(self: Pin<&mut Self>) {
    }
}
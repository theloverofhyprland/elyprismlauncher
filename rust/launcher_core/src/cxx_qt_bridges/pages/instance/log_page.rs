// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LogPage` and `LogFormatProxyModel` — mirrors `launcher/ui/pages/instance/LogPage.h`.
//! Instance log page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex, QVariant, QFont};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QIdentityProxyModel>);
        type QIdentityProxyModel;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(<QVariant>);
        type QVariant = cxx_qt_lib::QVariant;

        include!(<QFont>);
        type QFont = cxx_qt_lib::QFont;

        include!("launcher/ui/pages/instance/LogPage.h");
        type LogPage;
        type LogFormatProxyModel;
        type LogModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QIdentityProxyModel]
        type LogFormatProxyModelRust = super::LogFormatProxyModelRust;

        #[qinvokable]
        fn data(&self, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        fn getFont(&self) -> QFont;

        #[qinvokable]
        fn setFont(self: Pin<&mut Self>, font: &QFont);

        #[qinvokable]
        fn find(&self, start: &QModelIndex, value: &QString, reverse: bool) -> QModelIndex;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type LogPageRust = super::LogPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn apply(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct LogFormatProxyModelRust {
    font: QFont,
}

impl ffi::LogFormatProxyModelRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn data(&self, _index: &QModelIndex, _role: i32) -> QVariant {
        QVariant::default()
    }

    pub fn getFont(&self) -> QFont {
        self.font.clone()
    }

    pub fn setFont(mut self: Pin<&mut Self>, font: &QFont) {
        self.as_mut().font = font.clone();
    }

    pub fn find(&self, _start: &QModelIndex, _value: &QString, _reverse: bool) -> QModelIndex {
        QModelIndex::invalid()
    }
}

#[derive(Default)]
pub struct LogPageRust {
    instance_id: String,
}

impl ffi::LogPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Minecraft Log".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("log")
    }

    pub fn id(&self) -> QString {
        "console".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn helpPage(&self) -> QString {
        "Minecraft-Logs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
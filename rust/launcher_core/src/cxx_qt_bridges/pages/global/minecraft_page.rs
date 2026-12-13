// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `MinecraftPage` — mirrors `launcher/ui/pages/global/MinecraftPage.h`.
//! Global Minecraft settings page.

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

        include!("launcher/ui/pages/global/MinecraftPage.h");
        type MinecraftPage;

        type SettingsObject;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type MinecraftPageRust = super::MinecraftPageRust;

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
    }
}

#[derive(Default)]
pub struct MinecraftPageRust {}

impl ffi::MinecraftPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn displayName(&self) -> QString {
        "Minecraft".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("minecraft")
    }

    pub fn id(&self) -> QString {
        "minecraft-settings".into()
    }

    pub fn helpPage(&self) -> QString {
        "Minecraft-settings".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        self.as_mut().saveSettings();
        true
    }
}

impl ffi::MinecraftPage {
    pub fn saveSettings(self: Pin<&mut Self>) {
    }
}
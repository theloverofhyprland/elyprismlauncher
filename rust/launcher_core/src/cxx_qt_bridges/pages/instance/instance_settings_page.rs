// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `InstanceSettingsPage` — mirrors `launcher/ui/pages/instance/InstanceSettingsPage.h`.
//! Instance settings page widget combining MinecraftSettingsWidget and BasePage.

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

        // Forward declarations
        type MinecraftInstance;
        type Application;

        include!("launcher/ui/pages/instance/InstanceSettingsPage.h");
        type InstanceSettingsPage;

        // MinecraftSettingsWidget base class methods
        fn saveSettings(self: Pin<&mut InstanceSettingsPage>);
        fn loadSettings(self: Pin<&mut InstanceSettingsPage>);
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type InstanceSettingsPageRust = super::InstanceSettingsPageRust;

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
    }
}

#[derive(Default)]
pub struct InstanceSettingsPageRust {
    instance_id: String,
}

impl ffi::InstanceSettingsPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Settings".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("instance-settings")
    }

    pub fn id(&self) -> QString {
        "settings".into()
    }

    pub fn apply(mut self: Pin<&mut Self>) -> bool {
        self.as_mut().saveSettings();
        true
    }

    pub fn helpPage(&self) -> QString {
        "Instance-settings".into()
    }
}

impl ffi::InstanceSettingsPage {
    pub fn saveSettings(self: Pin<&mut Self>) {
        // Save instance settings
    }

    pub fn loadSettings(self: Pin<&mut Self>) {
        // Load instance settings
    }
}
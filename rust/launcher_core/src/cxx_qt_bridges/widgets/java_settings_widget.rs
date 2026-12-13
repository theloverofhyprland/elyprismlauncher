// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `JavaSettingsWidget` — mirrors `launcher/ui/widgets/JavaSettingsWidget.h`.
//! Widget for Java settings.

use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("launcher/ui/widgets/JavaSettingsWidget.h");
        type JavaSettingsWidget;
        type BaseInstance;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type JavaSettingsWidgetRust = super::JavaSettingsWidgetRust;

        #[qinvokable]
        #[cxx_name = "loadSettings"]
        fn load_settings(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct JavaSettingsWidgetRust {}

impl ffi::JavaSettingsWidgetRust {
    pub fn new(_instance: *mut ffi::BaseInstance) -> Self {
        Self {}
    }

    pub fn load_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn save_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
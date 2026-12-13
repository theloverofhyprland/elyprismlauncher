// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `MinecraftSettingsWidget` — mirrors `launcher/ui/widgets/MinecraftSettingsWidget.h`.
//! Widget for Minecraft instance settings.

use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("launcher/ui/widgets/MinecraftSettingsWidget.h");
        type MinecraftSettingsWidget;
        type MinecraftInstance;
        type JavaSettingsWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type MinecraftSettingsWidgetRust = super::MinecraftSettingsWidgetRust;

        #[qinvokable]
        #[cxx_name = "loadSettings"]
        fn load_settings(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct MinecraftSettingsWidgetRust {}

impl ffi::MinecraftSettingsWidgetRust {
    pub fn new(_instance: *mut ffi::MinecraftInstance) -> Self {
        Self {}
    }

    pub fn load_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn save_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
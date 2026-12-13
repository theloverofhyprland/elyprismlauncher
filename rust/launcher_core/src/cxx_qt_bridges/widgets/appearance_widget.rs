// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `AppearanceWidget` — mirrors `launcher/ui/widgets/AppearanceWidget.h`.
//! Widget for appearance settings.

use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/AppearanceWidget.h");
        type AppearanceWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type AppearanceWidgetRust = super::AppearanceWidgetRust;

        #[qinvokable]
        #[cxx_name = "applySettings"]
        fn apply_settings(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "loadSettings"]
        fn load_settings(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "retranslateUi"]
        fn retranslate_ui(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct AppearanceWidgetRust {
    themes_only: bool,
}

impl ffi::AppearanceWidgetRust {
    pub fn new(themes_only: bool) -> Self {
        Self { themes_only }
    }

    pub fn apply_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn load_settings(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn retranslate_ui(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
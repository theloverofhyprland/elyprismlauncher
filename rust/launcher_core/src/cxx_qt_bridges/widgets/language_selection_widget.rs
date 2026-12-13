// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LanguageSelectionWidget` — mirrors `launcher/ui/widgets/LanguageSelectionWidget.h`.
//! Widget for selecting language.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QModelIndex>);
        type QModelIndex;

        include!(<Setting>);
        type Setting;

        include!(<QVariant>);
        type QVariant;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/LanguageSelectionWidget.h");
        type LanguageSelectionWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type LanguageSelectionWidgetRust = super::LanguageSelectionWidgetRust;

        #[qinvokable]
        #[cxx_name = "getSelectedLanguageKey"]
        fn get_selected_language_key(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "retranslate"]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "languageRowChanged"]
        fn language_row_changed(self: Pin<&mut Self>, current: &QModelIndex, previous: &QModelIndex);

        #[qinvokable]
        #[cxx_name = "languageSettingChanged"]
        fn language_setting_changed(self: Pin<&mut Self>, setting: &Setting, value: &QVariant);
    }
}

#[derive(Default)]
pub struct LanguageSelectionWidgetRust {
    selected_language: String,
}

impl ffi::LanguageSelectionWidgetRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_selected_language_key(&self) -> QString {
        self.selected_language.clone().into()
    }

    pub fn retranslate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn language_row_changed(mut self: Pin<&mut Self>, _current: &ffi::QModelIndex, _previous: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn language_setting_changed(mut self: Pin<&mut Self>, _setting: &ffi::Setting, _value: &ffi::QVariant) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
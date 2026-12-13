// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `CheckComboBox` — mirrors `launcher/ui/widgets/CheckComboBox.h`.
//! Combo box with checkable items.

use cxx_qt_lib::{QString, QStringList};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QComboBox>);
        type QComboBox;

        include!(<QAbstractItemModel>);
        type QAbstractItemModel;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;

        include!("launcher/ui/widgets/CheckComboBox.h");
        type CheckComboBox;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type CheckComboBoxRust = super::CheckComboBoxRust;

        #[qinvokable]
        #[cxx_name = "hidePopup"]
        fn hide_popup(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "defaultText"]
        fn default_text(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setDefaultText"]
        fn set_default_text(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "itemCheckState"]
        fn item_check_state(&self, index: i32) -> i32;

        #[qinvokable]
        #[cxx_name = "setItemCheckState"]
        fn set_item_check_state(self: Pin<&mut Self>, index: i32, state: i32);

        #[qinvokable]
        #[cxx_name = "separator"]
        fn separator(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setSeparator"]
        fn set_separator(self: Pin<&mut Self>, separator: &QString);

        #[qinvokable]
        #[cxx_name = "checkedItems"]
        fn checked_items(&self) -> QStringList;

        #[qinvokable]
        #[cxx_name = "setSourceModel"]
        fn set_source_model(self: Pin<&mut Self>, model: &QAbstractItemModel);

        #[qinvokable]
        #[cxx_name = "setCheckedItems"]
        fn set_checked_items(self: Pin<&mut Self>, items: &QStringList);

        #[qsignal]
        fn checkedItemsChanged(self: Pin<&mut Self>, items: &QStringList);
    }
}

#[derive(Default)]
pub struct CheckComboBoxRust {
    default_text: String,
    separator: String,
    checked_items: Vec<String>,
}

impl ffi::CheckComboBoxRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn hide_popup(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn default_text(&self) -> QString {
        self.default_text.clone().into()
    }

    pub fn set_default_text(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().default_text = text.to_string();
    }

    pub fn item_check_state(&self, _index: i32) -> i32 {
        0 // Qt::Unchecked
    }

    pub fn set_item_check_state(mut self: Pin<&mut Self>, _index: i32, _state: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn separator(&self) -> QString {
        self.separator.clone().into()
    }

    pub fn set_separator(mut self: Pin<&mut Self>, separator: &QString) {
        self.as_mut().separator = separator.to_string();
    }

    pub fn checked_items(&self) -> QStringList {
        self.checked_items.iter().cloned().collect()
    }

    pub fn set_source_model(mut self: Pin<&mut Self>, _model: &ffi::QAbstractItemModel) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_checked_items(mut self: Pin<&mut Self>, items: &QStringList) {
        self.as_mut().checked_items = items.iter().map(|s| s.to_string()).collect();
        self.as_mut().emit_checked_items_changed(items);
    }

    pub fn checked_items_changed(mut self: Pin<&mut Self>, items: &QStringList) {
        // Signal emission handled by cxx-qt
    }
}
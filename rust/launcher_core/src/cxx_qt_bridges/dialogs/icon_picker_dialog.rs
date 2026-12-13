// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `IconPickerDialog` — mirrors `launcher/ui/dialogs/IconPickerDialog.h`.
//! Dialog for picking instance icons.

use std::pin::Pin;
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

        include!(<QItemSelection>);
        type QItemSelection;

        include!(<QModelIndex>);
        type QModelIndex;

        include!(<QSortFilterProxyModel>);
        type QSortFilterProxyModel;

        include!(<QPushButton>);
        type QPushButton;

        include!(<QLineEdit>);
        type QLineEdit;

        include!("launcher/ui/dialogs/IconPickerDialog.h");
        type IconPickerDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type IconPickerDialogRust = super::IconPickerDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "execWithSelection"]
        fn exec_with_selection(self: Pin<&mut Self>, selection: &QString) -> i32;

        #[qsignal]
        fn selectionChanged(self: Pin<&mut Self>, selected: &QItemSelection, deselected: &QItemSelection);

        #[qsignal]
        fn activated(self: Pin<&mut Self>, index: &QModelIndex);

        #[qsignal]
        fn delayedScroll(self: Pin<&mut Self>, index: &QModelIndex);

        #[qsignal]
        fn addNewIcon(self: Pin<&mut Self>);

        #[qsignal]
        fn removeSelectedIcon(self: Pin<&mut Self>);

        #[qsignal]
        fn openFolder(self: Pin<&mut Self>);

        #[qsignal]
        fn filterIcons(self: Pin<&mut Self>, text: &QString);

        #[qsignal]
        fn filterIconsByCategory(self: Pin<&mut Self>, category: i32);

        #[qproperty]
        fn selectedIconKey(&self) -> QString;

        #[qproperty]
        fn setSelectedIconKey(self: Pin<&mut Self>, value: &QString);
    }
}

#[derive(Default)]
pub struct IconPickerDialogRust {
    selected_icon_key: String,
    search_text: String,
    filter_category: i32,
}

impl ffi::IconPickerDialogRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn exec_with_selection(mut self: Pin<&mut Self>, selection: &QString) -> i32 {
        self.as_mut().selected_icon_key = selection.to_string();
        self.exec()
    }

    pub fn selectedIconKey(&self) -> QString {
        QString::from(&self.selected_icon_key)
    }

    pub fn setSelectedIconKey(mut self: Pin<&mut Self>, value: &QString) {
        self.as_mut().selected_icon_key = value.to_string();
    }

    pub fn on_selection_changed(mut self: Pin<&mut Self>, _selected: &ffi::QItemSelection, _deselected: &ffi::QItemSelection) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_activated(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_delayed_scroll(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_add_new_icon(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_remove_selected_icon(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_open_folder(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_filter_icons(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().search_text = text.to_string();
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_filter_icons_by_category(mut self: Pin<&mut Self>, category: i32) {
        self.as_mut().filter_category = category;
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn event_filter(&self, _obj: &ffi::QObject, _event: &ffi::QEvent) -> bool {
        false
    }
}

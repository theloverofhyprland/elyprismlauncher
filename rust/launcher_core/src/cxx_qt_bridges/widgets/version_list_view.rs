// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VersionListView` — mirrors `launcher/ui/widgets/VersionListView.h`.
//! Tree view for version selection.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QTreeView>);
        type QTreeView;

        include!(<QAbstractItemModel>);
        type QAbstractItemModel;

        include!(<QPaintEvent>);
        type QPaintEvent;

        include!(<QModelIndex>);
        type QModelIndex;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/VersionListView.h");
        type VersionListView;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type VersionListViewRust = super::VersionListViewRust;

        #[qinvokable]
        #[cxx_name = "paintEvent"]
        fn paint_event(self: Pin<&mut Self>, event: &QPaintEvent);

        #[qinvokable]
        #[cxx_name = "setModel"]
        fn set_model(self: Pin<&mut Self>, model: &QAbstractItemModel);

        #[qinvokable]
        #[cxx_name = "setEmptyString"]
        fn set_empty_string(self: Pin<&mut Self>, empty_string: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyErrorString"]
        fn set_empty_error_string(self: Pin<&mut Self>, empty_error_string: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyMode"]
        fn set_empty_mode(self: Pin<&mut Self>, mode: i32);

        #[qinvokable]
        #[cxx_name = "reset"]
        fn reset(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "rowsAboutToBeRemoved"]
        fn rows_about_to_be_removed(self: Pin<&mut Self>, parent: &QModelIndex, start: i32, end: i32);

        #[qinvokable]
        #[cxx_name = "rowsInserted"]
        fn rows_inserted(self: Pin<&mut Self>, parent: &QModelIndex, start: i32, end: i32);
    }
}

#[derive(Default)]
pub struct VersionListViewRust {
    item_count: i32,
    empty_string: String,
    empty_error_string: String,
    empty_mode: i32,
}

impl ffi::VersionListViewRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn paint_event(mut self: Pin<&mut Self>, _event: &ffi::QPaintEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_model(mut self: Pin<&mut Self>, _model: &ffi::QAbstractItemModel) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_string(mut self: Pin<&mut Self>, empty_string: &QString) {
        self.as_mut().empty_string = empty_string.to_string();
    }

    pub fn set_empty_error_string(mut self: Pin<&mut Self>, empty_error_string: &QString) {
        self.as_mut().empty_error_string = empty_error_string.to_string();
    }

    pub fn set_empty_mode(mut self: Pin<&mut Self>, mode: i32) {
        self.as_mut().empty_mode = mode;
    }

    pub fn reset(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn rows_about_to_be_removed(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _start: i32, _end: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn rows_inserted(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _start: i32, _end: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ModListView` — mirrors `launcher/ui/widgets/ModListView.h`.
//! Tree view for mod list.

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

        include!(<QHeaderView>);
        type QHeaderView;

        include!(<QList<QHeaderView::ResizeMode>>);
        type QListResizeMode;

        include!("launcher/ui/widgets/ModListView.h");
        type ModListView;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ModListViewRust = super::ModListViewRust;

        #[qinvokable]
        #[cxx_name = "setModel"]
        fn set_model(self: Pin<&mut Self>, model: &QAbstractItemModel);

        #[qinvokable]
        #[cxx_name = "setResizeModes"]
        fn set_resize_modes(self: Pin<&mut Self>, modes: &QListResizeMode);
    }
}

#[derive(Default)]
pub struct ModListViewRust {}

impl ffi::ModListViewRust {
    pub fn new() -> Self {
        Self {}
    }

    pub fn set_model(mut self: Pin<&mut Self>, _model: &ffi::QAbstractItemModel) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_resize_modes(mut self: Pin<&mut Self>, _modes: &ffi::QListResizeMode) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VersionProxyModel` — mirrors `launcher/VersionProxyModel.h`.
//! QSortFilterProxyModel for filtering/sorting version lists.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QSortFilterProxyModel >);
        type QSortFilterProxyModel;

        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!(< QModelIndex >);
        type QModelIndex = cxx_qt_lib::QModelIndex;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QSortFilterProxyModel]
        type VersionProxyModel = super::VersionProxyModelRust;

        // Properties
        #[qproperty(QString, filter)]
        #[qproperty(int, sortOrder)]

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "setFilter"]
        fn set_filter(self: Pin<&mut Self>, filter: &QString);

        #[qinvokable]
        #[cxx_name = "setSortOrder"]
        fn set_sort_order(self: Pin<&mut Self>, order: i32);

        #[qinvokable]
        #[cxx_name = "filterAcceptsRow"]
        fn filter_accepts_row(&self, source_row: i32, source_parent: &QModelIndex) -> bool;

        #[qinvokable]
        #[cxx_name = "lessThan"]
        fn less_than(&self, left: &QModelIndex, right: &QModelIndex) -> bool;
    }
}

// Rust implementation
#[derive(Default)]
pub struct VersionProxyModelRust {
    filter: String,
    sort_order: i32,
}

impl ffi::VersionProxyModel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn filter(&self) -> QString {
        self.rust().filter.clone().into()
    }

    pub fn set_filter(mut self: Pin<&mut Self>, filter: &QString) {
        self.as_mut().rust_mut().filter = filter.to_string();
        // invalidateFilter()
    }

    pub fn sort_order(&self) -> i32 {
        self.rust().sort_order
    }

    pub fn set_sort_order(mut self: Pin<&mut Self>, order: i32) {
        self.as_mut().rust_mut().sort_order = order;
        // sort()
    }

    pub fn filter_accepts_row(&self, _source_row: i32, _source_parent: &ffi::QModelIndex) -> bool {
        // Filter logic using self.rust().filter
        true
    }

    pub fn less_than(&self, _left: &ffi::QModelIndex, _right: &ffi::QModelIndex) -> bool {
        // Sort logic using self.rust().sort_order
        false
    }
}
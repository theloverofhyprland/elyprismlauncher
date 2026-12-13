// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `PageModel` and `PageView` — mirrors `launcher/ui/widgets/PageContainer_p.h`.
//! Model and view for page container sidebar.

use cxx_qt_lib::{QString, QSize, QIcon};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QAbstractListModel>);
        type QAbstractListModel;

        include!(<QModelIndex>);
        type QModelIndex;

        include!(<QList<BasePage*>>);
        type QListBasePage;

        include!(<BasePage>);
        type BasePage;

        include!(<QIcon>);
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QSize>);
        type QSize = cxx_qt_lib::QSize;

        include!(<QStyledItemDelegate>);
        type QStyledItemDelegate;

        include!(<QStyleOptionViewItem>);
        type QStyleOptionViewItem;

        include!(<QListView>);
        type QListView;

        include!(<QScrollBar>);
        type QScrollBar;

        include!(<QEvent>);
        type QEvent;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/PageContainer_p.h");
        type PageModel;
        type PageView;
        type PageViewDelegate;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type PageModelRust = super::PageModelRust;

        #[qinvokable]
        #[cxx_name = "rowCount"]
        fn row_count(&self, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_name = "data"]
        fn data(&self, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_name = "setPages"]
        fn set_pages(self: Pin<&mut Self>, pages: &QListBasePage);

        #[qinvokable]
        #[cxx_name = "pages"]
        fn pages(&self) -> QListBasePage;

        #[qinvokable]
        #[cxx_name = "findPageEntryById"]
        fn find_page_entry_by_id(&self, id: &QString) -> Box<BasePage>;
    }
}

#[derive(Default)]
pub struct PageModelRust {
    pages: Vec<String>,
}

impl ffi::PageModelRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn row_count(&self, parent: &ffi::QModelIndex) -> i32 {
        if parent.is_valid() { 0 } else { self.pages.len() as i32 }
    }

    pub fn data(&self, index: &ffi::QModelIndex, role: i32) -> ffi::QVariant {
        let row = index.row() as usize;
        if row >= self.pages.len() {
            return ffi::QVariant::default();
        }

        match role {
            0 => self.pages[row].clone().into(), // DisplayRole
            1 => ffi::QIcon::default().into(), // DecorationRole
            _ => ffi::QVariant::default(),
        }
    }

    pub fn set_pages(mut self: Pin<&mut Self>, _pages: &ffi::QListBasePage) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn pages(&self) -> ffi::QListBasePage {
        ffi::QListBasePage::default()
    }

    pub fn find_page_entry_by_id(&self, _id: &QString) -> Box<ffi::BasePage> {
        Box::new(ffi::BasePage::default())
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `NewsDialog` — mirrors `launcher/ui/dialogs/NewsDialog.h`.
//! Dialog for displaying news entries.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_NewsEntryPtr = cxx_qt_lib::QList<NewsEntryPtr>;

        include!("launcher/ui/dialogs/NewsDialog.h");
        type NewsDialog;
        type NewsEntryPtr;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type NewsDialogRust = super::NewsDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qsignal]
        fn toggleArticleList(self: Pin<&mut Self>);

        #[qsignal]
        fn selectedArticleChanged(self: Pin<&mut Self>, new_title: &QString);
    }
}

#[derive(Default)]
pub struct NewsDialogRust {
    entries: Vec<Box<ffi::NewsEntryPtr>>,
    article_list_hidden: bool,
}

impl ffi::NewsDialogRust {
    pub fn new(entries: &ffi::QList_NewsEntryPtr) -> Self {
        let mut rust_entries = Vec::new();
        for i in 0..entries.size() {
            if let Some(entry) = entries.get(i) {
                rust_entries.push(entry.clone());
            }
        }
        Self {
            entries: rust_entries,
            article_list_hidden: false,
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn on_toggle_article_list(mut self: Pin<&mut Self>) {
        self.as_mut().article_list_hidden = !self.article_list_hidden;
    }

    pub fn on_selected_article_changed(mut self: Pin<&mut Self>, new_title: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

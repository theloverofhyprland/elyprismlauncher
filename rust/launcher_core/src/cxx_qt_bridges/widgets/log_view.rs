// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LogView` — mirrors `launcher/ui/widgets/LogView.h`.
//! Plain text edit with model support for log viewing.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QPlainTextEdit>);
        type QPlainTextEdit;

        include!(<QAbstractItemModel>);
        type QAbstractItemModel;

        include!(<QTextCharFormat>);
        type QTextCharFormat;

        include!(<QModelIndex>);
        type QModelIndex;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/LogView.h");
        type LogView;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type LogViewRust = super::LogViewRust;

        #[qinvokable]
        #[cxx_name = "setModel"]
        fn set_model(self: Pin<&mut Self>, model: &QAbstractItemModel);

        #[qinvokable]
        #[cxx_name = "model"]
        fn model(&self) -> Box<QAbstractItemModel>;

        #[qinvokable]
        #[cxx_name = "setWordWrap"]
        fn set_word_wrap(self: Pin<&mut Self>, wrapping: bool);

        #[qinvokable]
        #[cxx_name = "setColorLines"]
        fn set_color_lines(self: Pin<&mut Self>, color_lines: bool);

        #[qinvokable]
        #[cxx_name = "findNext"]
        fn find_next(self: Pin<&mut Self>, what: &QString, reverse: bool);

        #[qinvokable]
        #[cxx_name = "scrollToBottom"]
        fn scroll_to_bottom(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "repopulate"]
        fn repopulate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "rowsInserted"]
        fn rows_inserted(self: Pin<&mut Self>, parent: &QModelIndex, first: i32, last: i32);

        #[qinvokable]
        #[cxx_name = "rowsAboutToBeInserted"]
        fn rows_about_to_be_inserted(self: Pin<&mut Self>, parent: &QModelIndex, first: i32, last: i32);

        #[qinvokable]
        #[cxx_name = "rowsRemoved"]
        fn rows_removed(self: Pin<&mut Self>, parent: &QModelIndex, first: i32, last: i32);

        #[qinvokable]
        #[cxx_name = "modelDestroyed"]
        fn model_destroyed(self: Pin<&mut Self>, model: &QObject);
    }
}

#[derive(Default)]
pub struct LogViewRust {
    word_wrap: bool,
    color_lines: bool,
    scroll: bool,
}

impl ffi::LogViewRust {
    pub fn new() -> Self {
        Self {
            color_lines: true,
            ..Default::default()
        }
    }

    pub fn set_model(mut self: Pin<&mut Self>, _model: &ffi::QAbstractItemModel) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn model(&self) -> Box<ffi::QAbstractItemModel> {
        Box::new(ffi::QAbstractItemModel::default())
    }

    pub fn set_word_wrap(mut self: Pin<&mut Self>, wrapping: bool) {
        self.as_mut().word_wrap = wrapping;
    }

    pub fn set_color_lines(mut self: Pin<&mut Self>, color_lines: bool) {
        self.as_mut().color_lines = color_lines;
    }

    pub fn find_next(mut self: Pin<&mut Self>, _what: &QString, _reverse: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn scroll_to_bottom(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn repopulate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn rows_inserted(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _first: i32, _last: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn rows_about_to_be_inserted(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _first: i32, _last: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn rows_removed(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _first: i32, _last: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn model_destroyed(mut self: Pin<&mut Self>, _model: &ffi::QObject) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
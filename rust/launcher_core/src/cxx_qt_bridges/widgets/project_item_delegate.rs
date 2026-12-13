// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProjectItemDelegate` — mirrors `launcher/ui/widgets/ProjectItem.h`.
//! Item delegate for project lists.

use cxx_qt_lib::{QModelIndex, QSize};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QStyledItemDelegate>);
        type QStyledItemDelegate;

        include!(<QPainter>);
        type QPainter;

        include!(<QStyleOptionViewItem>);
        type QStyleOptionViewItem;

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!(<QAbstractItemModel>);
        type QAbstractItemModel;

        include!(<QEvent>);
        type QEvent;

        include!(<QStyle>);
        type QStyle;

        include!("launcher/ui/widgets/ProjectItem.h");
        type ProjectItemDelegate;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProjectItemDelegateRust = super::ProjectItemDelegateRust;

        #[qinvokable]
        #[cxx_name = "paint"]
        fn paint(self: Pin<&mut Self>, painter: &QPainter, option: &QStyleOptionViewItem, index: &QModelIndex);

        #[qinvokable]
        #[cxx_name = "editorEvent"]
        fn editor_event(self: Pin<&mut Self>, event: &QEvent, model: &QAbstractItemModel, option: &QStyleOptionViewItem, index: &QModelIndex) -> bool;

        #[qsignal]
        fn checkboxClicked(self: Pin<&mut Self>, index: &QModelIndex);
    }
}

#[derive(Default)]
pub struct ProjectItemDelegateRust {}

impl ffi::ProjectItemDelegateRust {
    pub fn new() -> Self {
        Self {}
    }

    pub fn paint(mut self: Pin<&mut Self>, _painter: &ffi::QPainter, _option: &ffi::QStyleOptionViewItem, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn editor_event(mut self: Pin<&mut Self>, _event: &ffi::QEvent, _model: &ffi::QAbstractItemModel, _option: &ffi::QStyleOptionViewItem, _index: &ffi::QModelIndex) -> bool {
        false
    }

    pub fn checkbox_clicked(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Signal emission handled by cxx-qt
    }
}
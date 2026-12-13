// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ImportResourceDialog` — mirrors `launcher/ui/dialogs/ImportResourceDialog.h`.
//! Dialog for importing a resource (mod, resource pack, etc.) into an instance.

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

        include!("launcher/ui/dialogs/ImportResourceDialog.h");
        type ImportResourceDialog;
        type ModPlatform_ResourceType = i32;
        type InstanceProxyModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ImportResourceDialogRust = super::ImportResourceDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qproperty]
        fn selectedInstanceKey(&self) -> QString;

        #[qproperty]
        fn setSelectedInstanceKey(self: Pin<&mut Self>, value: &QString);

        #[qsignal]
        fn selectionChanged(self: Pin<&mut Self>, selected: &QItemSelection, deselected: &QItemSelection);

        #[qsignal]
        fn activated(self: Pin<&mut Self>, index: &QModelIndex);
    }
}

#[derive(Default)]
pub struct ImportResourceDialogRust {
    selected_instance_key: String,
    file_path: String,
    resource_type: i32,
}

impl ffi::ImportResourceDialogRust {
    pub fn new(file_path: &QString, resource_type: i32) -> Self {
        Self {
            selected_instance_key: String::new(),
            file_path: file_path.to_string(),
            resource_type,
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn selectedInstanceKey(&self) -> QString {
        QString::from(&self.selected_instance_key)
    }

    pub fn setSelectedInstanceKey(mut self: Pin<&mut Self>, value: &QString) {
        self.as_mut().selected_instance_key = value.to_string();
    }

    pub fn on_selection_changed(mut self: Pin<&mut Self>, _selected: &ffi::QItemSelection, _deselected: &ffi::QItemSelection) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_activated(mut self: Pin<&mut Self>, _index: &ffi::QModelIndex) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

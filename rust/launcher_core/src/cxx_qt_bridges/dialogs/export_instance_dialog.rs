// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ExportInstanceDialog` — mirrors `launcher/ui/dialogs/ExportInstanceDialog.h`.
//! Dialog for exporting an instance to a zip file.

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

        include!(<QModelIndex>);
        type QModelIndex;

        include!("launcher/ui/dialogs/ExportInstanceDialog.h");
        type ExportInstanceDialog;
        type BaseInstance;
        type FileIgnoreProxy;
        type FastFileIconProvider;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ExportInstanceDialogRust = super::ExportInstanceDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "done"]
        fn done(self: Pin<&mut Self>, result: i32);

        #[qsignal]
        fn rowsInserted(self: Pin<&mut Self>, parent: &QModelIndex, top: i32, bottom: i32);
    }
}

#[derive(Default)]
pub struct ExportInstanceDialogRust {
    instance_id: String,
    ignore_file_name: String,
}

impl ffi::ExportInstanceDialogRust {
    pub fn new(instance: &ffi::BaseInstance) -> Self {
        Self {
            instance_id: instance.id().to_string(),
            ignore_file_name: String::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn done(mut self: Pin<&mut Self>, result: i32) {
        if result == 1 { // Accepted
            self.as_mut().do_export();
        }
    }

    fn do_export(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn ignore_file_name(&self) -> QString {
        QString::from(&self.ignore_file_name)
    }

    pub fn on_rows_inserted(mut self: Pin<&mut Self>, _parent: &ffi::QModelIndex, _top: i32, _bottom: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

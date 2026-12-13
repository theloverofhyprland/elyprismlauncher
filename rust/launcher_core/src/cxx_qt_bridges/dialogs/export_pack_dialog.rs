// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ExportPackDialog` — mirrors `launcher/ui/dialogs/ExportPackDialog.h`.
//! Dialog for exporting a modpack/profile.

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

        include!("launcher/ui/dialogs/ExportPackDialog.h");
        type ExportPackDialog;
        type MinecraftInstance;
        type FileIgnoreProxy;
        type FastFileIconProvider;
        type ModPlatform_ResourceProvider = i32;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ExportPackDialogRust = super::ExportPackDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "done"]
        fn done(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        #[cxx_name = "validate"]
        fn validate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ExportPackDialogRust {
    instance_id: String,
    provider: i32,
    ignore_file_name: String,
}

impl ffi::ExportPackDialogRust {
    pub fn new(instance: &ffi::MinecraftInstance, provider: i32) -> Self {
        Self {
            instance_id: instance.id().to_string(),
            provider,
            ignore_file_name: String::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn done(mut self: Pin<&mut Self>, result: i32) {
        if result == 1 { // Accepted
            self.as_mut().validate();
        }
    }

    pub fn validate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn ignore_file_name(&self) -> QString {
        QString::from(&self.ignore_file_name)
    }
}

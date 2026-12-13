// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `UpdateAvailableDialog` — mirrors `launcher/ui/dialogs/UpdateAvailableDialog.h`.
//! Dialog showing available application update.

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

        include!("launcher/ui/dialogs/UpdateAvailableDialog.h");
        type UpdateAvailableDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type UpdateAvailableDialogRust = super::UpdateAvailableDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct UpdateAvailableDialogResultCode {
        pub install: i32,
        pub dont_install: i32,
        pub skip: i32,
    }

    impl Default for UpdateAvailableDialogResultCode {
        fn default() -> Self {
            Self {
                install: 10,
                dont_install: 11,
                skip: 12,
            }
        }
    }
}

#[derive(Default)]
pub struct UpdateAvailableDialogRust {
    current_version: String,
    available_version: String,
    release_notes: String,
}

impl ffi::UpdateAvailableDialogRust {
    pub fn new(current_version: &QString, available_version: &QString, release_notes: &QString) -> Self {
        Self {
            current_version: current_version.to_string(),
            available_version: available_version.to_string(),
            release_notes: release_notes.to_string(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }
}

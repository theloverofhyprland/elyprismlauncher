// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `NetworkJobFailedDialog` — mirrors `launcher/ui/dialogs/NetworkJobFailedDialog.h`.
//! Dialog showing failed network requests with retry options.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QUrl>);
        type QUrl;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/dialogs/NetworkJobFailedDialog.h");
        type NetworkJobFailedDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type NetworkJobFailedDialogRust = super::NetworkJobFailedDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "addFailedRequest"]
        fn add_failed_request(self: Pin<&mut Self>, url: &QUrl, error: &QString);

        #[qsignal]
        fn copyUrl(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct NetworkJobFailedDialogRust {
    job_name: String,
    attempts: i32,
    requests: i32,
    failed: i32,
    failed_requests: Vec<FailedRequest>,
}

#[derive(Debug, Clone)]
pub struct FailedRequest {
    url: String,
    error: String,
}

impl ffi::NetworkJobFailedDialogRust {
    pub fn new(job_name: &QString, attempts: i32, requests: i32, failed: i32) -> Self {
        Self {
            job_name: job_name.to_string(),
            attempts,
            requests,
            failed,
            failed_requests: Vec::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn add_failed_request(mut self: Pin<&mut Self>, url: &ffi::QUrl, error: &QString) {
        self.as_mut().failed_requests.push(FailedRequest {
            url: url.to_string(),
            error: error.to_string(),
        });
    }

    pub fn on_copy_url(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

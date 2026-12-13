// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ResourceDownloadTask` — mirrors `launcher/ResourceDownloadTask.h`.

use std::pin::Pin;
use cxx_qt_lib::{QString, QUrl};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ResourceDownloadTask = super::ResourceDownloadTaskRust;

        // Properties
        #[qproperty(QUrl, url)]
        #[qproperty(QString, destination)]
        #[qproperty(float, progress)]

        // Signals
        #[qsignal]
        fn progressChanged(self: Pin<&mut Self>, progress: f32);

        #[qsignal]
        fn finished(self: Pin<&mut Self>, success: bool, error: &QString);

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "start"]
        fn start(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "cancel"]
        fn cancel(self: Pin<&mut Self>);
    }
}

// Rust implementation
#[derive(Default)]
pub struct ResourceDownloadTaskRust {
    url: String,
    destination: String,
    progress: f32,
}

impl ffi::ResourceDownloadTask {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn url(&self) -> cxx_qt_lib::QUrl {
        cxx_qt_lib::QUrl::from(self.rust().url.as_str())
    }

    pub fn set_url(mut self: Pin<&mut Self>, url: &cxx_qt_lib::QUrl) {
        self.as_mut().rust_mut().url = url.to_string();
    }

    pub fn destination(&self) -> QString {
        self.rust().destination.clone().into()
    }

    pub fn set_destination(mut self: Pin<&mut Self>, dest: &QString) {
        self.as_mut().rust_mut().destination = dest.to_string();
    }

    pub fn progress(&self) -> f32 {
        self.rust().progress
    }

    pub fn start(mut self: Pin<&mut Self>) {
        // Start download using reqwest or similar
        self.as_mut().rust_mut().progress = 0.0;
    }

    pub fn cancel(mut self: Pin<&mut Self>) {
        // Cancel download
    }
}
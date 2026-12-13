// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProjectDescriptionPage` — mirrors `launcher/ui/widgets/ProjectDescriptionPage.h`.
//! Text browser for project descriptions with image support.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QTextBrowser>);
        type QTextBrowser;

        include!(<VariableSizedImageObject>);
        type VariableSizedImageObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/ProjectDescriptionPage.h");
        type ProjectDescriptionPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProjectDescriptionPageRust = super::ProjectDescriptionPageRust;

        #[qinvokable]
        #[cxx_name = "setMetaEntry"]
        fn set_meta_entry(self: Pin<&mut Self>, entry: &QString);

        #[qinvokable]
        #[cxx_name = "flush"]
        fn flush(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ProjectDescriptionPageRust {
    meta_entry: String,
}

impl ffi::ProjectDescriptionPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_meta_entry(mut self: Pin<&mut Self>, entry: &QString) {
        self.as_mut().meta_entry = entry.to_string();
    }

    pub fn flush(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
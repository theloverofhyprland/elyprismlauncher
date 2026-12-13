// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ThemeWizardPage` — mirrors `launcher/ui/setupwizard/ThemeWizardPage.h`.
//! Setup wizard theme selection page.

use std::pin::Pin;
use cxx_qt_lib::{QString};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWizardPage>);
        type QWizardPage;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/setupwizard/ThemeWizardPage.h");
        type ThemeWizardPage;

        type AppearanceWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type ThemeWizardPageRust = super::ThemeWizardPageRust;

        #[qinvokable]
        fn validatePage(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ThemeWizardPageRust {}

impl ffi::ThemeWizardPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn validatePage(&self) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
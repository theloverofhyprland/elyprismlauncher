// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `AutoJavaWizardPage` — mirrors `launcher/ui/setupwizard/AutoJavaWizardPage.h`.
//! Setup wizard automatic Java detection page.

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

        include!("launcher/ui/setupwizard/AutoJavaWizardPage.h");
        type AutoJavaWizardPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type AutoJavaWizardPageRust = super::AutoJavaWizardPageRust;

        #[qinvokable]
        fn initializePage(self: Pin<&mut Self>);

        #[qinvokable]
        fn validatePage(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct AutoJavaWizardPageRust {}

impl ffi::AutoJavaWizardPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initializePage(self: Pin<&mut Self>) {
    }

    pub fn validatePage(&self) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
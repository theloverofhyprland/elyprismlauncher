// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LoginWizardPage` — mirrors `launcher/ui/setupwizard/LoginWizardPage.h`.
//! Setup wizard login page.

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

        include!("launcher/ui/setupwizard/LoginWizardPage.h");
        type LoginWizardPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type LoginWizardPageRust = super::LoginWizardPageRust;

        #[qinvokable]
        fn initializePage(self: Pin<&mut Self>);

        #[qinvokable]
        fn validatePage(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn on_pushButton_clicked(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct LoginWizardPageRust {}

impl ffi::LoginWizardPageRust {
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

    pub fn on_pushButton_clicked(self: Pin<&mut Self>) {
    }
}
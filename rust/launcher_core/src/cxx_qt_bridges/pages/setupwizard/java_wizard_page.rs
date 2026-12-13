// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `JavaWizardPage` — mirrors `launcher/ui/setupwizard/JavaWizardPage.h`.
//! Setup wizard Java selection page.

use std::pin::Pin;
use cxx_qt_lib::{QString};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWizardPage>);
        type QWizardPage;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/setupwizard/JavaWizardPage.h");
        type JavaWizardPage;

        type JavaWizardWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type JavaWizardPageRust = super::JavaWizardPageRust;

        #[qinvokable]
        fn wantsRefreshButton(&self) -> bool;

        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        #[qinvokable]
        fn initializePage(self: Pin<&mut Self>);

        #[qinvokable]
        fn validatePage(&self) -> bool;

        #[qinvokable]
        fn setupUi(self: Pin<&mut Self>);

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct JavaWizardPageRust {}

impl ffi::JavaWizardPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn wantsRefreshButton(&self) -> bool {
        false
    }

    pub fn refresh(self: Pin<&mut Self>) {
    }

    pub fn initializePage(self: Pin<&mut Self>) {
    }

    pub fn validatePage(&self) -> bool {
        true
    }

    pub fn setupUi(self: Pin<&mut Self>) {
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
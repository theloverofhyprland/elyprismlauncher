// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LanguageWizardPage` — mirrors `launcher/ui/setupwizard/LanguageWizardPage.h`.
//! Setup wizard language selection page.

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

        include!("launcher/ui/setupwizard/LanguageWizardPage.h");
        type LanguageWizardPage;

        type LanguageSelectionWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type LanguageWizardPageRust = super::LanguageWizardPageRust;

        #[qinvokable]
        fn wantsRefreshButton(&self) -> bool;

        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        #[qinvokable]
        fn validatePage(&self) -> bool;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct LanguageWizardPageRust {}

impl ffi::LanguageWizardPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn wantsRefreshButton(&self) -> bool {
        false
    }

    pub fn refresh(self: Pin<&mut Self>) {
    }

    pub fn validatePage(&self) -> bool {
        true
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `BaseWizardPage` — mirrors `launcher/ui/setupwizard/BaseWizardPage.h`.
//! Base class for setup wizard pages.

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

        include!(<QEvent>);
        type QEvent = cxx_qt_lib::QEvent;

        include!("launcher/ui/setupwizard/BaseWizardPage.h");
        type BaseWizardPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWizardPage]
        type BaseWizardPageRust = super::BaseWizardPageRust;

        #[qinvokable]
        fn wantsRefreshButton(&self) -> bool;

        #[qinvokable]
        fn refresh(self: Pin<&mut Self>);

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeEvent(self: Pin<&mut Self>, event: &QEvent);
    }
}

#[derive(Default)]
pub struct BaseWizardPageRust {}

impl ffi::BaseWizardPageRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn wantsRefreshButton(&self) -> bool {
        false
    }

    pub fn refresh(self: Pin<&mut Self>) {
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }

    pub fn changeEvent(self: Pin<&mut Self>, _event: &QEvent) {
    }
}
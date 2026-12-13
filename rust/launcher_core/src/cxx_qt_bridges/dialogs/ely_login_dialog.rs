// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ElyLoginDialog` — mirrors `launcher/ui/dialogs/ElyLoginDialog.h`.
//! Ely-specific MSA login dialog extending MSALoginDialog.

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

        include!("launcher/ui/dialogs/MSALoginDialog.h");
        type MSALoginDialog;

        include!("launcher/ui/dialogs/ElyLoginDialog.h");
        type ElyLoginDialog;
        type MinecraftAccountPtr;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ElyLoginDialogRust = super::ElyLoginDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "newAccount"]
        fn new_account(parent: &QWidget) -> Box<MinecraftAccountPtr>;
    }
}

#[derive(Default)]
pub struct ElyLoginDialogRust {
    account_type: i32,
    link_url: String,
}

impl ffi::ElyLoginDialogRust {
    pub fn new() -> Self {
        Self {
            account_type: 0, // AccountType::MSA
            link_url: "https://www.microsoft.com/link".to_string(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn new_account(_parent: &ffi::QWidget) -> Box<ffi::MinecraftAccountPtr> {
        Box::new(ffi::MinecraftAccountPtr::default())
    }

    pub fn on_task_failed(mut self: Pin<&mut Self>, reason: &QString) {
        // Pure logic deferred to Phase 1/2 crates (MSALoginDialog base)
    }

    pub fn on_device_flow_status(mut self: Pin<&mut Self>, status: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_auth_flow_status(mut self: Pin<&mut Self>, status: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn authorize_with_browser(mut self: Pin<&mut Self>, url: &ffi::QUrl) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn authorize_with_browser_with_extra(mut self: Pin<&mut Self>, url: &QString, code: &QString, expires_in: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

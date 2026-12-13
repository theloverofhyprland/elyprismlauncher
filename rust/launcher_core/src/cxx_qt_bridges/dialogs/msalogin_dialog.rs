// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `MSALoginDialog` — mirrors `launcher/ui/dialogs/MSALoginDialog.h`.
//! Microsoft account login dialog using device code flow.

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

        include!("launcher/ui/dialogs/MSALoginDialog.h");
        type MSALoginDialog;
        type MinecraftAccountPtr;
        type AuthFlow;
        type AccountType = i32;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type MSALoginDialogRust = super::MSALoginDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "newAccount"]
        fn new_account(parent: &QWidget) -> Box<MinecraftAccountPtr>;

        #[qsignal]
        fn onTaskFailed(self: Pin<&mut Self>, reason: &QString);

        #[qsignal]
        fn onDeviceFlowStatus(self: Pin<&mut Self>, status: &QString);

        #[qsignal]
        fn onAuthFlowStatus(self: Pin<&mut Self>, status: &QString);

        #[qsignal]
        fn authorizeWithBrowser(self: Pin<&mut Self>, url: &QUrl);

        #[qsignal]
        fn authorizeWithBrowserWithExtra(self: Pin<&mut Self>, url: &QString, code: &QString, expiresIn: i32);
    }
}

#[derive(Default)]
pub struct MSALoginDialogRust {
    account_type: i32,
    link_url: String,
    account: Option<Box<ffi::MinecraftAccountPtr>>,
    devicecode_task: Option<Box<ffi::AuthFlow>>,
    authflow_task: Option<Box<ffi::AuthFlow>>,
    url: Option<Box<ffi::QUrl>>,
}

impl ffi::MSALoginDialogRust {
    pub fn new() -> Self {
        Self {
            account_type: 0, // AccountType::MSA
            link_url: "https://www.microsoft.com/link".to_string(),
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn new_account(_parent: &ffi::QWidget) -> Box<ffi::MinecraftAccountPtr> {
        Box::new(ffi::MinecraftAccountPtr::default())
    }

    pub fn on_task_failed(mut self: Pin<&mut Self>, reason: &QString) {
        // Pure logic deferred to Phase 1/2 crates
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

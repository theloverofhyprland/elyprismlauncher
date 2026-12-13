// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `InstallLoaderDialog` — mirrors `launcher/ui/dialogs/InstallLoaderDialog.h`.
//! Dialog for installing a mod loader (Forge, Fabric, etc.) in a profile.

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

        include!(<QList>);
        type QList_BasePage = cxx_qt_lib::QList<BasePage>;

        include!("launcher/ui/dialogs/InstallLoaderDialog.h");
        type InstallLoaderDialog;
        type PackProfile;
        type PageContainer;
        type BasePage;
        type QDialogButtonBox;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type InstallLoaderDialogRust = super::InstallLoaderDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "getPages"]
        fn get_pages(&self) -> QList_BasePage;

        #[qinvokable]
        #[cxx_name = "dialogTitle"]
        fn dialog_title(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "validate"]
        fn validate(self: Pin<&mut Self>, page: &BasePage);

        #[qinvokable]
        #[cxx_name = "done"]
        fn done(self: Pin<&mut Self>, result: i32);
    }
}

#[derive(Default)]
pub struct InstallLoaderDialogRust {
    profile_id: String,
    uid: String,
    pages: Vec<String>,
}

impl ffi::InstallLoaderDialogRust {
    pub fn new(profile: &ffi::PackProfile, uid: &QString) -> Self {
        Self {
            profile_id: profile.id().to_string(),
            uid: uid.to_string(),
            pages: Vec::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn get_pages(&self) -> ffi::QList_BasePage {
        ffi::QList_BasePage::default()
    }

    pub fn dialog_title(&self) -> QString {
        QString::from("Install Mod Loader")
    }

    pub fn validate(mut self: Pin<&mut Self>, _page: &ffi::BasePage) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn done(mut self: Pin<&mut Self>, _result: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

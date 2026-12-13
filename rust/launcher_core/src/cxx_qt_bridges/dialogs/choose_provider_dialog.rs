// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ChooseProviderDialog` — mirrors `launcher/ui/dialogs/ChooseProviderDialog.h`.
//! Dialog for selecting a mod resource provider.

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

        include!("launcher/ui/dialogs/ChooseProviderDialog.h");
        type ChooseProviderDialog;
        type ModPlatform_ResourceProvider = i32;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ChooseProviderDialogRust = super::ChooseProviderDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "getResponse"]
        fn get_response(&self) -> ChooseProviderDialogResponse;

        #[qinvokable]
        #[cxx_name = "setDescription"]
        fn set_description(self: Pin<&mut Self>, desc: &QString);

        #[qsignal]
        fn skipOne(self: Pin<&mut Self>);

        #[qsignal]
        fn skipAll(self: Pin<&mut Self>);

        #[qsignal]
        fn confirmOne(self: Pin<&mut Self>);

        #[qsignal]
        fn confirmAll(self: Pin<&mut Self>);
    }

    #[derive(Debug, Clone)]
    struct ChooseProviderDialogResponse {
        skip_all: bool,
        confirm_all: bool,
        try_others: bool,
        chosen: i32,
    }
}

#[derive(Default)]
pub struct ChooseProviderDialogRust {
    single_choice: bool,
    allow_skipping: bool,
    description: String,
    response: ffi::ChooseProviderDialogResponse,
}

impl ffi::ChooseProviderDialogRust {
    pub fn new(single_choice: bool, allow_skipping: bool) -> Self {
        Self {
            single_choice,
            allow_skipping,
            description: String::new(),
            response: ffi::ChooseProviderDialogResponse {
                skip_all: false,
                confirm_all: false,
                try_others: false,
                chosen: 0,
            },
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn get_response(&self) -> ffi::ChooseProviderDialogResponse {
        self.response.clone()
    }

    pub fn set_description(mut self: Pin<&mut Self>, desc: &QString) {
        self.as_mut().description = desc.to_string();
    }

    pub fn skip_one(mut self: Pin<&mut Self>) {
        self.as_mut().response.skip_all = false;
        self.as_mut().response.try_others = true;
    }

    pub fn skip_all(mut self: Pin<&mut Self>) {
        self.as_mut().response.skip_all = true;
    }

    pub fn confirm_one(mut self: Pin<&mut Self>) {
        self.as_mut().response.confirm_all = false;
    }

    pub fn confirm_all(mut self: Pin<&mut Self>) {
        self.as_mut().response.confirm_all = true;
    }

    pub fn add_providers(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn disable_input(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn get_selected_provider(&self) -> i32 {
        self.response.chosen
    }
}

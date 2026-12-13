// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProfileSelectDialog` — mirrors `launcher/ui/dialogs/ProfileSelectDialog.h`.
//! Dialog for selecting a Minecraft account/profile.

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

        include!("launcher/ui/dialogs/ProfileSelectDialog.h");
        type ProfileSelectDialog;
        type MinecraftAccountPtr;
        type AccountList;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProfileSelectDialogRust = super::ProfileSelectDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "selectedAccount"]
        fn selected_account(&self) -> Box<MinecraftAccountPtr>;

        #[qinvokable]
        #[cxx_name = "useAsGlobalDefault"]
        fn use_as_global_default(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "useAsInstDefault"]
        fn use_as_inst_default(&self) -> bool;

        #[qsignal]
        fn onButtonBoxAccepted(self: Pin<&mut Self>);

        #[qsignal]
        fn onButtonBoxRejected(self: Pin<&mut Self>);
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ProfileSelectDialogFlags {
        pub no_flags: i32,
        pub global_default_checkbox: i32,
        pub instance_default_checkbox: i32,
    }

    impl Default for ProfileSelectDialogFlags {
        fn default() -> Self {
            Self {
                no_flags: 0,
                global_default_checkbox: 1,
                instance_default_checkbox: 2,
            }
        }
    }
}

#[derive(Default)]
pub struct ProfileSelectDialogRust {
    message: String,
    flags: i32,
    selected_account: Option<Box<ffi::MinecraftAccountPtr>>,
    use_as_global_default: bool,
    use_as_inst_default: bool,
    accounts: Vec<Box<ffi::MinecraftAccountPtr>>,
}

impl ffi::ProfileSelectDialogRust {
    pub fn new(message: &QString, flags: i32) -> Self {
        Self {
            message: message.to_string(),
            flags,
            selected_account: None,
            use_as_global_default: false,
            use_as_inst_default: false,
            accounts: Vec::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn selected_account(&self) -> Box<ffi::MinecraftAccountPtr> {
        self.selected_account.clone().unwrap_or_default()
    }

    pub fn use_as_global_default(&self) -> bool {
        self.use_as_global_default
    }

    pub fn use_as_inst_default(&self) -> bool {
        self.use_as_inst_default
    }

    pub fn on_button_box_accepted(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_button_box_rejected(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

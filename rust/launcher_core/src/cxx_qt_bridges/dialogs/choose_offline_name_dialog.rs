// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ChooseOfflineNameDialog` — mirrors `launcher/ui/dialogs/ChooseOfflineNameDialog.h`.
//! Dialog for entering an offline mode username.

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

        include!("launcher/ui/dialogs/ChooseOfflineNameDialog.h");
        type ChooseOfflineNameDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ChooseOfflineNameDialogRust = super::ChooseOfflineNameDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "getUsername"]
        fn get_username(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setUsername"]
        fn set_username(self: Pin<&mut Self>, username: &QString);

        #[qsignal]
        fn usernameTextEdited(self: Pin<&mut Self>, new_text: &QString);

        #[qsignal]
        fn allowInvalidUsernamesChanged(self: Pin<&mut Self>, check_state: i32);
    }
}

#[derive(Default)]
pub struct ChooseOfflineNameDialogRust {
    username: String,
    allow_invalid: bool,
    validator_pattern: String,
}

impl ffi::ChooseOfflineNameDialogRust {
    pub fn new(message: &QString) -> Self {
        Self {
            username: String::new(),
            allow_invalid: false,
            validator_pattern: "^[A-Za-z0-9_]{3,16}$".to_string(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn get_username(&self) -> QString {
        QString::from(&self.username)
    }

    pub fn set_username(mut self: Pin<&mut Self>, username: &QString) {
        self.as_mut().username = username.to_string();
        self.as_mut().update_accept_allowed(&username);
    }

    fn update_accept_allowed(&mut self, username: &QString) {
        let allowed = if self.allow_invalid {
            !username.is_empty()
        } else {
            !username.is_empty() && username.to_string().chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && username.length() >= 3 && username.length() <= 16
        };
    }

    pub fn on_username_text_edited(mut self: Pin<&mut Self>, new_text: &QString) {
        self.as_mut().update_accept_allowed(new_text);
    }

    pub fn on_allow_invalid_usernames_check_state_changed(mut self: Pin<&mut Self>, check_state: i32) {
        self.as_mut().allow_invalid = check_state != 0;
        let username = QString::from(&self.username);
        self.as_mut().update_accept_allowed(&username);
    }
}

// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ScrollMessageBox` — mirrors `launcher/ui/dialogs/ScrollMessageBox.h`.
//! Dialog with scrollable message body and optional checkbox.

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

        include!("launcher/ui/dialogs/ScrollMessageBox.h");
        type ScrollMessageBox;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ScrollMessageBoxRust = super::ScrollMessageBoxRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "isOptionChecked"]
        fn is_option_checked(&self) -> bool;
    }
}

#[derive(Default)]
pub struct ScrollMessageBoxRust {
    title: String,
    text: String,
    body: String,
    option: String,
    option_checked: bool,
}

impl ffi::ScrollMessageBoxRust {
    pub fn new(parent: &ffi::QWidget, title: &QString, text: &QString, body: &QString, option: &QString) -> Self {
        Self {
            title: title.to_string(),
            text: text.to_string(),
            body: body.to_string(),
            option: option.to_string(),
            option_checked: false,
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn is_option_checked(&self) -> bool {
        self.option_checked
    }
}

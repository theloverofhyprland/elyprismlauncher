// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `CustomMessageBox` — mirrors `launcher/ui/dialogs/CustomMessageBox.h`.
//! Static utility for creating selectable message boxes.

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

        include!(<QMessageBox>);
        type QMessageBox;
        type QMessageBox_Icon = i32;
        type QMessageBox_StandardButtons = i32;
        type QMessageBox_StandardButton = i32;

        include!(<QCheckBox>);
        type QCheckBox;

        include!("launcher/ui/dialogs/CustomMessageBox.h");
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type CustomMessageBoxRust = super::CustomMessageBoxRust;

        #[qinvokable]
        #[cxx_name = "selectable"]
        fn selectable(
            parent: &QWidget,
            title: &QString,
            text: &QString,
            icon: i32,
            buttons: i32,
            default_button: i32,
            checkbox: &QCheckBox,
        ) -> Box<QMessageBox>;
    }
}

#[derive(Default)]
pub struct CustomMessageBoxRust;

impl ffi::CustomMessageBoxRust {
    pub fn new() -> Self {
        Self
    }

    pub fn selectable(
        &self,
        parent: &ffi::QWidget,
        title: &QString,
        text: &QString,
        icon: i32,
        buttons: i32,
        default_button: i32,
        _checkbox: &ffi::QCheckBox,
    ) -> Box<ffi::QMessageBox> {
        // This is a static utility function - the actual implementation
        // is in C++. The Rust side just provides the bridge.
        Box::new(ffi::QMessageBox::default())
    }
}

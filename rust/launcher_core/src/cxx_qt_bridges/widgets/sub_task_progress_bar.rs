// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `SubTaskProgressBar` — mirrors `launcher/ui/widgets/SubTaskProgressBar.h`.
//! Progress bar for subtasks.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/SubTaskProgressBar.h");
        type SubTaskProgressBar;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type SubTaskProgressBarRust = super::SubTaskProgressBarRust;

        #[qinvokable]
        #[cxx_name = "setRange"]
        fn set_range(self: Pin<&mut Self>, min: i32, max: i32);

        #[qinvokable]
        #[cxx_name = "setValue"]
        fn set_value(self: Pin<&mut Self>, value: i32);

        #[qinvokable]
        #[cxx_name = "setStatus"]
        fn set_status(self: Pin<&mut Self>, status: &QString);

        #[qinvokable]
        #[cxx_name = "setDetails"]
        fn set_details(self: Pin<&mut Self>, details: &QString);
    }
}

#[derive(Default)]
pub struct SubTaskProgressBarRust {
    min: i32,
    max: i32,
    value: i32,
    status: String,
    details: String,
}

impl ffi::SubTaskProgressBarRust {
    pub fn new() -> Self {
        Self { max: 100, ..Default::default() }
    }

    pub fn set_range(mut self: Pin<&mut Self>, min: i32, max: i32) {
        self.as_mut().min = min;
        self.as_mut().max = max;
    }

    pub fn set_value(mut self: Pin<&mut Self>, value: i32) {
        self.as_mut().value = value;
    }

    pub fn set_status(mut self: Pin<&mut Self>, status: &QString) {
        self.as_mut().status = status.to_string();
    }

    pub fn set_details(mut self: Pin<&mut Self>, details: &QString) {
        self.as_mut().details = details.to_string();
    }
}
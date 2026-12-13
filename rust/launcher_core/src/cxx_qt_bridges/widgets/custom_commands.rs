// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `CustomCommands` — mirrors `launcher/ui/widgets/CustomCommands.h`.
//! Widget for custom commands (prelaunch, wrapper, postexit).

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

        include!("launcher/ui/widgets/CustomCommands.h");
        type CustomCommands;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type CustomCommandsRust = super::CustomCommandsRust;

        #[qinvokable]
        #[cxx_name = "initialize"]
        fn initialize(self: Pin<&mut Self>, checkable: bool, checked: bool, prelaunch: &QString, wrapper: &QString, postexit: &QString);

        #[qinvokable]
        #[cxx_name = "retranslate"]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "checked"]
        fn checked(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "prelaunchCommand"]
        fn prelaunch_command(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "wrapperCommand"]
        fn wrapper_command(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "postexitCommand"]
        fn postexit_command(&self) -> QString;
    }
}

#[derive(Default)]
pub struct CustomCommandsRust {
    checkable: bool,
    checked: bool,
    prelaunch: String,
    wrapper: String,
    postexit: String,
}

impl ffi::CustomCommandsRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(mut self: Pin<&mut Self>, checkable: bool, checked: bool, prelaunch: &QString, wrapper: &QString, postexit: &QString) {
        self.as_mut().checkable = checkable;
        self.as_mut().checked = checked;
        self.as_mut().prelaunch = prelaunch.to_string();
        self.as_mut().wrapper = wrapper.to_string();
        self.as_mut().postexit = postexit.to_string();
    }

    pub fn retranslate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn checked(&self) -> bool {
        self.checked
    }

    pub fn prelaunch_command(&self) -> QString {
        self.prelaunch.clone().into()
    }

    pub fn wrapper_command(&self) -> QString {
        self.wrapper.clone().into()
    }

    pub fn postexit_command(&self) -> QString {
        self.postexit.clone().into()
    }
}
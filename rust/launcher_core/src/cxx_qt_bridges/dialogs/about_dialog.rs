// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `AboutDialog` — mirrors `launcher/ui/dialogs/AboutDialog.h`.
//! Displays application information, credits, and license.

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

        include!("launcher/ui/dialogs/AboutDialog.h");
        type AboutDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type AboutDialogRust = super::AboutDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;
    }
}

#[derive(Default)]
pub struct AboutDialogRust {
    launcher_name: String,
    version: String,
    platform: String,
    commit: String,
    build_date: String,
    channel: String,
    git_url: String,
    copyright: String,
}

impl ffi::AboutDialogRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_launcher_name(&mut self, name: &QString) {
        self.launcher_name = name.to_string();
    }

    pub fn set_version(&mut self, version: &QString) {
        self.version = version.to_string();
    }

    pub fn set_platform(&mut self, platform: &QString) {
        self.platform = platform.to_string();
    }

    pub fn set_commit(&mut self, commit: &QString) {
        self.commit = commit.to_string();
    }

    pub fn set_build_date(&mut self, build_date: &QString) {
        self.build_date = build_date.to_string();
    }

    pub fn set_channel(&mut self, channel: &QString) {
        self.channel = channel.to_string();
    }

    pub fn set_git_url(&mut self, git_url: &QString) {
        self.git_url = git_url.to_string();
    }

    pub fn set_copyright(&mut self, copyright: &QString) {
        self.copyright = copyright.to_string();
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }
}

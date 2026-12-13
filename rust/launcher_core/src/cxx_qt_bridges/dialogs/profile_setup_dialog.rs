// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProfileSetupDialog` — mirrors `launcher/ui/dialogs/ProfileSetupDialog.h`.
//! Dialog for setting up a Minecraft profile (name, skin, cape).

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QIcon>);
        type QIcon;

        include!(<QNetworkReply>);
        type QNetworkReply;

        include!(<QTimer>);
        type QTimer;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qbytearray.h");
        type QByteArray = cxx_qt_lib::QByteArray;

        include!("launcher/ui/dialogs/ProfileSetupDialog.h");
        type ProfileSetupDialog;
        type MinecraftAccountPtr;
        type Net_Download;
        type Net_Upload;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProfileSetupDialogRust = super::ProfileSetupDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qsignal]
        fn onButtonBoxAccepted(self: Pin<&mut Self>);

        #[qsignal]
        fn onButtonBoxRejected(self: Pin<&mut Self>);

        #[qsignal]
        fn nameEdited(self: Pin<&mut Self>, name: &QString);

        #[qsignal]
        fn startCheck(self: Pin<&mut Self>);

        #[qsignal]
        fn checkFinished(self: Pin<&mut Self>, response: &QByteArray);

        #[qsignal]
        fn setupProfileFinished(self: Pin<&mut Self>, response: &QByteArray);

        #[qproperty]
        fn nameStatus(&self) -> i32;

        #[qproperty]
        fn setNameStatus(self: Pin<&mut Self>, status: i32);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameStatus {
    NotSet = 0,
    Pending = 1,
    Available = 2,
    Exists = 3,
    Error = 4,
}

impl Default for NameStatus {
    fn default() -> Self {
        Self::NotSet
    }
}

#[derive(Default)]
pub struct ProfileSetupDialogRust {
    account_to_setup: Option<Box<ffi::MinecraftAccountPtr>>,
    name_status: NameStatus,
    good_icon: Option<Box<ffi::QIcon>>,
    yellow_icon: Option<Box<ffi::QIcon>>,
    bad_icon: Option<Box<ffi::QIcon>>,
    validity_action: Option<Box<ffi::QAction>>,
    queued_check: String,
    is_checking: bool,
    is_working: bool,
    current_check: String,
    check_start_timer: Option<Box<ffi::QTimer>>,
    check_task: Option<Box<ffi::Net_Download>>,
    profile_task: Option<Box<ffi::Net_Upload>>,
}

impl ffi::ProfileSetupDialogRust {
    pub fn new(account_to_setup: &ffi::MinecraftAccountPtr) -> Self {
        Self {
            account_to_setup: Some(Box::new(account_to_setup.clone())),
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn nameStatus(&self) -> i32 {
        self.name_status as i32
    }

    pub fn setNameStatus(mut self: Pin<&mut Self>, status: i32) {
        self.as_mut().name_status = match status {
            0 => NameStatus::NotSet,
            1 => NameStatus::Pending,
            2 => NameStatus::Available,
            3 => NameStatus::Exists,
            4 => NameStatus::Error,
            _ => NameStatus::NotSet,
        };
    }

    pub fn on_button_box_accepted(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_button_box_rejected(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_name_edited(mut self: Pin<&mut Self>, name: &QString) {
        self.as_mut().schedule_check(name);
    }

    pub fn on_start_check(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_check_finished(mut self: Pin<&mut Self>, response: &ffi::QByteArray) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_setup_profile_finished(mut self: Pin<&mut Self>, response: &ffi::QByteArray) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn schedule_check(&mut self, name: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn check_name(&mut self, name: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn set_name_status(&mut self, status: NameStatus, error_string: &QString) {
        self.name_status = status;
    }

    fn setup_profile(&mut self, profile_name: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

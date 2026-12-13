// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `NewComponentDialog` — mirrors `launcher/ui/dialogs/NewComponentDialog.h`.
//! Dialog for creating a new component (instance, group, etc.).

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_QString = cxx_qt_lib::QList<QString>;

        include!("launcher/ui/dialogs/NewComponentDialog.h");
        type NewComponentDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type NewComponentDialogRust = super::NewComponentDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "name"]
        fn name(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "uid"]
        fn uid(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setBlacklist"]
        fn set_blacklist(self: Pin<&mut Self>, bad_uids: &QList_QString);

        #[qsignal]
        fn updateDialogState(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct NewComponentDialogRust {
    name: String,
    uid: String,
    original_placeholder_text: String,
    uid_blacklist: Vec<String>,
}

impl ffi::NewComponentDialogRust {
    pub fn new(initial_name: &QString, initial_uid: &QString) -> Self {
        Self {
            name: initial_name.to_string(),
            uid: initial_uid.to_string(),
            original_placeholder_text: String::new(),
            uid_blacklist: Vec::new(),
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn name(&self) -> QString {
        QString::from(&self.name)
    }

    pub fn uid(&self) -> QString {
        QString::from(&self.uid)
    }

    pub fn set_blacklist(mut self: Pin<&mut Self>, bad_uids: &ffi::QList_QString) {
        let mut blacklist = Vec::new();
        for i in 0..bad_uids.size() {
            if let Some(uid) = bad_uids.get(i) {
                blacklist.push(uid.to_string());
            }
        }
        self.as_mut().uid_blacklist = blacklist;
    }

    pub fn on_update_dialog_state(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

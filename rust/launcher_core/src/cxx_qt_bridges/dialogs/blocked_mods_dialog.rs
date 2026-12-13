// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `BlockedModsDialog` — mirrors `launcher/ui/dialogs/BlockedModsDialog.h`.
//! Dialog for handling blocked/modded mods that fail hash verification.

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

        include!("launcher/ui/dialogs/BlockedModsDialog.h");
        type BlockedModsDialog;
        type BlockedMod;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type BlockedModsDialogRust = super::BlockedModsDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "getResponse"]
        fn get_response(&self) -> BlockedModsDialogResponse;

        #[qsignal]
        fn directoryChanged(self: Pin<&mut Self>, path: &QString);

        #[qsignal]
        fn rehashPending(self: Pin<&mut Self>);
    }

    #[derive(Debug, Clone)]
    struct BlockedMod {
        name: QString,
        websiteUrl: QString,
        hash: QString,
        matched: bool,
        localPath: QString,
        targetFolder: QString,
        disabled: bool,
        move: bool,
    }

    #[derive(Debug, Clone)]
    struct BlockedModsDialogResponse {
        skipAll: bool,
        confirmAll: bool,
        tryOthers: bool,
        chosenProvider: i32,
    }
}

#[derive(Default)]
pub struct BlockedModsDialogRust {
    mods: Vec<ffi::BlockedMod>,
    hash_type: String,
    rehash_pending: bool,
}

impl ffi::BlockedModsDialogRust {
    pub fn new(title: &QString, text: &QString, mods: &QList<ffi::BlockedMod>, hash_type: &QString) -> Self {
        let mut rust_mods = Vec::new();
        for i in 0..mods.size() {
            if let Some(mod_item) = mods.get(i) {
                rust_mods.push(mod_item.clone());
            }
        }
        Self {
            mods: rust_mods,
            hash_type: hash_type.to_string(),
            rehash_pending: false,
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn get_response(&self) -> ffi::BlockedModsDialogResponse {
        ffi::BlockedModsDialogResponse {
            skipAll: false,
            confirmAll: false,
            tryOthers: false,
            chosenProvider: 0,
        }
    }

    pub fn open_all(&mut self, missing_only: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn add_download_folder(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn scan_paths(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn validate_matched_mods(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn run_hash_task(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

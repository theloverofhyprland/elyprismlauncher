// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ExportToModListDialog` — mirrors `launcher/ui/dialogs/ExportToModListDialog.h`.
//! Dialog for exporting a mod list to various formats.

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
        type QList_Mod = cxx_qt_lib::QList<Mod>;

        include!("launcher/ui/dialogs/ExportToModListDialog.h");
        type ExportToModListDialog;
        type Mod;
        type ExportToModList_Formats = i32;
        type ExportToModList_OptionalData = i32;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ExportToModListDialogRust = super::ExportToModListDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "done"]
        fn done(self: Pin<&mut Self>, result: i32);

        #[qsignal]
        fn formatChanged(self: Pin<&mut Self>, index: i32);

        #[qsignal]
        fn trigger(self: Pin<&mut Self>);

        #[qsignal]
        fn addExtra(self: Pin<&mut Self>, option: i32);
    }
}

#[derive(Default)]
pub struct ExportToModListDialogRust {
    name: String,
    mods: Vec<ffi::Mod>,
    template_changed: bool,
    format: i32,
}

impl ffi::ExportToModListDialogRust {
    pub fn new(name: &QString, mods: &QList<ffi::Mod>) -> Self {
        let mut rust_mods = Vec::new();
        for i in 0..mods.size() {
            if let Some(mod_item) = mods.get(i) {
                rust_mods.push(mod_item.clone());
            }
        }
        Self {
            name: name.to_string(),
            mods: rust_mods,
            template_changed: false,
            format: 0, // ExportToModList::Formats::HTML
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn done(mut self: Pin<&mut Self>, result: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_format_changed(mut self: Pin<&mut Self>, index: i32) {
        self.as_mut().format = index;
        self.as_mut().template_changed = true;
    }

    pub fn on_trigger(mut self: Pin<&mut Self>) {
        self.as_mut().trigger_imp();
    }

    pub fn on_add_extra(mut self: Pin<&mut Self>, option: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn trigger_imp(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn extension(&self) -> QString {
        match self.format {
            0 => QString::from(".html"),
            1 => QString::from(".json"),
            2 => QString::from(".txt"),
            3 => QString::from(".md"),
            _ => QString::from(".txt"),
        }
    }

    fn enable_custom(&mut self, enabled: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `NotesPage` — mirrors `launcher/ui/pages/instance/NotesPage.h`.
//! Instance notes page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        include!("launcher/ui/pages/instance/NotesPage.h");
        type NotesPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type NotesPageRust = super::NotesPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn apply(self: Pin<&mut Self>) -> bool;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct NotesPageRust {
    instance_id: String,
}

impl ffi::NotesPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Notes".into()
    }

    pub fn icon(&self) -> QIcon {
        let icon = QIcon::from_theme("notes");
        if icon.is_null() {
            QIcon::from_theme("news")
        } else {
            icon
        }
    }

    pub fn id(&self) -> QString {
        "notes".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn helpPage(&self) -> QString {
        "Notes".into()
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
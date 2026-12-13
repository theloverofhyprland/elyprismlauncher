// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VersionPage` — mirrors `launcher/ui/pages/instance/VersionPage.h`.
//! Instance version selection page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QMainWindow>);
        type QMainWindow;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qicon.h");
        type QIcon = cxx_qt_lib::QIcon;

        // Forward declarations
        type MinecraftInstance;

        include!("launcher/ui/pages/instance/VersionPage.h");
        type VersionPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type VersionPageRust = super::VersionPageRust;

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
    }
}

#[derive(Default)]
pub struct VersionPageRust {
    instance_id: String,
}

impl ffi::VersionPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Version".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("version")
    }

    pub fn id(&self) -> QString {
        "version".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn helpPage(&self) -> QString {
        "Version".into()
    }
}
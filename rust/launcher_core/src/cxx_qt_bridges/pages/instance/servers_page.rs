// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ServersPage` — mirrors `launcher/ui/pages/instance/ServersPage.h`.
//! Instance server list page.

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

        include!("launcher/ui/pages/instance/ServersPage.h");
        type ServersPage;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type ServersPageRust = super::ServersPageRust;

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
pub struct ServersPageRust {
    instance_id: String,
}

impl ffi::ServersPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Servers".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("servers")
    }

    pub fn id(&self) -> QString {
        "servers".into()
    }

    pub fn apply(self: Pin<&mut Self>) -> bool {
        true
    }

    pub fn helpPage(&self) -> QString {
        "Servers".into()
    }
}
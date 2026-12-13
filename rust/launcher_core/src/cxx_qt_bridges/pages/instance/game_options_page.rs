// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `GameOptionsPage` — mirrors `launcher/ui/pages/instance/GameOptionsPage.h`.
//! Instance game options page.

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

        include!("launcher/ui/pages/instance/GameOptionsPage.h");
        type GameOptionsPage;

        type GameOptions;
        type MinecraftInstance;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type GameOptionsPageRust = super::GameOptionsPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn openedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn closedImpl(self: Pin<&mut Self>);

        #[qinvokable]
        fn retranslate(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct GameOptionsPageRust {
    instance_id: String,
}

impl ffi::GameOptionsPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Game Options".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("settings")
    }

    pub fn id(&self) -> QString {
        "gameoptions".into()
    }

    pub fn helpPage(&self) -> QString {
        "Game-Options-management".into()
    }

    pub fn openedImpl(self: Pin<&mut Self>) {
    }

    pub fn closedImpl(self: Pin<&mut Self>) {
    }

    pub fn retranslate(self: Pin<&mut Self>) {
    }
}
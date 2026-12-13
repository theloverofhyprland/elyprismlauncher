// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ShaderPackPage` — mirrors `launcher/ui/pages/instance/ShaderPackPage.h`.
//! Instance shader packs management page.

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

        include!("launcher/ui/pages/instance/ShaderPackPage.h");
        type ShaderPackPage;

        include!("minecraft/mod/ShaderPackFolderModel.h");
        type ShaderPackFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type ShaderPackPageRust = super::ShaderPackPageRust;

        #[qinvokable]
        fn displayName(&self) -> QString;

        #[qinvokable]
        fn icon(&self) -> QIcon;

        #[qinvokable]
        fn id(&self) -> QString;

        #[qinvokable]
        fn helpPage(&self) -> QString;

        #[qinvokable]
        fn shouldDisplay(&self) -> bool;

        #[qinvokable]
        fn downloadShaderPack(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadDialogFinished(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        fn updateShaderPacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn deleteShaderPackMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeShaderPackVersion(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ShaderPackPageRust {
    instance_id: String,
}

impl ffi::ShaderPackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Shader Packs".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("shaderpacks")
    }

    pub fn id(&self) -> QString {
        "shaderpacks".into()
    }

    pub fn helpPage(&self) -> QString {
        "shader-packs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn downloadShaderPack(self: Pin<&mut Self>) {
    }

    pub fn downloadDialogFinished(self: Pin<&mut Self>, _result: i32) {
    }

    pub fn updateShaderPacks(self: Pin<&mut Self>) {
    }

    pub fn deleteShaderPackMetadata(self: Pin<&mut Self>) {
    }

    pub fn changeShaderPackVersion(self: Pin<&mut Self>) {
    }
}
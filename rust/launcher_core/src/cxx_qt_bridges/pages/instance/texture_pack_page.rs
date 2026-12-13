// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `TexturePackPage` — mirrors `launcher/ui/pages/instance/TexturePackPage.h`.
//! Instance texture packs management page.

use std::pin::Pin;
use cxx_qt_lib::{QString, QIcon, QModelIndex};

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

        include!(<QModelIndex>);
        type QModelIndex = cxx_qt_lib::QModelIndex;

        include!("launcher/ui/pages/instance/TexturePackPage.h");
        type TexturePackPage;

        include!("minecraft/mod/TexturePackFolderModel.h");
        type TexturePackFolderModel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QMainWindow]
        type TexturePackPageRust = super::TexturePackPageRust;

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
        fn updateFrame(self: Pin<&mut Self>, current: &QModelIndex, previous: &QModelIndex);

        #[qinvokable]
        fn downloadTexturePacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadDialogFinished(self: Pin<&mut Self>, result: i32);

        #[qinvokable]
        fn updateTexturePacks(self: Pin<&mut Self>);

        #[qinvokable]
        fn deleteTexturePackMetadata(self: Pin<&mut Self>);

        #[qinvokable]
        fn changeTexturePackVersion(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct TexturePackPageRust {
    instance_id: String,
}

impl ffi::TexturePackPageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn displayName(&self) -> QString {
        "Texture packs".into()
    }

    pub fn icon(&self) -> QIcon {
        QIcon::from_theme("resourcepacks")
    }

    pub fn id(&self) -> QString {
        "texturepacks".into()
    }

    pub fn helpPage(&self) -> QString {
        "Texture-packs".into()
    }

    pub fn shouldDisplay(&self) -> bool {
        true
    }

    pub fn updateFrame(self: Pin<&mut Self>, _current: &QModelIndex, _previous: &QModelIndex) {
    }

    pub fn downloadTexturePacks(self: Pin<&mut Self>) {
    }

    pub fn downloadDialogFinished(self: Pin<&mut Self>, _result: i32) {
    }

    pub fn updateTexturePacks(self: Pin<&mut Self>) {
    }

    pub fn deleteTexturePackMetadata(self: Pin<&mut Self>) {
    }

    pub fn changeTexturePackVersion(self: Pin<&mut Self>) {
    }
}
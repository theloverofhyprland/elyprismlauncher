// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `TexturePackResourcePage` — mirrors `launcher/ui/pages/modplatform/TexturePackPage.h`.
//! Texture pack browsing and download page.

use std::pin::Pin;
use cxx_qt_lib::{QString};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/pages/modplatform/TexturePackPage.h");
        type TexturePackResourcePage;

        include!("launcher/ui/pages/modplatform/ResourcePackPage.h");
        type ResourcePackResourcePage;

        include!("launcher/ui/pages/modplatform/TexturePackModel.h");
        type TexturePackResourceModel;

        include!("modplatform/ModIndex.h");
        type IndexedPack;
        type IndexedVersion;

        include!("minecraft/mod/ResourceFolderModel.h");
        type ResourceFolderModel;

        include!("ui/dialogs/ResourceDownloadDialog.h");
        type TexturePackDownloadDialog;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QWidget]
        type TexturePackResourcePageRust = super::TexturePackResourcePageRust;

        #[qinvokable]
        fn resourcesString(&self) -> QString;

        #[qinvokable]
        fn resourceString(&self) -> QString;
    }
}

#[derive(Default)]
pub struct TexturePackResourcePageRust {
    instance_id: String,
}

impl ffi::TexturePackResourcePageRust {
    pub fn new(instance_id: &QString) -> Self {
        Self {
            instance_id: instance_id.to_string(),
        }
    }

    pub fn resourcesString(&self) -> QString {
        "texture packs".into()
    }

    pub fn resourceString(&self) -> QString {
        "texture pack".into()
    }
}
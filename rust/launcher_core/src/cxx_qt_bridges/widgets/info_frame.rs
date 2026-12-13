// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `InfoFrame` — mirrors `launcher/ui/widgets/InfoFrame.h`.
//! Frame for displaying mod/resource pack information.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QFrame>);
        type QFrame;

        include!(<QPixmap>);
        type QPixmap;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/InfoFrame.h");
        type InfoFrame;
        type Mod;
        type Resource;
        type ResourcePack;
        type DataPack;
        type TexturePack;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type InfoFrameRust = super::InfoFrameRust;

        #[qinvokable]
        #[cxx_name = "setName"]
        fn set_name(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "setDescription"]
        fn set_description(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "setImage"]
        fn set_image(self: Pin<&mut Self>, img: &QPixmap);

        #[qinvokable]
        #[cxx_name = "setLicense"]
        fn set_license(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "setIssueTracker"]
        fn set_issue_tracker(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "clear"]
        fn clear(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "updateWithMod"]
        fn update_with_mod(self: Pin<&mut Self>, mod_: &Mod);

        #[qinvokable]
        #[cxx_name = "updateWithResource"]
        fn update_with_resource(self: Pin<&mut Self>, resource: &Resource);

        #[qinvokable]
        #[cxx_name = "updateWithResourcePack"]
        fn update_with_resource_pack(self: Pin<&mut Self>, rp: &ResourcePack);

        #[qinvokable]
        #[cxx_name = "updateWithDataPack"]
        fn update_with_data_pack(self: Pin<&mut Self>, rp: &DataPack);

        #[qinvokable]
        #[cxx_name = "updateWithTexturePack"]
        fn update_with_texture_pack(self: Pin<&mut Self>, tp: &TexturePack);

        #[qinvokable]
        #[cxx_name = "renderColorCodes"]
        fn render_color_codes(input: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "descriptionEllipsisHandler"]
        fn description_ellipsis_handler(self: Pin<&mut Self>, link: &QString);

        #[qinvokable]
        #[cxx_name = "licenseEllipsisHandler"]
        fn license_ellipsis_handler(self: Pin<&mut Self>, link: &QString);

        #[qinvokable]
        #[cxx_name = "boxClosed"]
        fn box_closed(self: Pin<&mut Self>, result: i32);
    }
}

#[derive(Default)]
pub struct InfoFrameRust {
    name: String,
    description: String,
    license: String,
}

impl ffi::InfoFrameRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_name(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().name = text.to_string();
    }

    pub fn set_description(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().description = text.to_string();
    }

    pub fn set_image(mut self: Pin<&mut Self>, _img: &ffi::QPixmap) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_license(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().license = text.to_string();
    }

    pub fn set_issue_tracker(mut self: Pin<&mut Self>, _text: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn clear(mut self: Pin<&mut Self>) {
        self.as_mut().name.clear();
        self.as_mut().description.clear();
        self.as_mut().license.clear();
    }

    pub fn update_with_mod(mut self: Pin<&mut Self>, _mod_: &ffi::Mod) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn update_with_resource(mut self: Pin<&mut Self>, _resource: &ffi::Resource) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn update_with_resource_pack(mut self: Pin<&mut Self>, _rp: &ffi::ResourcePack) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn update_with_data_pack(mut self: Pin<&mut Self>, _rp: &ffi::DataPack) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn update_with_texture_pack(mut self: Pin<&mut Self>, _tp: &ffi::TexturePack) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn render_color_codes(input: &QString) -> QString {
        input.to_string().replace("&", "§").into()
    }

    pub fn description_ellipsis_handler(mut self: Pin<&mut Self>, _link: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn license_ellipsis_handler(mut self: Pin<&mut Self>, _link: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn box_closed(mut self: Pin<&mut Self>, _result: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
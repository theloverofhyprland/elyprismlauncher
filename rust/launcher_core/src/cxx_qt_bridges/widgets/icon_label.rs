// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `IconLabel` — mirrors `launcher/ui/widgets/IconLabel.h`.
//! Widget that paints a QIcon of specified size.

use cxx_qt_lib::QSize;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QIcon>);
        type QIcon;

        include!(<QSize>);
        type QSize = cxx_qt_lib::QSize;

        include!(<QPaintEvent>);
        type QPaintEvent;

        include!("launcher/ui/widgets/IconLabel.h");
        type IconLabel;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type IconLabelRust = super::IconLabelRust;

        #[qinvokable]
        #[cxx_name = "sizeHint"]
        fn size_hint(&self) -> QSize;

        #[qinvokable]
        #[cxx_name = "paintEvent"]
        fn paint_event(self: Pin<&mut Self>, event: &QPaintEvent);

        #[qinvokable]
        #[cxx_name = "setIcon"]
        fn set_icon(self: Pin<&mut Self>, icon: &QIcon);
    }
}

#[derive(Default)]
pub struct IconLabelRust {
    icon: Option<ffi::QIcon>,
    size: QSize,
}

impl ffi::IconLabelRust {
    pub fn new(icon: ffi::QIcon, size: QSize) -> Self {
        Self { icon: Some(icon), size }
    }

    pub fn size_hint(&self) -> QSize {
        self.size
    }

    pub fn paint_event(mut self: Pin<&mut Self>, _event: &ffi::QPaintEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_icon(mut self: Pin<&mut Self>, icon: &ffi::QIcon) {
        self.as_mut().icon = Some(icon.clone());
    }
}
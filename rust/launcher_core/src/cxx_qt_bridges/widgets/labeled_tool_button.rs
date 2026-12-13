// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `LabeledToolButton` — mirrors `launcher/ui/widgets/LabeledToolButton.h`.
//! Tool button with a label.

use cxx_qt_lib::{QString, QSize, QIcon};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QToolButton>);
        type QToolButton;

        include!(<QIcon>);
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QSize>);
        type QSize = cxx_qt_lib::QSize;

        include!(<QResizeEvent>);
        type QResizeEvent;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/LabeledToolButton.h");
        type LabeledToolButton;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type LabeledToolButtonRust = super::LabeledToolButtonRust;

        #[qinvokable]
        #[cxx_name = "text"]
        fn text(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "setText"]
        fn set_text(self: Pin<&mut Self>, text: &QString);

        #[qinvokable]
        #[cxx_name = "setIcon"]
        fn set_icon(self: Pin<&mut Self>, icon: &QIcon);

        #[qinvokable]
        #[cxx_name = "sizeHint"]
        fn size_hint(&self) -> QSize;

        #[qinvokable]
        #[cxx_name = "resizeEvent"]
        fn resize_event(self: Pin<&mut Self>, event: &QResizeEvent);
    }
}

#[derive(Default)]
pub struct LabeledToolButtonRust {
    text: String,
    icon: Option<ffi::QIcon>,
}

impl ffi::LabeledToolButtonRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(&self) -> QString {
        self.text.clone().into()
    }

    pub fn set_text(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().text = text.to_string();
    }

    pub fn set_icon(mut self: Pin<&mut Self>, icon: &ffi::QIcon) {
        self.as_mut().icon = Some(icon.clone());
    }

    pub fn size_hint(&self) -> QSize {
        QSize::new(100, 30)
    }

    pub fn resize_event(mut self: Pin<&mut Self>, _event: &ffi::QResizeEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
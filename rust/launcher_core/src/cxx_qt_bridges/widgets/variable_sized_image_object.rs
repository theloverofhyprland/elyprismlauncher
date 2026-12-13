// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VariableSizedImageObject` — mirrors `launcher/ui/widgets/VariableSizedImageObject.h`.
//! Custom text object for dynamically sized images in rich text.

use cxx_qt_lib::{QString, QSizeF, QRectF};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QTextDocument>);
        type QTextDocument;

        include!(<QTextFormat>);
        type QTextFormat;

        include!(<QPainter>);
        type QPainter;

        include!(<QUrl>);
        type QUrl;

        include!(<QImage>);
        type QImage;

        include!(<QSizeF>);
        type QSizeF = cxx_qt_lib::QSizeF;

        include!(<QRectF>);
        type QRectF = cxx_qt_lib::QRectF;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/VariableSizedImageObject.h");
        type VariableSizedImageObject;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type VariableSizedImageObjectRust = super::VariableSizedImageObjectRust;

        #[qinvokable]
        #[cxx_name = "intrinsicSize"]
        fn intrinsic_size(&self, doc: &QTextDocument, pos_in_document: i32, format: &QTextFormat) -> QSizeF;

        #[qinvokable]
        #[cxx_name = "drawObject"]
        fn draw_object(self: Pin<&mut Self>, painter: &QPainter, rect: &QRectF, doc: &QTextDocument, pos_in_document: i32, format: &QTextFormat);

        #[qinvokable]
        #[cxx_name = "setMetaEntry"]
        fn set_meta_entry(self: Pin<&mut Self>, meta_entry: &QString);

        #[qinvokable]
        #[cxx_name = "flush"]
        fn flush(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct VariableSizedImageObjectRust {
    meta_entry: String,
}

impl ffi::VariableSizedImageObjectRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn intrinsic_size(&self, _doc: &ffi::QTextDocument, _pos_in_document: i32, _format: &ffi::QTextFormat) -> QSizeF {
        QSizeF::new(0.0, 0.0)
    }

    pub fn draw_object(mut self: Pin<&mut Self>, _painter: &ffi::QPainter, _rect: &QRectF, _doc: &ffi::QTextDocument, _pos_in_document: i32, _format: &ffi::QTextFormat) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_meta_entry(mut self: Pin<&mut Self>, meta_entry: &QString) {
        self.as_mut().meta_entry = meta_entry.to_string();
    }

    pub fn flush(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
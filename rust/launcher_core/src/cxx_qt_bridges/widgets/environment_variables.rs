// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `EnvironmentVariables` — mirrors `launcher/ui/widgets/EnvironmentVariables.h`.
//! Widget for managing environment variables.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QEvent>);
        type QEvent;

        include!(<QMap<QString, QVariant>>);
        type QMapQStringQVariant;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/EnvironmentVariables.h");
        type EnvironmentVariables;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type EnvironmentVariablesRust = super::EnvironmentVariablesRust;

        #[qinvokable]
        #[cxx_name = "initialize"]
        fn initialize(self: Pin<&mut Self>, instance: bool, override_: bool, value: &QMapQStringQVariant);

        #[qinvokable]
        #[cxx_name = "eventFilter"]
        fn event_filter(self: Pin<&mut Self>, watched: &QObject, event: &QEvent) -> bool;

        #[qinvokable]
        #[cxx_name = "retranslate"]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "override"]
        fn override_(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "value"]
        fn value(&self) -> QMapQStringQVariant;
    }
}

#[derive(Default)]
pub struct EnvironmentVariablesRust {
    instance: bool,
    override_: bool,
    values: Vec<(String, String)>,
}

impl ffi::EnvironmentVariablesRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(mut self: Pin<&mut Self>, instance: bool, override_: bool, _value: &ffi::QMapQStringQVariant) {
        self.as_mut().instance = instance;
        self.as_mut().override_ = override_;
    }

    pub fn event_filter(mut self: Pin<&mut Self>, _watched: &ffi::QObject, _event: &ffi::QEvent) -> bool {
        false
    }

    pub fn retranslate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn override_(&self) -> bool {
        self.override_
    }

    pub fn value(&self) -> ffi::QMapQStringQVariant {
        ffi::QMapQStringQVariant::default()
    }
}
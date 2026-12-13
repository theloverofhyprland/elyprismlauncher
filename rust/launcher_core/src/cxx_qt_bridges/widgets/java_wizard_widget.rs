// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `JavaWizardWidget` — mirrors `launcher/ui/widgets/JavaWizardWidget.h`.
//! Wizard widget for Java configuration.

use cxx_qt_lib::{QString, QIcon};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<BaseVersion>);
        type BaseVersion;

        include!(<QIcon>);
        type QIcon = cxx_qt_lib::QIcon;

        include!(<QTimer>);
        type QTimer;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/JavaWizardWidget.h");
        type JavaWizardWidget;
        type VersionSelectWidget;
        type JavaChecker;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type JavaWizardWidgetRust = super::JavaWizardWidgetRust;

        #[qinvokable]
        #[cxx_name = "refresh"]
        fn refresh(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "initialize"]
        fn initialize(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "validate"]
        fn validate(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "retranslate"]
        fn retranslate(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "permGenEnabled"]
        fn perm_gen_enabled(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "permGenSize"]
        fn perm_gen_size(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "minHeapSize"]
        fn min_heap_size(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "maxHeapSize"]
        fn max_heap_size(&self) -> i32;

        #[qinvokable]
        #[cxx_name = "javaPath"]
        fn java_path(&self) -> QString;

        #[qinvokable]
        #[cxx_name = "autoDetectJava"]
        fn auto_detect_java(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "autoDownloadJava"]
        fn auto_download_java(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "updateThresholds"]
        fn update_thresholds(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "javaVersionSelected"]
        fn java_version_selected(self: Pin<&mut Self>, version: &BaseVersion);
    }
}

#[derive(Default)]
pub struct JavaWizardWidgetRust {
    java_status: i32,
    validation_status: i32,
    perm_gen_enabled: bool,
    perm_gen_size: i32,
    min_heap_size: i32,
    max_heap_size: i32,
    java_path: String,
    auto_detect_java: bool,
    auto_download_java: bool,
}

impl ffi::JavaWizardWidgetRust {
    pub fn new() -> Self {
        Self {
            min_heap_size: 512,
            max_heap_size: 2048,
            ..Default::default()
        }
    }

    pub fn refresh(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn initialize(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn validate(&self) -> i32 {
        2 // AllOK
    }

    pub fn retranslate(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn perm_gen_enabled(&self) -> bool {
        self.perm_gen_enabled
    }

    pub fn perm_gen_size(&self) -> i32 {
        self.perm_gen_size
    }

    pub fn min_heap_size(&self) -> i32 {
        self.min_heap_size
    }

    pub fn max_heap_size(&self) -> i32 {
        self.max_heap_size
    }

    pub fn java_path(&self) -> QString {
        self.java_path.clone().into()
    }

    pub fn auto_detect_java(&self) -> bool {
        self.auto_detect_java
    }

    pub fn auto_download_java(&self) -> bool {
        self.auto_download_java
    }

    pub fn update_thresholds(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn java_version_selected(mut self: Pin<&mut Self>, _version: &ffi::BaseVersion) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
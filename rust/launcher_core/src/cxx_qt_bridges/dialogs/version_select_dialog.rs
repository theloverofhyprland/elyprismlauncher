// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VersionSelectDialog` — mirrors `launcher/ui/dialogs/VersionSelectDialog.h`.
//! Dialog for selecting a Minecraft version.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qlist.h");
        type QList_QString = cxx_qt_lib::QList<QString>;

        include!("launcher/ui/dialogs/VersionSelectDialog.h");
        type VersionSelectDialog;
        type BaseVersionList;
        type BaseVersion_Ptr;
        type VersionProxyModel;
        type VersionSelectWidget;
        type Task;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type VersionSelectDialogRust = super::VersionSelectDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "selectedVersion"]
        fn selected_version(&self) -> Box<BaseVersion_Ptr>;

        #[qinvokable]
        #[cxx_name = "setCurrentVersion"]
        fn set_current_version(self: Pin<&mut Self>, version: &QString);

        #[qinvokable]
        #[cxx_name = "setFuzzyFilter"]
        fn set_fuzzy_filter(self: Pin<&mut Self>, role: i32, filter: &QString);

        #[qinvokable]
        #[cxx_name = "setExactFilter"]
        fn set_exact_filter(self: Pin<&mut Self>, role: i32, filter: &QString);

        #[qinvokable]
        #[cxx_name = "setExactIfPresentFilter"]
        fn set_exact_if_present_filter(self: Pin<&mut Self>, role: i32, filter: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyString"]
        fn set_empty_string(self: Pin<&mut Self>, empty_string: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyErrorString"]
        fn set_empty_error_string(self: Pin<&mut Self>, empty_error_string: &QString);

        #[qinvokable]
        #[cxx_name = "setResizeOn"]
        fn set_resize_on(self: Pin<&mut Self>, column: i32);

        #[qsignal]
        fn onRefreshButtonClicked(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct VersionSelectDialogRust {
    vlist: Option<Box<ffi::BaseVersionList>>,
    title: String,
    current_version: String,
    version_widget: Option<Box<ffi::VersionSelectWidget>>,
    proxy_model: Option<Box<ffi::VersionProxyModel>>,
    refresh_button: Option<Box<ffi::QPushButton>>,
    button_box: Option<Box<ffi::QDialogButtonBox>>,
    resize_on_column: i32,
    load_task: Option<Box<ffi::Task>>,
    cancelable: bool,
}

impl ffi::VersionSelectDialogRust {
    pub fn new(vlist: &ffi::BaseVersionList, title: &QString, cancelable: bool) -> Self {
        Self {
            vlist: Some(Box::new(vlist.clone())),
            title: title.to_string(),
            cancelable,
            ..Default::default()
        }
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        self.as_mut().initialize();
        0
    }

    pub fn selected_version(&self) -> Box<ffi::BaseVersion_Ptr> {
        Box::new(ffi::BaseVersion_Ptr::default())
    }

    pub fn set_current_version(mut self: Pin<&mut Self>, version: &QString) {
        self.as_mut().current_version = version.to_string();
    }

    pub fn set_fuzzy_filter(mut self: Pin<&mut Self>, role: i32, filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_exact_filter(mut self: Pin<&mut Self>, role: i32, filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_exact_if_present_filter(mut self: Pin<&mut Self>, role: i32, filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_string(mut self: Pin<&mut Self>, empty_string: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_error_string(mut self: Pin<&mut Self>, empty_error_string: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_resize_on(mut self: Pin<&mut Self>, column: i32) {
        self.as_mut().resize_on_column = column;
    }

    pub fn on_refresh_button_clicked(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn retranslate(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn select_recommended(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn initialize(&mut self) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `VersionSelectWidget` — mirrors `launcher/ui/widgets/VersionSelectWidget.h`.
//! Widget for selecting Minecraft versions.

use cxx_qt_lib::{QString, QModelIndex};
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

        include!(<QCloseEvent>);
        type QCloseEvent;

        include!(<BaseVersionList>);
        type BaseVersionList;

        include!(<BaseVersion>);
        type BaseVersion;

        include!(<Filter>);
        type Filter;

        include!(<VersionListView>);
        type VersionListView;

        include!(<VersionProxyModel>);
        type VersionProxyModel;

        include!(<Task>);
        type Task;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/VersionSelectWidget.h");
        type VersionSelectWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type VersionSelectWidgetRust = super::VersionSelectWidgetRust;

        #[qinvokable]
        #[cxx_name = "initialize"]
        fn initialize(self: Pin<&mut Self>, vlist: &BaseVersionList, force_load: bool);

        #[qinvokable]
        #[cxx_name = "loadList"]
        fn load_list(self: Pin<&mut Self>, force_reload: bool);

        #[qinvokable]
        #[cxx_name = "hasVersions"]
        fn has_versions(&self) -> bool;

        #[qinvokable]
        #[cxx_name = "selectedVersion"]
        fn selected_version(&self) -> Box<BaseVersion>;

        #[qinvokable]
        #[cxx_name = "selectRecommended"]
        fn select_recommended(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "selectCurrent"]
        fn select_current(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "selectSearch"]
        fn select_search(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "view"]
        fn view(&self) -> Box<VersionListView>;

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
        #[cxx_name = "setFilter"]
        fn set_filter(self: Pin<&mut Self>, role: i32, filter: &Filter);

        #[qinvokable]
        #[cxx_name = "setEmptyString"]
        fn set_empty_string(self: Pin<&mut Self>, empty_string: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyErrorString"]
        fn set_empty_error_string(self: Pin<&mut Self>, empty_error_string: &QString);

        #[qinvokable]
        #[cxx_name = "setEmptyMode"]
        fn set_empty_mode(self: Pin<&mut Self>, mode: i32);

        #[qinvokable]
        #[cxx_name = "setResizeOn"]
        fn set_resize_on(self: Pin<&mut Self>, column: i32);

        #[qinvokable]
        #[cxx_name = "eventFilter"]
        fn event_filter(self: Pin<&mut Self>, watched: &QObject, event: &QEvent) -> bool;

        #[qinvokable]
        #[cxx_name = "closeEvent"]
        fn close_event(self: Pin<&mut Self>, event: &QCloseEvent);

        #[qsignal]
        fn selectedVersionChanged(self: Pin<&mut Self>, version: &BaseVersion);
    }
}

#[derive(Default)]
pub struct VersionSelectWidgetRust {
    current_version: String,
    has_versions: bool,
    resize_on_column: i32,
}

impl ffi::VersionSelectWidgetRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(mut self: Pin<&mut Self>, _vlist: &ffi::BaseVersionList, _force_load: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn load_list(mut self: Pin<&mut Self>, _force_reload: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn has_versions(&self) -> bool {
        self.has_versions
    }

    pub fn selected_version(&self) -> Box<ffi::BaseVersion> {
        Box::new(ffi::BaseVersion::default())
    }

    pub fn select_recommended(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn select_current(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn select_search(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn view(&self) -> Box<ffi::VersionListView> {
        Box::new(ffi::VersionListView::default())
    }

    pub fn set_current_version(mut self: Pin<&mut Self>, version: &QString) {
        self.as_mut().current_version = version.to_string();
    }

    pub fn set_fuzzy_filter(mut self: Pin<&mut Self>, _role: i32, _filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_exact_filter(mut self: Pin<&mut Self>, _role: i32, _filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_exact_if_present_filter(mut self: Pin<&mut Self>, _role: i32, _filter: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_filter(mut self: Pin<&mut Self>, _role: i32, _filter: &ffi::Filter) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_string(mut self: Pin<&mut Self>, _empty_string: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_error_string(mut self: Pin<&mut Self>, _empty_error_string: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_empty_mode(mut self: Pin<&mut Self>, _mode: i32) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_resize_on(mut self: Pin<&mut Self>, column: i32) {
        self.as_mut().resize_on_column = column;
    }

    pub fn event_filter(mut self: Pin<&mut Self>, _watched: &ffi::QObject, _event: &ffi::QEvent) -> bool {
        false
    }

    pub fn close_event(mut self: Pin<&mut Self>, _event: &ffi::QCloseEvent) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn selected_version_changed(mut self: Pin<&mut Self>, _version: &ffi::BaseVersion) {
        // Signal emission handled by cxx-qt
    }
}
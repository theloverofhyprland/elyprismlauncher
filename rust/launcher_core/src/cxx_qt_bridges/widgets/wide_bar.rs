// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `WideBar` — mirrors `launcher/ui/widgets/WideBar.h`.
//! Custom toolbar with visibility management.

use cxx_qt_lib::{QString, QByteArray, QPoint};
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QToolBar>);
        type QToolBar;

        include!(<QAction>);
        type QAction;

        include!(<QMenu>);
        type QMenu;

        include!(<QByteArray>);
        type QByteArray = cxx_qt_lib::QByteArray;

        include!(<QPoint>);
        type QPoint = cxx_qt_lib::QPoint;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/WideBar.h");
        type WideBar;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type WideBarRust = super::WideBarRust;

        #[qinvokable]
        #[cxx_name = "addAction"]
        fn add_action(self: Pin<&mut Self>, action: &QAction);

        #[qinvokable]
        #[cxx_name = "addSeparator"]
        fn add_separator(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "insertSpacer"]
        fn insert_spacer(self: Pin<&mut Self>, action: &QAction);

        #[qinvokable]
        #[cxx_name = "insertSeparator"]
        fn insert_separator(self: Pin<&mut Self>, before: &QAction);

        #[qinvokable]
        #[cxx_name = "insertActionBefore"]
        fn insert_action_before(self: Pin<&mut Self>, before: &QAction, action: &QAction);

        #[qinvokable]
        #[cxx_name = "insertActionAfter"]
        fn insert_action_after(self: Pin<&mut Self>, after: &QAction, action: &QAction);

        #[qinvokable]
        #[cxx_name = "insertWidgetBefore"]
        fn insert_widget_before(self: Pin<&mut Self>, before: &QAction, widget: &QWidget);

        #[qinvokable]
        #[cxx_name = "createContextMenu"]
        fn create_context_menu(self: Pin<&mut Self>, parent: &QWidget, title: &QString) -> Box<QMenu>;

        #[qinvokable]
        #[cxx_name = "showVisibilityMenu"]
        fn show_visibility_menu(self: Pin<&mut Self>, pos: &QPoint);

        #[qinvokable]
        #[cxx_name = "addContextMenuAction"]
        fn add_context_menu_action(self: Pin<&mut Self>, action: &QAction);

        #[qinvokable]
        #[cxx_name = "getVisibilityState"]
        fn get_visibility_state(&self) -> QByteArray;

        #[qinvokable]
        #[cxx_name = "setVisibilityState"]
        fn set_visibility_state(self: Pin<&mut Self>, state: QByteArray);

        #[qinvokable]
        #[cxx_name = "removeAction"]
        fn remove_action(self: Pin<&mut Self>, action: &QAction);
    }
}

#[derive(Default)]
pub struct WideBarRust {
    use_default_action: bool,
    entries: Vec<String>,
    context_menu_actions: Vec<String>,
}

impl ffi::WideBarRust {
    pub fn new(title: &QString) -> Self {
        Self { ..Default::default() }
    }

    pub fn add_action(mut self: Pin<&mut Self>, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn add_separator(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn insert_spacer(mut self: Pin<&mut Self>, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn insert_separator(mut self: Pin<&mut Self>, _before: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn insert_action_before(mut self: Pin<&mut Self>, _before: &ffi::QAction, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn insert_action_after(mut self: Pin<&mut Self>, _after: &ffi::QAction, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn insert_widget_before(mut self: Pin<&mut Self>, _before: &ffi::QAction, _widget: &ffi::QWidget) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn create_context_menu(mut self: Pin<&mut Self>, _parent: &ffi::QWidget, _title: &QString) -> Box<ffi::QMenu> {
        Box::new(ffi::QMenu::default())
    }

    pub fn show_visibility_menu(mut self: Pin<&mut Self>, _pos: &QPoint) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn add_context_menu_action(mut self: Pin<&mut Self>, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn get_visibility_state(&self) -> QByteArray {
        QByteArray::default()
    }

    pub fn set_visibility_state(mut self: Pin<&mut Self>, _state: QByteArray) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn remove_action(mut self: Pin<&mut Self>, _action: &ffi::QAction) {
        // Pure logic deferred to Phase 1/2 crates
    }
}
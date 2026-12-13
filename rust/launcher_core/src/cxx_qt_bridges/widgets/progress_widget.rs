// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProgressWidget` — mirrors `launcher/ui/widgets/ProgressWidget.h`.
//! Widget for displaying task progress.

use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<Task>);
        type Task;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/widgets/ProgressWidget.h");
        type ProgressWidget;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProgressWidgetRust = super::ProgressWidgetRust;

        #[qinvokable]
        #[cxx_name = "hideIfInactive"]
        fn hide_if_inactive(self: Pin<&mut Self>, hide: bool);

        #[qinvokable]
        #[cxx_name = "reset"]
        fn reset(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "progressFormat"]
        fn progress_format(self: Pin<&mut Self>, format: &QString);

        #[qinvokable]
        #[cxx_name = "watch"]
        fn watch(self: Pin<&mut Self>, task: &Task);

        #[qinvokable]
        #[cxx_name = "start"]
        fn start(self: Pin<&mut Self>, task: &Task);

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>, task: &Task) -> bool;

        #[qinvokable]
        #[cxx_name = "show"]
        fn show(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "hide"]
        fn hide(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "handleTaskFinish"]
        fn handle_task_finish(self: Pin<&mut Self>);

        #[qinvokable]
        #[cxx_name = "handleTaskStatus"]
        fn handle_task_status(self: Pin<&mut Self>, status: &QString);

        #[qinvokable]
        #[cxx_name = "handleTaskProgress"]
        fn handle_task_progress(self: Pin<&mut Self>, current: i64, total: i64);

        #[qinvokable]
        #[cxx_name = "taskDestroyed"]
        fn task_destroyed(self: Pin<&mut Self>);
    }
}

#[derive(Default)]
pub struct ProgressWidgetRust {
    hide_if_inactive: bool,
    progress_format: String,
    task: Option<Box<ffi::Task>>,
}

impl ffi::ProgressWidgetRust {
    pub fn new(show_label: bool) -> Self {
        Self { ..Default::default() }
    }

    pub fn hide_if_inactive(mut self: Pin<&mut Self>, hide: bool) {
        self.as_mut().hide_if_inactive = hide;
    }

    pub fn reset(mut self: Pin<&mut Self>) {
        self.as_mut().task = None;
    }

    pub fn progress_format(mut self: Pin<&mut Self>, format: &QString) {
        self.as_mut().progress_format = format.to_string();
    }

    pub fn watch(mut self: Pin<&mut Self>, task: &ffi::Task) {
        self.as_mut().task = Some(Box::new(task.clone()));
    }

    pub fn start(mut self: Pin<&mut Self>, task: &ffi::Task) {
        self.as_mut().task = Some(Box::new(task.clone()));
    }

    pub fn exec(mut self: Pin<&mut Self>, task: &ffi::Task) -> bool {
        self.as_mut().task = Some(Box::new(task.clone()));
        false
    }

    pub fn show(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn hide(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn handle_task_finish(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn handle_task_status(mut self: Pin<&mut Self>, _status: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn handle_task_progress(mut self: Pin<&mut Self>, _current: i64, _total: i64) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn task_destroyed(mut self: Pin<&mut Self>) {
        self.as_mut().task = None;
    }
}
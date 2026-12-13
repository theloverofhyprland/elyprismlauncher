// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `ProgressDialog` — mirrors `launcher/ui/dialogs/ProgressDialog.h`.
//! Dialog for showing progress of long-running tasks.

use std::pin::Pin;
use cxx_qt_lib::{QString, QList};

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(<QObject>);
        type QObject;

        include!(<QWidget>);
        type QWidget;

        include!(<QDialog>);
        type QDialog;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("launcher/ui/dialogs/ProgressDialog.h");
        type ProgressDialog;
        type Task;
        type SequentialTask;
        type TaskStepProgress;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QObject]
        type ProgressDialogRust = super::ProgressDialogRust;

        #[qinvokable]
        #[cxx_name = "exec"]
        fn exec(self: Pin<&mut Self>) -> i32;

        #[qinvokable]
        #[cxx_name = "execWithTask"]
        fn exec_with_task(self: Pin<&mut Self>, task: &Task) -> i32;

        #[qinvokable]
        #[cxx_name = "updateSize"]
        fn update_size(self: Pin<&mut Self>, recenter_parent: bool);

        #[qinvokable]
        #[cxx_name = "setSkipButton"]
        fn set_skip_button(self: Pin<&mut Self>, present: bool, label: &QString);

        #[qinvokable]
        #[cxx_name = "getTask"]
        fn get_task(&self) -> Box<Task>;

        #[qsignal]
        fn onTaskStarted(self: Pin<&mut Self>);

        #[qsignal]
        fn onTaskFailed(self: Pin<&mut Self>, failure: &QString);

        #[qsignal]
        fn onTaskSucceeded(self: Pin<&mut Self>);

        #[qsignal]
        fn changeStatus(self: Pin<&mut Self>, status: &QString);

        #[qsignal]
        fn changeProgress(self: Pin<&mut Self>, current: i64, total: i64);

        #[qsignal]
        fn changeStepProgress(self: Pin<&mut Self>, task_progress: &TaskStepProgress);

        #[qsignal]
        fn skipButtonClicked(self: Pin<&mut Self>, checked: bool);
    }
}

#[derive(Default)]
pub struct ProgressDialogRust {
    task: Option<Box<ffi::Task>>,
    task_connections: Vec<String>,
    is_multi_step: bool,
    skip_button_present: bool,
    skip_button_label: String,
    skip_button_enabled: bool,
}

impl ffi::ProgressDialogRust {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn exec(mut self: Pin<&mut Self>) -> i32 {
        0
    }

    pub fn exec_with_task(mut self: Pin<&mut Self>, task: &ffi::Task) -> i32 {
        self.as_mut().task = Some(Box::new(task.clone()));
        // Pure logic deferred to Phase 1/2 crates
        0
    }

    pub fn update_size(mut self: Pin<&mut Self>, _recenter_parent: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn set_skip_button(mut self: Pin<&mut Self>, present: bool, label: &QString) {
        self.as_mut().skip_button_present = present;
        self.as_mut().skip_button_label = label.to_string();
        self.as_mut().skip_button_enabled = present;
    }

    pub fn get_task(&self) -> Box<ffi::Task> {
        self.task.clone().unwrap_or_default()
    }

    pub fn on_task_started(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_task_failed(mut self: Pin<&mut Self>, failure: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_task_succeeded(mut self: Pin<&mut Self>) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_change_status(mut self: Pin<&mut Self>, status: &QString) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_change_progress(mut self: Pin<&mut Self>, current: i64, total: i64) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_change_step_progress(mut self: Pin<&mut Self>, task_progress: &ffi::TaskStepProgress) {
        // Pure logic deferred to Phase 1/2 crates
    }

    pub fn on_skip_button_clicked(mut self: Pin<&mut Self>, checked: bool) {
        // Pure logic deferred to Phase 1/2 crates
    }

    fn handle_immediate_result(&mut self, _result: &mut i32) -> bool {
        false
    }

    fn add_task_progress(&mut self, _progress: &ffi::TaskStepProgress) {
        // Pure logic deferred to Phase 1/2 crates
    }
}

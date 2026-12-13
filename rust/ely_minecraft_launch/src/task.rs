// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/tasks/Task.h/cpp` and related task classes.
//! Async task framework with progress tracking.

use async_trait::async_trait;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

/// Task state. Mirrors `Task::State`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum TaskState {
    Inactive = 0,
    Running = 1,
    Succeeded = 2,
    Failed = 3,
    AbortedByUser = 4,
}

impl Default for TaskState {
    fn default() -> Self {
        TaskState::Inactive
    }
}

/// Task step state. Mirrors `TaskStepState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum TaskStepState {
    Waiting = 0,
    Running = 1,
    Failed = 2,
    Succeeded = 3,
}

/// Task step progress. Mirrors `TaskStepProgress`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TaskStepProgress {
    pub uid: Uuid,
    pub current: i64,
    pub total: i64,
    pub old_current: i64,
    pub old_total: i64,
    pub status: String,
    pub details: String,
    pub state: TaskStepState,
}

impl TaskStepProgress {
    pub fn new() -> Self {
        Self {
            uid: Uuid::new_v4(),
            current: 0,
            total: -1,
            old_current: 0,
            old_total: -1,
            status: String::new(),
            details: String::new(),
            state: TaskStepState::Waiting,
        }
    }

    pub fn with_uid(uid: Uuid) -> Self {
        let mut s = Self::new();
        s.uid = uid;
        s
    }

    pub fn is_done(&self) -> bool {
        matches!(self.state, TaskStepState::Failed | TaskStepState::Succeeded)
    }

    pub fn update(&mut self, new_current: i64, new_total: i64) {
        self.old_current = self.current;
        self.old_total = self.total;
        self.current = new_current;
        self.total = new_total;
        self.state = TaskStepState::Running;
    }
}

/// Task signals/events.
#[derive(Debug, Clone)]
pub enum TaskEvent {
    Started,
    Progress(i64, i64),
    Succeeded,
    Aborted,
    Failed(String),
    Status(String),
    Details(String),
    Warning(String),
    StepProgress(TaskStepProgress),
    AbortStatusChanged(bool),
    AbortButtonTextChanged(String),
}

/// Base task trait. Mirrors `Task` class.
#[async_trait]
pub trait Task: Send + Sync {
    fn uid(&self) -> Uuid;
    fn state(&self) -> TaskState;
    fn is_running(&self) -> bool;
    fn is_finished(&self) -> bool;
    fn was_successful(&self) -> bool;
    fn is_multi_step(&self) -> bool;
    fn fail_reason(&self) -> String;
    fn warnings(&self) -> Vec<String>;
    fn can_abort(&self) -> bool;
    fn get_status(&self) -> String;
    fn get_details(&self) -> String;
    fn get_progress(&self) -> i64;
    fn get_total_progress(&self) -> i64;
    fn get_step_progress(&self) -> Vec<TaskStepProgress>;

    async fn start(&mut self);
    async fn abort(&mut self) -> bool;
    async fn execute_task(&mut self);

    fn set_abortable(&mut self, can_abort: bool);
    fn set_abort_button_text(&mut self, text: String);

    fn subscribe(&self) -> broadcast::Receiver<TaskEvent>;
}

/// Task base implementation.
pub struct TaskBase {
    uid: Uuid,
    state: Mutex<TaskState>,
    warnings: Mutex<Vec<String>>,
    fail_reason: Mutex<String>,
    status: Mutex<String>,
    details: Mutex<String>,
    progress: Mutex<i64>,
    progress_total: Mutex<i64>,
    can_abort: Mutex<bool>,
    show_debug: bool,
    event_tx: broadcast::Sender<TaskEvent>,
    step_progress: Mutex<HashMap<Uuid, TaskStepProgress>>,
}

impl TaskBase {
    pub fn new(show_debug: bool) -> Self {
        let (tx, _) = broadcast::channel(100);
        Self {
            uid: Uuid::new_v4(),
            state: Mutex::new(TaskState::Inactive),
            warnings: Mutex::new(Vec::new()),
            fail_reason: Mutex::new(String::new()),
            status: Mutex::new(String::new()),
            details: Mutex::new(String::new()),
            progress: Mutex::new(0),
            progress_total: Mutex::new(100),
            can_abort: Mutex::new(false),
            show_debug,
            event_tx: tx,
            step_progress: Mutex::new(HashMap::new()),
        }
    }

    pub fn uid(&self) -> Uuid {
        self.uid
    }

    pub fn state(&self) -> TaskState {
        *self.state.lock()
    }

    pub fn is_running(&self) -> bool {
        matches!(self.state(), TaskState::Running)
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.state(), TaskState::Succeeded | TaskState::Failed | TaskState::AbortedByUser)
    }

    pub fn was_successful(&self) -> bool {
        self.state() == TaskState::Succeeded
    }

    pub fn is_multi_step(&self) -> bool {
        false
    }

    pub fn fail_reason(&self) -> String {
        self.fail_reason.lock().clone()
    }

    pub fn warnings(&self) -> Vec<String> {
        self.warnings.lock().clone()
    }

    pub fn can_abort(&self) -> bool {
        *self.can_abort.lock()
    }

    pub fn get_status(&self) -> String {
        self.status.lock().clone()
    }

    pub fn get_details(&self) -> String {
        self.details.lock().clone()
    }

    pub fn get_progress(&self) -> i64 {
        *self.progress.lock()
    }

    pub fn get_total_progress(&self) -> i64 {
        *self.progress_total.lock()
    }

    pub fn get_step_progress(&self) -> Vec<TaskStepProgress> {
        self.step_progress.lock().values().cloned().collect()
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TaskEvent> {
        self.event_tx.subscribe()
    }

    pub fn set_abortable(&mut self, can_abort: bool) {
        *self.can_abort.lock() = can_abort;
        let _ = self.event_tx.send(TaskEvent::AbortStatusChanged(can_abort));
    }

    pub fn set_abort_button_text(&mut self, text: String) {
        let _ = self.event_tx.send(TaskEvent::AbortButtonTextChanged(text));
    }

    async fn emit_started(&self) {
        let _ = self.event_tx.send(TaskEvent::Started);
    }

    async fn emit_progress(&self, current: i64, total: i64) {
        *self.progress.lock() = current;
        *self.progress_total.lock() = total;
        let _ = self.event_tx.send(TaskEvent::Progress(current, total));
    }

    async fn emit_succeeded(&self) {
        *self.state.lock() = TaskState::Succeeded;
        let _ = self.event_tx.send(TaskEvent::Succeeded);
    }

    async fn emit_aborted(&self) {
        *self.state.lock() = TaskState::AbortedByUser;
        let _ = self.event_tx.send(TaskEvent::Aborted);
    }

    async fn emit_failed(&self, reason: String) {
        *self.state.lock() = TaskState::Failed;
        *self.fail_reason.lock() = reason.clone();
        let _ = self.event_tx.send(TaskEvent::Failed(reason));
    }

    async fn set_status(&self, status: String) {
        *self.status.lock() = status.clone();
        let _ = self.event_tx.send(TaskEvent::Status(status));
    }

    async fn set_details(&self, details: String) {
        *self.details.lock() = details.clone();
        let _ = self.event_tx.send(TaskEvent::Details(details));
    }

    async fn set_progress(&self, current: i64, total: i64) {
        self.emit_progress(current, total).await;
    }

    async fn log_warning(&self, line: String) {
        self.warnings.lock().push(line.clone());
        let _ = self.event_tx.send(TaskEvent::Warning(line));
    }

    async fn propagate_step_progress(&self, progress: TaskStepProgress) {
        self.step_progress.lock().insert(progress.uid, progress.clone());
        let _ = self.event_tx.send(TaskEvent::StepProgress(progress));
    }
}

/// Sequential task - runs tasks one after another. Mirrors `SequentialTask`.
pub struct SequentialTask {
    base: TaskBase,
    tasks: Vec<Box<dyn Task>>,
    current_index: Mutex<usize>,
}

impl SequentialTask {
    pub fn new(tasks: Vec<Box<dyn Task>>) -> Self {
        Self {
            base: TaskBase::new(true),
            tasks,
            current_index: Mutex::new(0),
        }
    }
}

#[async_trait]
impl Task for SequentialTask {
    fn uid(&self) -> Uuid {
        self.base.uid()
    }

    fn state(&self) -> TaskState {
        self.base.state()
    }

    fn is_running(&self) -> bool {
        self.base.is_running()
    }

    fn is_finished(&self) -> bool {
        self.base.is_finished()
    }

    fn was_successful(&self) -> bool {
        self.base.was_successful()
    }

    fn is_multi_step(&self) -> bool {
        true
    }

    fn fail_reason(&self) -> String {
        self.base.fail_reason()
    }

    fn warnings(&self) -> Vec<String> {
        self.base.warnings()
    }

    fn can_abort(&self) -> bool {
        self.base.can_abort()
    }

    fn get_status(&self) -> String {
        self.base.get_status()
    }

    fn get_details(&self) -> String {
        self.base.get_details()
    }

    fn get_progress(&self) -> i64 {
        self.base.get_progress()
    }

    fn get_total_progress(&self) -> i64 {
        self.base.get_total_progress()
    }

    fn get_step_progress(&self) -> Vec<TaskStepProgress> {
        self.base.get_step_progress()
    }

    fn subscribe(&self) -> broadcast::Receiver<TaskEvent> {
        self.base.subscribe()
    }

    fn set_abortable(&mut self, can_abort: bool) {
        self.base.set_abortable(can_abort);
    }

    fn set_abort_button_text(&mut self, text: String) {
        self.base.set_abort_button_text(text);
    }

    async fn start(&mut self) {
        self.base.emit_started().await;
        *self.base.state.lock() = TaskState::Running;

        for (i, task) in self.tasks.iter_mut().enumerate() {
            *self.current_index.lock() = i;
            
            // Propagate from subtask
            let mut rx = task.subscribe();
            let tx = self.base.event_tx.clone();
            
            tokio::spawn(async move {
                while let Ok(event) = rx.recv().await {
                    let _ = tx.send(event);
                }
            });
            
            task.start().await;
            
            if task.was_successful() {
                continue;
            } else {
                self.base.emit_failed(task.fail_reason()).await;
                return;
            }
        }
        
        self.base.emit_succeeded().await;
    }

    async fn abort(&mut self) -> bool {
        if !self.base.can_abort() || !self.base.is_running() {
            return false;
        }
        
        let idx = *self.current_index.lock();
        if idx < self.tasks.len() {
            self.tasks[idx].abort().await;
        }
        
        self.base.emit_aborted().await;
        true
    }

    async fn execute_task(&mut self) {
        self.start().await;
    }
}

/// Concurrent task - runs multiple tasks in parallel. Mirrors `ConcurrentTask`.
pub struct ConcurrentTask {
    base: TaskBase,
    tasks: Vec<Box<dyn Task>>,
    max_concurrent: usize,
    completed: Mutex<usize>,
}

impl ConcurrentTask {
    pub fn new(tasks: Vec<Box<dyn Task>>, max_concurrent: usize) -> Self {
        Self {
            base: TaskBase::new(true),
            tasks,
            max_concurrent,
            completed: Mutex::new(0),
        }
    }
}

#[async_trait]
impl Task for ConcurrentTask {
    fn uid(&self) -> Uuid {
        self.base.uid()
    }

    fn state(&self) -> TaskState {
        self.base.state()
    }

    fn is_running(&self) -> bool {
        self.base.is_running()
    }

    fn is_finished(&self) -> bool {
        self.base.is_finished()
    }

    fn was_successful(&self) -> bool {
        self.base.was_successful()
    }

    fn is_multi_step(&self) -> bool {
        true
    }

    fn fail_reason(&self) -> String {
        self.base.fail_reason()
    }

    fn warnings(&self) -> Vec<String> {
        self.base.warnings()
    }

    fn can_abort(&self) -> bool {
        self.base.can_abort()
    }

    fn get_status(&self) -> String {
        self.base.get_status()
    }

    fn get_details(&self) -> String {
        self.base.get_details()
    }

    fn get_progress(&self) -> i64 {
        self.base.get_progress()
    }

    fn get_total_progress(&self) -> i64 {
        self.base.get_total_progress()
    }

    fn get_step_progress(&self) -> Vec<TaskStepProgress> {
        self.base.get_step_progress()
    }

    fn subscribe(&self) -> broadcast::Receiver<TaskEvent> {
        self.base.subscribe()
    }

    fn set_abortable(&mut self, can_abort: bool) {
        self.base.set_abortable(can_abort);
    }

    fn set_abort_button_text(&mut self, text: String) {
        self.base.set_abort_button_text(text);
    }

    async fn start(&mut self) {
        self.base.emit_started().await;
        *self.base.state.lock() = TaskState::Running;
        
        let semaphore = Arc::new(tokio::sync::Semaphore::new(self.max_concurrent));
        let mut handles = Vec::new();
        
        for mut task in self.tasks {
            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let tx = self.base.event_tx.clone();
            
            let handle = tokio::spawn(async move {
                let _permit = permit;
                let mut rx = task.subscribe();
                
                tokio::spawn(async move {
                    while let Ok(event) = rx.recv().await {
                        let _ = tx.send(event);
                    }
                });
                
                task.start().await;
                task.was_successful()
            });
            
            handles.push(handle);
        }
        
        let mut all_success = true;
        for handle in handles {
            if let Ok(success) = handle.await {
                if !success {
                    all_success = false;
                }
            }
        }
        
        if all_success {
            self.base.emit_succeeded().await;
        } else {
            self.base.emit_failed("One or more concurrent tasks failed".to_string()).await;
        }
    }

    async fn abort(&mut self) -> bool {
        if !self.base.can_abort() || !self.base.is_running() {
            return false;
        }
        
        for task in &mut self.tasks {
            task.abort().await;
        }
        
        self.base.emit_aborted().await;
        true
    }

    async fn execute_task(&mut self) {
        self.start().await;
    }
}
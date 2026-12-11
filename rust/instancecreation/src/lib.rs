// SPDX-License-Identifier: GPL-3.0-only

//! Port of `launcher/InstanceCreationTask.cpp` (control flow of
//! `executeTask`, `abort`, `scheduleToDelete`).
//!
//! The Qt task machinery (signals, `SequentialTask`, `QFile`, dialogs) stays
//! in C++. This crate models the same decisions over two seams:
//! - [`Env`] — the process's side effects (file system, settings, UI ask).
//! - [`Hooks`] — the virtual methods subclasses override
//!   (`updateInstance`, `createInstance`).

/// Mirrors `enum class ShouldDeleteSaves { NotAsked, Yes, No }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShouldDeleteSaves {
    #[default]
    NotAsked,
    Yes,
    No,
}

/// Mirrors the emit* outcomes of `Task`.
#[derive(Debug, Clone, PartialEq)]
pub enum TaskOutcome {
    /// `emitSucceeded()`
    Succeeded,
    /// `emitAborted()` (user aborted during the update stage)
    Aborted,
    /// The bare `return;` after a failed `createInstance()` while aborted —
    /// the C++ emits nothing in this case.
    SilentReturn,
    /// `emitFailed(reason)`
    Failed(String),
    /// The game-files download stage was reached; the returned list holds the
    /// update tasks that the C++ would chain into a `SequentialTask`.
    DownloadStage(Vec<String>),
}

/// Side effects the C++ code performs directly.
pub trait Env {
    /// `QFile::exists(path)`
    fn exists(&self, path: &str) -> bool;
    /// `QFile::remove(path)` — false on failure.
    fn remove(&mut self, path: &str) -> bool;
    /// `APPLICATION->settings()->get("DownloadGameFilesDuringInstanceCreation").toBool()`
    fn download_game_files_during_instance_creation(&self) -> bool;
    /// `askIfShouldDeleteSaves(parent)`
    fn ask_should_delete_saves(&mut self) -> ShouldDeleteSaves;
}

/// The overridable virtual surface of `InstanceCreationTask`.
pub trait Hooks {
    /// `updateInstance()` — update an existing instance; true skips creation.
    fn update_instance(&mut self) -> bool;
    /// `createInstance()` — None mirrors the nullptr failure return.
    fn create_instance(&mut self) -> Option<Instance>;
    /// `m_instance->createUpdateTask()` — the per-instance update tasks the
    /// C++ would chain into a `SequentialTask`.
    fn create_update_tasks(&mut self) -> Vec<String>;
}

/// Marker for `std::unique_ptr<MinecraftInstance>` — the instance itself
/// stays a C++ object; the flow only needs "created or not".
#[derive(Debug, Clone, Copy)]
pub struct Instance;

/// Mirrors `InstanceCreationTask`'s mutable state.
#[derive(Debug, Default)]
pub struct InstanceCreationState {
    m_abort: bool,
    m_override_existing: bool,
    m_files_to_remove: Vec<String>,
    m_should_delete_saves: ShouldDeleteSaves,
    m_error_message: String,
}

impl InstanceCreationState {
    /// Mirrors `void setOverride(bool)` on the base (`InstanceTask`).
    pub fn set_override(&mut self, override_existing: bool) {
        self.m_override_existing = override_existing;
    }

    /// Mirrors `bool shouldOverride() const { return m_override_existing; }`.
    pub fn should_override(&self) -> bool {
        self.m_override_existing
    }

    /// Mirrors `void setError(const QString&)`.
    pub fn set_error(&mut self, message: String) {
        self.m_error_message = message;
    }

    /// Mirrors `QString getError() const`.
    pub fn get_error(&self) -> &str {
        &self.m_error_message
    }

    /// Mirrors `bool abort()`: only abortable while the flag machinery allows
    /// it; the C++ also forwards to the running game-files task, which lives
    /// outside this port.
    pub fn abort(&mut self) -> bool {
        self.m_abort = true;
        true
    }

    /// Mirrors `void scheduleToDelete(QWidget*, const QDir&, const QString&, bool)`.
    ///
    /// The `ask_should_delete_saves` UI callback is part of `env`.
    pub fn schedule_to_delete(&mut self, env: &mut dyn Env, dir: &str, path: &str, check_disabled: bool) {
        if path.is_empty() {
            return;
        }
        if path.starts_with("saves/") && self.m_should_delete_saves == ShouldDeleteSaves::NotAsked {
            self.m_should_delete_saves = env.ask_should_delete_saves();
        }
        if path.starts_with("saves/") && self.m_should_delete_saves == ShouldDeleteSaves::No {
            return;
        }

        self.m_files_to_remove.push(absolute_file_path(dir, path));
        if check_disabled {
            if path.ends_with(".disabled") {
                // Remove it if it was enabled/disabled by the user.
                self.m_files_to_remove.push(absolute_file_path(dir, chopped_9(path)));
            } else {
                self.m_files_to_remove.push(absolute_file_path(dir, &format!("{path}.disabled")));
            }
        }
    }

    /// Mirrors `void InstanceCreationTask::executeTask()`.
    pub fn execute_task(&mut self, env: &mut dyn Env, hooks: &mut dyn Hooks) -> TaskOutcome {
        // setAbortable(true);
        if hooks.update_instance() {
            return TaskOutcome::Succeeded;
        }

        // When the user aborted in the update stage.
        if self.m_abort {
            return TaskOutcome::Aborted;
        }

        if hooks.create_instance().is_none() {
            if self.m_abort {
                return TaskOutcome::SilentReturn;
            }
            if !self.m_error_message.is_empty() {
                return TaskOutcome::Failed(format!(
                    "Error while creating new instance:\n{}",
                    self.m_error_message
                ));
            }
            return TaskOutcome::Failed("Error while creating new instance.".into());
        };

        // Updating an existing instance: remove the scheduled files without
        // letting the user abort mid-way.
        if self.should_override() {
            let mut delete_failed = false;

            for path in &self.m_files_to_remove.clone() {
                if !env.exists(path) {
                    continue;
                }
                if !env.remove(path) {
                    delete_failed = true;
                }
            }

            if delete_failed {
                return TaskOutcome::Failed("Failed to remove old conflicting files.".into());
            }
        }

        if self.m_abort {
            return TaskOutcome::SilentReturn;
        }

        if !env.download_game_files_during_instance_creation() {
            return TaskOutcome::Succeeded;
        }

        // setAbortable(true); setAbortButtonText(tr("Skip"));
        let update_tasks = hooks.create_update_tasks();
        if update_tasks.is_empty() {
            return TaskOutcome::Succeeded;
        }
        // The C++ chains MinecraftLoadAndCheck + updateTasks into a
        // SequentialTask and emits success/failure from its finished signal;
        // that async machinery stays in C++, so the port hands the task list
        // back to the caller.
        TaskOutcome::DownloadStage(update_tasks)
    }
}

/// Mirrors `QDir::absoluteFilePath(path)` for the separator conventions used
/// here (forward slashes; absolute paths are returned unchanged).
fn absolute_file_path(dir: &str, path: &str) -> String {
    if path.starts_with('/') {
        path.to_string()
    } else if dir.is_empty() {
        path.to_string()
    } else {
        format!("{dir}/{path}")
    }
}

/// Mirrors `QString::chopped(9)` — strips the `.disabled` suffix.
fn chopped_9(path: &str) -> &str {
    &path[..path.len().saturating_sub(9)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct TestEnv {
        files: RefCell<Vec<String>>,
        remove_ok: bool,
        download_setting: bool,
        saves_answer: ShouldDeleteSaves,
    }

    impl TestEnv {
        fn new(download_setting: bool) -> Self {
            Self {
                files: RefCell::new(Vec::new()),
                remove_ok: true,
                download_setting,
                saves_answer: ShouldDeleteSaves::Yes,
            }
        }
    }

    impl Env for TestEnv {
        fn exists(&self, path: &str) -> bool {
            self.files.borrow().iter().any(|p| p == path)
        }
        fn remove(&mut self, path: &str) -> bool {
            let mut files = self.files.borrow_mut();
            let before = files.len();
            files.retain(|p| p != path);
            let removed = files.len() < before;
            self.remove_ok && removed
        }
        fn download_game_files_during_instance_creation(&self) -> bool {
            self.download_setting
        }
        fn ask_should_delete_saves(&mut self) -> ShouldDeleteSaves {
            self.saves_answer
        }
    }

    struct CreateOk;
    impl Hooks for CreateOk {
        fn update_instance(&mut self) -> bool {
            false
        }
        fn create_instance(&mut self) -> Option<Instance> {
            Some(Instance)
        }
        fn create_update_tasks(&mut self) -> Vec<String> {
            vec!["assets-index".into(), "libraries".into()]
        }
    }

    struct UpdateOnly;
    impl Hooks for UpdateOnly {
        fn update_instance(&mut self) -> bool {
            true
        }
        fn create_instance(&mut self) -> Option<Instance> {
            None
        }
        fn create_update_tasks(&mut self) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn update_instance_short_circuits() {
        let mut st = InstanceCreationState::default();
        let mut env = TestEnv::new(false);
        assert_eq!(st.execute_task(&mut env, &mut UpdateOnly), TaskOutcome::Succeeded);
    }

    #[test]
    fn fresh_creation_succeeds_without_download() {
        let mut st = InstanceCreationState::default();
        let mut env = TestEnv::new(false);
        assert_eq!(st.execute_task(&mut env, &mut CreateOk), TaskOutcome::Succeeded);
    }

    #[test]
    fn failed_creation_uses_error_message() {
        let mut st = InstanceCreationState::default();
        st.set_error("disk full".into());
        let mut env = TestEnv::new(false);
        let mut hooks = CreateFail;
        assert_eq!(
            st.execute_task(&mut env, &mut hooks),
            TaskOutcome::Failed("Error while creating new instance:\ndisk full".into())
        );
    }

    struct CreateFail;
    impl Hooks for CreateFail {
        fn update_instance(&mut self) -> bool {
            false
        }
        fn create_instance(&mut self) -> Option<Instance> {
            None
        }
        fn create_update_tasks(&mut self) -> Vec<String> {
            Vec::new()
        }
    }

    #[test]
    fn override_removes_scheduled_files() {
        let mut st = InstanceCreationState::default();
        st.set_override(true);
        let mut env = TestEnv::new(false);
        st.schedule_to_delete(&mut env, "/mc", "options.txt", false);
        st.schedule_to_delete(&mut env, "/mc", "mods/jei.disabled", true);
        // scheduled: /mc/options.txt, /mc/mods/jei.disabled and /mc/mods/jei
        assert_eq!(st.m_files_to_remove.len(), 3);

        env.files.borrow_mut().push("/mc/options.txt".into());
        env.files.borrow_mut().push("/mc/mods/jei".into());
        assert_eq!(st.execute_task(&mut env, &mut CreateOk), TaskOutcome::Succeeded);
        assert!(!env.exists("/mc/options.txt"));
        assert!(!env.exists("/mc/mods/jei"));
    }

    #[test]
    fn schedule_to_delete_saves_gated_by_ask() {
        let mut st = InstanceCreationState::default();
        let mut env = TestEnv::new(false);
        env.saves_answer = ShouldDeleteSaves::No;
        st.schedule_to_delete(&mut env, "/mc", "saves/world", false);
        assert!(st.m_files_to_remove.is_empty());
    }

    #[test]
    fn download_stage_hands_back_task_list() {
        let mut st = InstanceCreationState::default();
        let mut env = TestEnv::new(true);
        let mut hooks = CreateOk;
        match st.execute_task(&mut env, &mut hooks) {
            TaskOutcome::DownloadStage(_) => {}
            other => panic!("expected DownloadStage, got {other:?}"),
        }
    }
}

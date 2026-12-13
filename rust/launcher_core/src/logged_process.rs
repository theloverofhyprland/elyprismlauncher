// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `LoggedProcess` from `launcher/LoggedProcess.h/cpp`.
//! Uses `tokio::process` for async process management with line-based logging.

use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::{broadcast, Mutex};

use crate::message_level::MessageLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    NotRunning,
    Starting,
    FailedToStart,
    Running,
    Finished,
    Crashed,
    Aborted,
}

impl Default for ProcessState {
    fn default() -> Self {
        ProcessState::NotRunning
    }
}

#[derive(Debug, Clone)]
pub struct LogLine {
    pub lines: Vec<String>,
    pub level: MessageLevel,
}

type LogSender = broadcast::Sender<LogLine>;
type StateSender = broadcast::Sender<ProcessState>;

/// Async process wrapper with line-based logging.
/// Mirrors `LoggedProcess` but uses tokio instead of QProcess.
pub struct LoggedProcess {
    child: Option<Child>,
    state: Arc<Mutex<ProcessState>>,
    exit_code: Arc<Mutex<Option<i32>>>,
    log_tx: LogSender,
    state_tx: StateSender,
    killed: Arc<Mutex<bool>>,
    aborting: Arc<Mutex<bool>>,
    detachable: bool,
    leftover_stdout: Arc<Mutex<String>>,
    leftover_stderr: Arc<Mutex<String>>,
}

impl LoggedProcess {
    pub fn new() -> Self {
        let (log_tx, _) = broadcast::channel(100);
        let (state_tx, _) = broadcast::channel(100);

        Self {
            child: None,
            state: Arc::new(Mutex::new(ProcessState::NotRunning)),
            exit_code: Arc::new(Mutex::new(None)),
            log_tx,
            state_tx,
            killed: Arc::new(Mutex::new(false)),
            aborting: Arc::new(Mutex::new(false)),
            detachable: false,
            leftover_stdout: Arc::new(Mutex::new(String::new())),
            leftover_stderr: Arc::new(Mutex::new(String::new())),
        }
    }

    pub fn subscribe_logs(&self) -> broadcast::Receiver<LogLine> {
        self.log_tx.subscribe()
    }

    pub fn subscribe_state(&self) -> broadcast::Receiver<ProcessState> {
        self.state_tx.subscribe()
    }

    pub async fn state(&self) -> ProcessState {
        *self.state.lock().await
    }

    pub async fn exit_code(&self) -> Option<i32> {
        *self.exit_code.lock().await
    }

    pub fn set_detachable(&mut self, detachable: bool) {
        self.detachable = detachable;
    }

    /// Start the process with given command and args.
    pub async fn start(&mut self, program: &str, args: &[&str]) -> crate::Result<()> {
        *self.killed.lock().await = false;
        *self.aborting.lock().await = false;
        *self.exit_code.lock().await = None;
        self.change_state(ProcessState::Starting).await;

        let mut cmd = tokio::process::Command::new(program);
        cmd.args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            self.change_state(ProcessState::FailedToStart).await;
            crate::exception::LauncherError::from(format!("Failed to start process: {}", e))
        })?;

        let stdout = child.stdout.take().ok_or_else(|| crate::exception::LauncherError::Other("No stdout".into()))?;
        let stderr = child.stderr.take().ok_or_else(|| crate::exception::LauncherError::Other("No stderr".into()))?;

        let log_tx = self.log_tx.clone();
        let state = self.state.clone();
        let aborting = self.aborting.clone();
        let killed = self.killed.clone();
        let exit_code = self.exit_code.clone();
        let state_tx = self.state_tx.clone();
        let leftover_stdout = self.leftover_stdout.clone();
        let leftover_stderr = self.leftover_stderr.clone();

        // Stdout reader
        let mut stdout_reader = BufReader::new(stdout).lines();
        tokio::spawn(async move {
            while let Ok(Some(line)) = stdout_reader.next_line().await {
                let lines = Self::reprocess_line(line, &leftover_stdout).await;
                if !lines.is_empty() {
                    let _ = log_tx.send(LogLine { lines, level: MessageLevel::StdOut });
                }
            }
        });

        // Stderr reader
        let mut stderr_reader = BufReader::new(stderr).lines();
        tokio::spawn(async move {
            while let Ok(Some(line)) = stderr_reader.next_line().await {
                let lines = Self::reprocess_line(line, &leftover_stderr).await;
                if !lines.is_empty() {
                    let _ = log_tx.send(LogLine { lines, level: MessageLevel::StdErr });
                }
            }
        });

        // Wait for process
        let child_state = state.clone();
        let child_aborting = aborting.clone();
        let child_killed = killed.clone();
        let child_exit_code = exit_code.clone();
        let child_state_tx = state_tx.clone();
        let child_log_tx = log_tx.clone();

        tokio::spawn(async move {
            let result = child.wait().await;
            let mut exit_code_val = 0;
            let mut exit_status_normal = false;

            match result {
                Ok(status) => {
                    exit_code_val = status.code().unwrap_or(-1);
                    exit_status_normal = status.success();
                }
                Err(e) => {
                    exit_code_val = -1;
                    eprintln!("Process wait error: {}", e);
                }
            }

            *child_exit_code.lock().await = Some(exit_code_val);

            let is_aborting = *child_aborting.lock().await;

            if !is_aborting {
                if exit_status_normal {
                    let _ = child_log_tx.send(LogLine {
                        lines: vec![format!("Process exited with code {}.", exit_code_val)],
                        level: MessageLevel::Launcher,
                    });
                    Self::change_state_static(&child_state, &child_state_tx, ProcessState::Finished).await;
                } else {
                    if exit_code_val == -1 {
                        let _ = child_log_tx.send(LogLine {
                            lines: vec!["Process crashed.".to_string()],
                            level: MessageLevel::Launcher,
                        });
                    } else {
                        let _ = child_log_tx.send(LogLine {
                            lines: vec![format!("Process crashed with exitcode {}.", exit_code_val)],
                            level: MessageLevel::Launcher,
                        });
                    }
                    Self::change_state_static(&child_state, &child_state_tx, ProcessState::Crashed).await;
                }
            } else {
                let _ = child_log_tx.send(LogLine {
                    lines: vec!["Process was killed by user.".to_string()],
                    level: MessageLevel::Error,
                });
                Self::change_state_static(&child_state, &child_state_tx, ProcessState::Aborted).await;
            }
        });

        self.child = Some(child);
        self.change_state(ProcessState::Running).await;
        Ok(())
    }

    /// Kill the process (SIGKILL equivalent).
    pub async fn kill(&self) {
        *self.aborting.lock().await = true;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill().await;
        }
    }

    async fn change_state(&self, new_state: ProcessState) {
        let mut state = self.state.lock().await;
        if *state != new_state {
            *state = new_state;
            let _ = self.state_tx.send(new_state);
        }
    }

    async fn change_state_static(
        state: &Arc<Mutex<ProcessState>>,
        tx: &StateSender,
        new_state: ProcessState,
    ) {
        let mut s = state.lock().await;
        if *s != new_state {
            *s = new_state;
            let _ = tx.send(new_state);
        }
    }

    async fn reprocess_line(line: String, leftover: &Arc<Mutex<String>>) -> Vec<String> {
        let mut leftover_guard = leftover.lock().await;
        let mut combined = String::new();
        if !leftover_guard.is_empty() {
            combined.push_str(&leftover_guard);
            leftover_guard.clear();
        }
        combined.push_str(&line);
        combined = combined.replace('\r', "");

        let mut lines: Vec<String> = combined.split('\n').map(|s| s.to_string()).collect();
        *leftover_guard = lines.pop().unwrap_or_default();
        lines
    }
}

impl Default for LoggedProcess {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_process_state_default() {
        let proc = LoggedProcess::new();
        assert_eq!(proc.state().await, ProcessState::NotRunning);
    }

    #[tokio::test]
    async fn test_simple_command() {
        let mut proc = LoggedProcess::new();
        let mut log_rx = proc.subscribe_logs();

        #[cfg(unix)]
        let result = proc.start("echo", &["hello"]).await;
        #[cfg(windows)]
        let result = proc.start("cmd", &["/c", "echo", "hello"]).await;

        assert!(result.is_ok());

        // Wait for process to finish
        let mut state_rx = proc.subscribe_state();
        loop {
            let state = state_rx.recv().await.unwrap();
            if matches!(state, ProcessState::Finished | ProcessState::Crashed | ProcessState::Aborted) {
                break;
            }
        }

        assert_eq!(proc.state().await, ProcessState::Finished);
        assert_eq!(proc.exit_code().await, Some(0));
    }
}
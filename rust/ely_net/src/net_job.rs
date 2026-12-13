// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::NetJob` from `launcher/net/NetJob.h`.
//! Manages a queue of network requests with concurrency control.

use crate::net_request::NetRequest;
use crate::download::Download;
use crate::upload::Upload;
use crate::net_utils::NetworkError;
use crate::mode::Mode;
use std::collections::VecDeque;
use std::sync::Arc;
use parking_lot::Mutex;
use tokio::sync::Semaphore;
use std::future::Future;
use std::pin::Pin;

/// NetJob state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetJobState {
    NotStarted,
    Running,
    Finished,
    Failed,
    Aborted,
}

/// NetJob for managing multiple network requests.
/// Mirrors `Net::NetJob`.
pub struct NetJob {
    name: String,
    client: reqwest::Client,
    max_concurrent: usize,
    semaphore: Arc<Semaphore>,
    actions: Mutex<VecDeque<Box<dyn NetAction>>>,
    failed_actions: Mutex<Vec<FailedAction>>,
    state: Mutex<NetJobState>,
    ask_retry: bool,
    try_count: u32,
}

impl NetJob {
    /// Create a new NetJob.
    /// Mirrors `NetJob::NetJob(QString, QNetworkAccessManager*, int)`.
    pub fn new(name: String, client: reqwest::Client, max_concurrent: isize) -> Self {
        let max_concurrent = if max_concurrent <= 0 {
            4 // Default concurrent limit
        } else {
            max_concurrent as usize
        };
        
        Self {
            name,
            client: client.clone(),
            max_concurrent,
            semaphore: Arc::new(Semaphore::new(max_concurrent)),
            actions: Mutex::new(VecDeque::new()),
            failed_actions: Mutex::new(Vec::new()),
            state: Mutex::new(NetJobState::NotStarted),
            ask_retry: true,
            try_count: 1,
        }
    }

    /// Get number of pending actions.
    pub fn size(&self) -> usize {
        self.actions.lock().len()
    }

    /// Check if job can be aborted.
    pub fn can_abort(&self) -> bool {
        *self.state.lock() == NetJobState::Running
    }

    /// Add a network action.
    /// Mirrors `addNetAction`.
    pub fn add_action(&self, action: Box<dyn NetAction>) -> bool {
        self.actions.lock().push_back(action);
        true
    }

    /// Get failed actions.
    /// Mirrors `getFailedActions`.
    pub fn get_failed_actions(&self) -> Vec<FailedAction> {
        self.failed_actions.lock().clone()
    }

    /// Get failed file URLs.
    /// Mirrors `getFailedFiles`.
    pub fn get_failed_files(&self) -> Vec<String> {
        self.failed_actions.lock().iter().map(|f| f.url.clone()).collect()
    }

    /// Set whether to ask for retry on failure.
    /// Mirrors `setAskRetry`.
    pub fn set_ask_retry(&self, ask_retry: bool) {
        self.ask_retry = ask_retry;
    }

    /// Abort the job.
    /// Mirrors `abort`.
    pub async fn abort(&self) -> bool {
        let mut state = self.state.lock();
        if *state == NetJobState::Running {
            *state = NetJobState::Aborted;
            true
        } else {
            false
        }
    }

    /// Emit failed signal.
    /// Mirrors `emitFailed`.
    pub fn emit_failed(&self, reason: String) {
        let mut state = self.state.lock();
        *state = NetJobState::Failed;
        eprintln!("NetJob {} failed: {}", self.name, reason);
    }

    /// Execute the job (process all actions).
    /// Mirrors `executeNextSubTask` logic.
    pub async fn execute(&self) -> Result<(), NetworkError> {
        *self.state.lock() = NetJobState::Running;
        
        let mut handles = Vec::new();
        
        while let Some(action) = self.actions.lock().pop_front() {
            let permit = self.semaphore.clone().acquire_owned().await.unwrap();
            let action = action;
            let client = self.client.clone();
            let ask_retry = self.ask_retry;
            let failed_actions = self.failed_actions.clone();
            
            let handle = tokio::spawn(async move {
                let _permit = permit; // Hold permit for duration
                
                let result = action.execute(client).await;
                
                if let Err(e) = result {
                    failed_actions.lock().push(FailedAction {
                        url: action.url(),
                        error: e,
                        retry_count: 0,
                    });
                    
                    if ask_retry {
                        // In a real implementation, this would prompt user
                        eprintln!("Action failed: {}", e);
                    }
                }
            });
            
            handles.push(handle);
        }
        
        // Wait for all to complete
        for handle in handles {
            let _ = handle.await;
        }
        
        let failed_count = self.failed_actions.lock().len();
        if failed_count > 0 {
            *self.state.lock() = NetJobState::Failed;
            Err(NetworkError::UnknownNetworkError)
        } else {
            *self.state.lock() = NetJobState::Finished;
            Ok(())
        }
    }

    /// Retry failed actions.
    pub async fn retry_failed(&self) -> Result<(), NetworkError> {
        let failed = self.failed_actions.lock().drain(..).collect::<Vec<_>>();
        for failed_action in failed {
            if failed_action.retry_count < 3 {
                // Re-add action
                self.actions.lock().push_back(failed_action.action);
            }
        }
        self.execute().await
    }
}

/// Trait for network actions that can be executed by NetJob.
pub trait NetAction: Send + Sync {
    fn url(&self) -> String;
    fn execute(&self, client: reqwest::Client) -> Pin<Box<dyn Future<Output = Result<reqwest::Response, NetworkError>> + Send>>;
}

/// Download action for NetJob.
pub struct DownloadAction {
    pub download: Download,
}

impl NetAction for DownloadAction {
    fn url(&self) -> String {
        self.download.url().to_string()
    }

    fn execute(&self, _client: reqwest::Client) -> Pin<Box<dyn Future<Output = Result<reqwest::Response, NetworkError>> + Send>> {
        Box::pin(self.download.execute())
    }
}

/// Upload action for NetJob.
pub struct UploadAction {
    pub upload: Upload,
}

impl NetAction for UploadAction {
    fn url(&self) -> String {
        self.upload.url().to_string()
    }

    fn execute(&self, _client: reqwest::Client) -> Pin<Box<dyn Future<Output = Result<reqwest::Response, NetworkError>> + Send>> {
        Box::pin(self.upload.execute())
    }
}

/// Failed action record.
#[derive(Debug, Clone)]
pub struct FailedAction {
    pub url: String,
    pub error: NetworkError,
    pub retry_count: u32,
    pub action: Box<dyn NetAction>,
}

impl FailedAction {
    pub fn new(url: String, error: NetworkError, action: Box<dyn NetAction>) -> Self {
        Self {
            url,
            error,
            retry_count: 0,
            action,
        }
    }
}
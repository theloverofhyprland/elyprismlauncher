// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `FileSink` from `launcher/net/FileSink.h`.
//! Sink that writes to a file.

use crate::sink::Sink;
use crate::net_request::TaskState;
use crate::net_utils::NetworkError;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Response;
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// File sink for downloading to a file.
pub struct FileSink {
    file: Option<File>,
    path: String,
    temp_path: String,
}

impl FileSink {
    /// Create a new file sink.
    pub fn new(path: String) -> Result<Self, NetworkError> {
        let path_obj = Path::new(&path);
        if let Some(parent) = path_obj.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| NetworkError::UnknownNetworkError)?;
        }
        
        let temp_path = format!("{}.tmp", path);
        let file = File::create(&temp_path)
            .map_err(|_| NetworkError::UnknownNetworkError)?;
        
        Ok(Self {
            file: Some(file),
            path,
            temp_path,
        })
    }
}

#[async_trait]
impl Sink for FileSink {
    async fn init(&mut self, _request: &mut reqwest::Request) -> TaskState {
        TaskState::Running
    }

    async fn write(&mut self, data: &mut Bytes) -> TaskState {
        if let Some(file) = &mut self.file {
            if file.write_all(data).is_err() {
                return TaskState::Failed;
            }
        }
        TaskState::Running
    }

    async fn abort(&mut self) -> TaskState {
        if let Some(file) = self.file.take() {
            drop(file);
            let _ = std::fs::remove_file(&self.temp_path);
        }
        TaskState::Aborted
    }

    async fn finalize(&mut self, _response: &Response) -> TaskState {
        if let Some(mut file) = self.file.take() {
            if file.flush().is_err() {
                return TaskState::Failed;
            }
            drop(file);
            
            // Move temp file to final location
            if std::fs::rename(&self.temp_path, &self.path).is_err() {
                let _ = std::fs::remove_file(&self.temp_path);
                return TaskState::Failed;
            }
        }
        TaskState::Finished
    }

    fn has_local_data(&self) -> bool {
        Path::new(&self.path).exists()
    }

    fn fail_reason(&self) -> Option<String> {
        None
    }

    fn add_validator(&mut self, _validator: Box<dyn crate::validator::Validator>) {
        // Not typically used with file sink
    }

    fn validators_mut(&mut self) -> &mut Vec<Box<dyn crate::validator::Validator>> {
        static mut EMPTY: Vec<Box<dyn crate::validator::Validator>> = Vec::new();
        unsafe { &mut EMPTY }
    }
}
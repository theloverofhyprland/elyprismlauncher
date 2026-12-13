// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use std::fmt;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LauncherError {
    #[error("File system error: {0}")]
    FileSystem(String),

    #[error("Network error: {0}")]
    Network(String),

    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Other: {0}")]
    Other(String),
}

impl From<String> for LauncherError {
    fn from(s: String) -> Self {
        LauncherError::Other(s)
    }
}

impl From<&str> for LauncherError {
    fn from(s: &str) -> Self {
        LauncherError::Other(s.to_string())
    }
}

pub type Result<T> = std::result::Result<T, LauncherError>;
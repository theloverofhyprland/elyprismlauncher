// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `ResourceDownloadTask` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourceDownloadTaskData {
    pub url: String,
    pub destination: PathBuf,
    pub progress: f32,
}
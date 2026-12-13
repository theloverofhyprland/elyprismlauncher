// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `InstanceCopyTask` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceCopyTaskData {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub overwrite: bool,
}
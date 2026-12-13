// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `InstanceImportTask` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceImportTaskData {
    pub source_path: PathBuf,
    pub target_dir: PathBuf,
}
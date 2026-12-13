// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `InstanceDirUpdate` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InstanceDirUpdateData {
    pub instance_dir: PathBuf,
    pub updates: Vec<String>,
}
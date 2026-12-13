// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `DataMigrationTask` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DataMigrationTaskData {
    pub source_version: String,
    pub target_version: String,
    pub migrations: Vec<String>,
}
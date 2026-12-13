// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `RecursiveFileSystemWatcher` - uses notify crate in Phase 3.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecursiveFSWatcherData {
    pub watched_paths: Vec<PathBuf>,
}
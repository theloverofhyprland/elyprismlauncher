// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `FileIgnoreProxy` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileIgnoreProxyData {
    pub patterns: Vec<String>,
}
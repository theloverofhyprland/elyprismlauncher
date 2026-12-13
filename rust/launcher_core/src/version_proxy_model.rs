// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `VersionProxyModel` - Qt proxy model, Phase 3.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VersionProxyModelData {
    pub filter: String,
    pub sort_order: i32,
}
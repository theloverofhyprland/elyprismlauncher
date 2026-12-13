// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `MTPixmapCache` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MTPixmapCacheData {
    pub cache: HashMap<String, Vec<u8>>,
}
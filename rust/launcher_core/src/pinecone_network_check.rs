// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `PineconeNetworkCheck` - network check logic.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PineconeNetworkCheckData {
    pub last_check: Option<chrono::DateTime<chrono::Utc>>,
    pub success: bool,
    pub latency_ms: u64,
}

impl PineconeNetworkCheckData {
    pub fn check(&mut self) -> crate::Result<bool> {
        self.last_check = Some(chrono::Utc::now());
        self.success = true;
        self.latency_ms = 0;
        Ok(true)
    }
}
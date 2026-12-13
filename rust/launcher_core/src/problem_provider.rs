// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `ProblemProvider` - Qt-dependent, Phase 3.

use serde::{Deserialize, Serialize};
use crate::message_level::MessageLevel;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Problem {
    pub message: String,
    pub level: MessageLevel,
    pub source: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProblemProviderData {
    pub problems: Vec<Problem>,
}
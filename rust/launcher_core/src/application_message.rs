// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Port of `ApplicationMessage` from `launcher/ApplicationMessage.h/cpp`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApplicationMessage {
    pub command: String,
    pub args: HashMap<String, String>,
}

impl ApplicationMessage {
    /// Serialize to bytes (JSON). Mirrors `ApplicationMessage::serialize()`.
    pub fn serialize(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// Parse from bytes (JSON). Mirrors `ApplicationMessage::parse()`.
    pub fn parse(data: &[u8]) -> crate::Result<Self> {
        serde_json::from_slice(data).map_err(crate::exception::LauncherError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_parse() {
        let mut msg = ApplicationMessage {
            command: "test".to_string(),
            args: HashMap::new(),
        };
        msg.args.insert("key".to_string(), "value".to_string());

        let bytes = msg.serialize();
        let parsed = ApplicationMessage::parse(&bytes).unwrap();
        assert_eq!(parsed.command, "test");
        assert_eq!(parsed.args.get("key"), Some(&"value".to_string()));
    }
}
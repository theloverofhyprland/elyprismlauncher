// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `QVariantUtils` - Qt variant conversion utilities.

use serde_json::Value;

pub fn qvariant_to_json(_variant: &str) -> Value {
    Value::Null
}

pub fn json_to_qvariant(_value: &Value) -> String {
    String::new()
}
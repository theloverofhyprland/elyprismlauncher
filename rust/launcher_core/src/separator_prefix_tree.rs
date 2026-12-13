// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `SeparatorPrefixTree` - string prefix tree.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeparatorPrefixTreeNode {
    pub children: HashMap<char, SeparatorPrefixTreeNode>,
    pub is_terminal: bool,
    pub value: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SeparatorPrefixTree {
    pub root: SeparatorPrefixTreeNode,
}

impl SeparatorPrefixTree {
    pub fn insert(&mut self, key: &str, value: String) {
        let mut node = &mut self.root;
        for c in key.chars() {
            node = node.children.entry(c).or_default();
        }
        node.is_terminal = true;
        node.value = Some(value);
    }

    pub fn find(&self, key: &str) -> Option<&String> {
        let mut node = &self.root;
        for c in key.chars() {
            node = node.children.get(&c)?;
        }
        if node.is_terminal {
            node.value.as_ref()
        } else {
            None
        }
    }
}
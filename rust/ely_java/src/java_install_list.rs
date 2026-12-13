// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `JavaInstallList` from `launcher/java/JavaInstallList.h`.
//! Manages list of Java installations.

use crate::java_install::JavaInstall;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// List of Java installations. Mirrors `JavaInstallList`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaInstallList {
    pub installs: Vec<JavaInstall>,
    pub by_id: HashMap<String, usize>, // id string -> index
    pub by_path: HashMap<PathBuf, usize>,
}

impl JavaInstallList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, install: JavaInstall) {
        let id_str = install.id.to_string();
        let idx = self.installs.len();
        self.by_id.insert(id_str.clone(), idx);
        self.by_path.insert(install.path.clone(), idx);
        self.installs.push(install);
    }

    pub fn remove(&mut self, index: usize) -> Option<JavaInstall> {
        if index < self.installs.len() {
            let removed = self.installs.remove(index);
            self.rebuild_indices();
            Some(removed)
        } else {
            None
        }
    }

    pub fn get(&self, index: usize) -> Option<&JavaInstall> {
        self.installs.get(index)
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut JavaInstall> {
        self.installs.get_mut(index)
    }

    pub fn find_by_path(&self, path: &PathBuf) -> Option<&JavaInstall> {
        self.by_path.get(path).and_then(|&idx| self.installs.get(idx))
    }

    pub fn find_by_id(&self, id: &str) -> Option<&JavaInstall> {
        self.by_id.get(id).and_then(|&idx| self.installs.get(idx))
    }

    pub fn iter(&self) -> std::slice::Iter<'_, JavaInstall> {
        self.installs.iter()
    }

    pub fn len(&self) -> usize {
        self.installs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.installs.is_empty()
    }

    fn rebuild_indices(&mut self) {
        self.by_id.clear();
        self.by_path.clear();
        for (idx, install) in self.installs.iter().enumerate() {
            self.by_id.insert(install.id.to_string(), idx);
            self.by_path.insert(install.path.clone(), idx);
        }
    }

    pub fn sort(&mut self) {
        self.installs.sort();
        self.rebuild_indices();
    }

    pub fn filter_valid(&self) -> Vec<&JavaInstall> {
        self.installs.iter().filter(|j| j.is_valid()).collect()
    }
}

impl IntoIterator for JavaInstallList {
    type Item = JavaInstall;
    type IntoIter = std::vec::IntoIter<JavaInstall>;

    fn into_iter(self) -> Self::IntoIter {
        self.installs.into_iter()
    }
}
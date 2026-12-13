// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Stub for `WatchLock` - file watching lock mechanism.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WatchLockData {
    pub path: PathBuf,
    pub lock: Arc<Mutex<()>>,
}

impl WatchLockData {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            lock: Arc::new(Mutex::new(())),
        }
    }

    pub fn lock(&self) -> parking_lot::MutexGuard<'_, ()> {
        self.lock.lock()
    }
}
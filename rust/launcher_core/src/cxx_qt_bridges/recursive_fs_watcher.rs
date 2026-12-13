// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge for `RecursiveFileSystemWatcher` — mirrors `launcher/RecursiveFileSystemWatcher.h`.
//! QFileSystemWatcher with recursive directory watching.

use std::pin::Pin;
use cxx_qt_lib::QString;

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!(< QFileSystemWatcher >);
        type QFileSystemWatcher;

        include!(< QObject >);
        type QObject;

        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!(< QStringList >);
        type QStringList = cxx_qt_lib::QStringList;
    }

    unsafe extern "RustQt" {
        #[qobject]
        #[base = QFileSystemWatcher]
        type RecursiveFileSystemWatcher = super::RecursiveFileSystemWatcherRust;

        // Slots / invokables
        #[qinvokable]
        #[cxx_name = "addPathRecursive"]
        fn add_path_recursive(self: Pin<&mut Self>, path: &QString);

        #[qinvokable]
        #[cxx_name = "removePathRecursive"]
        fn remove_path_recursive(self: Pin<&mut Self>, path: &QString);

        #[qinvokable]
        #[cxx_name = "watchedPaths"]
        fn watched_paths(&self) -> QStringList;
    }
}

// Rust implementation
#[derive(Default)]
pub struct RecursiveFileSystemWatcherRust {
    paths: Vec<String>,
}

impl ffi::RecursiveFileSystemWatcher {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_path_recursive(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        if !self.rust().paths.contains(&p) {
            self.as_mut().rust_mut().paths.push(p.clone());
            // Add to QFileSystemWatcher recursively
        }
    }

    pub fn remove_path_recursive(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        self.as_mut().rust_mut().paths.retain(|x| x != &p);
        // Remove from QFileSystemWatcher
    }

    pub fn watched_paths(&self) -> cxx_qt_lib::QStringList {
        let mut list = cxx_qt_lib::QStringList::default();
        for p in &self.rust().paths {
            list.append(&p.into());
        }
        list
    }
}
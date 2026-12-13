// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! cxx-qt bridge modules for Qt-dependent classes in `launcher/`.
//! These provide QObject/Qt model bridges for C++ integration.

pub mod base_instance;
pub mod instance_list;
pub mod instance_task;
pub mod launch_controller;
pub mod logged_process;
pub mod resource_download_task;
pub mod version_proxy_model;
pub mod recursive_fs_watcher;
pub mod application;
pub mod desktop_services;
pub mod dialogs;
pub mod pages;
pub mod widgets;
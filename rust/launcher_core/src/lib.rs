// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/` core logic.
//!
//! - Phase 1: Pure Rust logic (no Qt) - in root modules
//! - Phase 3: cxx-qt bridges for Qt-dependent classes - in `cxx_qt_bridges`

pub mod application_message;
pub mod base_instance;
pub mod base_version;
pub mod base_version_list;
pub mod commandline;
pub mod data_migration_task;
pub mod desktop_services;
pub mod exception;
pub mod fast_file_icon_provider;
pub mod file_ignore_proxy;
pub mod file_system;
pub mod filter;
pub mod gzip;
pub mod hardware_info;
pub mod instance_copy_task;
pub mod instance_dir_update;
pub mod instance_import_task;
pub mod instance_list;
pub mod instance_page_provider;
pub mod instance_task;
pub mod java_common;
pub mod launch_controller;
pub mod launch_mode;
pub mod library_utils;
pub mod logged_process;
pub mod markdown;
pub mod mc_zip;
pub mod message_level;
pub mod mmc_time;
pub mod mt_pixmap_cache;
pub mod null_instance;
pub mod pinecone_network_check;
pub mod problem_provider;
pub mod psave_file;
pub mod qobject_ptr;
pub mod qvariant_utils;
pub mod recursive_fs_watcher;
pub mod resource_download_task;
pub mod runtime_context;
pub mod separator_prefix_tree;
pub mod string_utils;
pub mod sys_info;
pub mod usable;
pub mod version;
pub mod version_proxy_model;
pub mod watch_lock;

// Phase 3: cxx-qt bridges for Qt-dependent classes
pub mod cxx_qt_bridges;

// Re-exports
pub use application_message::*;
pub use base_instance::*;
pub use base_version::*;
pub use base_version_list::*;
pub use commandline::*;
pub use data_migration_task::*;
pub use desktop_services::*;
pub use exception::*;
pub use fast_file_icon_provider::*;
pub use file_ignore_proxy::*;
pub use file_system::*;
pub use filter::*;
pub use gzip::*;
pub use hardware_info::*;
pub use instance_copy_task::*;
pub use instance_dir_update::*;
pub use instance_import_task::*;
pub use instance_list::*;
pub use instance_page_provider::*;
pub use instance_task::*;
pub use java_common::*;
pub use launch_controller::*;
pub use launch_mode::*;
pub use library_utils::*;
pub use logged_process::*;
pub use markdown::*;
pub use mc_zip::*;
pub use message_level::*;
pub use mmc_time::*;
pub use mt_pixmap_cache::*;
pub use null_instance::*;
pub use pinecone_network_check::*;
pub use problem_provider::*;
pub use psave_file::*;
pub use qobject_ptr::*;
pub use qvariant_utils::*;
pub use recursive_fs_watcher::*;
pub use resource_download_task::*;
pub use runtime_context::*;
pub use separator_prefix_tree::*;
pub use string_utils::*;
pub use sys_info::*;
pub use usable::*;
pub use version::*;
pub use version_proxy_model::*;
pub use watch_lock::*;

// Re-exports
pub use application_message::*;
pub use base_instance::*;
pub use base_version::*;
pub use base_version_list::*;
pub use commandline::*;
pub use data_migration_task::*;
pub use desktop_services::*;
pub use exception::*;
pub use fast_file_icon_provider::*;
pub use file_ignore_proxy::*;
pub use file_system::*;
pub use filter::*;
pub use gzip::*;
pub use hardware_info::*;
pub use instance_copy_task::*;
pub use instance_dir_update::*;
pub use instance_import_task::*;
pub use instance_list::*;
pub use instance_page_provider::*;
pub use instance_task::*;
pub use java_common::*;
pub use launch_controller::*;
pub use launch_mode::*;
pub use library_utils::*;
pub use logged_process::*;
pub use markdown::*;
pub use mc_zip::*;
pub use message_level::*;
pub use mmc_time::*;
pub use mt_pixmap_cache::*;
pub use null_instance::*;
pub use pinecone_network_check::*;
pub use problem_provider::*;
pub use psave_file::*;
pub use qobject_ptr::*;
pub use qvariant_utils::*;
pub use recursive_fs_watcher::*;
pub use resource_download_task::*;
pub use runtime_context::*;
pub use separator_prefix_tree::*;
pub use string_utils::*;
pub use sys_info::*;
pub use usable::*;
pub use version::*;
pub use version_proxy_model::*;
pub use watch_lock::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_launch_mode() {
        assert_eq!(LaunchMode::default(), LaunchMode::Offline);
    }

    #[test]
    fn test_message_level() {
        assert_eq!(MessageLevel::default(), MessageLevel::Info);
    }
}
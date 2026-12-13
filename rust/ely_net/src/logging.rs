// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors logging categories from `launcher/net/Logging.h`.
//! Uses `tracing` for structured logging.

use tracing::{debug, error, info, trace, warn};

/// Logging category names. Mirrors `Q_DECLARE_LOGGING_CATEGORY`.
pub mod category {
    pub const TASK_NET: &str = "task_net";
    pub const TASK_DOWNLOAD: &str = "task_download";
    pub const TASK_UPLOAD: &str = "task_upload";
    pub const TASK_MC_SKINS: &str = "task_mc_skins";
    pub const TASK_META_CACHE: &str = "task_meta_cache";
    pub const TASK_HTTP_META_CACHE: &str = "task_http_meta_cache";
}

/// Macros for logging with categories.
#[macro_export]
macro_rules! net_debug {
    ($($arg:tt)*) => {
        tracing::debug!(target: crate::logging::category::TASK_NET, $($arg)*)
    };
}

#[macro_export]
macro_rules! net_info {
    ($($arg:tt)*) => {
        tracing::info!(target: crate::logging::category::TASK_NET, $($arg)*)
    };
}

#[macro_export]
macro_rules! net_warn {
    ($($arg:tt)*) => {
        tracing::warn!(target: crate::logging::category::TASK_NET, $($arg)*)
    };
}

#[macro_export]
macro_rules! net_error {
    ($($arg:tt)*) => {
        tracing::error!(target: crate::logging::category::TASK_NET, $($arg)*)
    };
}

#[macro_export]
macro_rules! download_debug {
    ($($arg:tt)*) => {
        tracing::debug!(target: crate::logging::category::TASK_DOWNLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! download_info {
    ($($arg:tt)*) => {
        tracing::info!(target: crate::logging::category::TASK_DOWNLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! download_warn {
    ($($arg:tt)*) => {
        tracing::warn!(target: crate::logging::category::TASK_DOWNLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! download_error {
    ($($arg:tt)*) => {
        tracing::error!(target: crate::logging::category::TASK_DOWNLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! upload_debug {
    ($($arg:tt)*) => {
        tracing::debug!(target: crate::logging::category::TASK_UPLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! upload_info {
    ($($arg:tt)*) => {
        tracing::info!(target: crate::logging::category::TASK_UPLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! upload_warn {
    ($($arg:tt)*) => {
        tracing::warn!(target: crate::logging::category::TASK_UPLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! upload_error {
    ($($arg:tt)*) => {
        tracing::error!(target: crate::logging::category::TASK_UPLOAD, $($arg)*)
    };
}

#[macro_export]
macro_rules! meta_cache_debug {
    ($($arg:tt)*) => {
        tracing::debug!(target: crate::logging::category::TASK_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! meta_cache_info {
    ($($arg:tt)*) => {
        tracing::info!(target: crate::logging::category::TASK_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! meta_cache_warn {
    ($($arg:tt)*) => {
        tracing::warn!(target: crate::logging::category::TASK_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! meta_cache_error {
    ($($arg:tt)*) => {
        tracing::error!(target: crate::logging::category::TASK_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! http_meta_cache_debug {
    ($($arg:tt)*) => {
        tracing::debug!(target: crate::logging::category::TASK_HTTP_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! http_meta_cache_info {
    ($($arg:tt)*) => {
        tracing::info!(target: crate::logging::category::TASK_HTTP_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! http_meta_cache_warn {
    ($($arg:tt)*) => {
        tracing::warn!(target: crate::logging::category::TASK_HTTP_META_CACHE, $($arg)*)
    };
}

#[macro_export]
macro_rules! http_meta_cache_error {
    ($($arg:tt)*) => {
        tracing::error!(target: crate::logging::category::TASK_HTTP_META_CACHE, $($arg)*)
    };
}
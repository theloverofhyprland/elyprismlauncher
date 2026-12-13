// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::Download` from `launcher/net/Download.h`.
//! HTTP GET request with various sink options.

use crate::net_request::{NetRequest, NetRequestData, ByteArraySink, NetRequestOption, TaskState};
use crate::sink::Sink;
use crate::file_sink::FileSink;
use crate::net_utils::NetworkError;
use crate::http_meta_cache::{MetaEntry, MetaCache};
use std::sync::Arc;
use parking_lot::Mutex;
use url::Url;

/// Download request. Mirrors `Net::Download`.
pub struct Download {
    base: NetRequest,
}

impl Download {
    /// Create a new download to a byte array.
    /// Mirrors `Download::makeByteArray`.
    pub fn make_byte_array(url: Url, options: u32) -> (Self, Arc<Mutex<Vec<u8>>>) {
        let (sink, data) = ByteArraySink::new();
        let mut base = NetRequest::new(url);
        base.enable_auto_retry(options & NetRequestOption::AutoRetry as u32 != 0);
        base.base.data.lock().sink = Some(Box::new(sink));
        (Self { base }, data)
    }

    /// Create a new download to a file.
    /// Mirrors `Download::makeFile`.
    pub fn make_file(url: Url, path: String, options: u32) -> Result<Self, NetworkError> {
        let sink = FileSink::new(path)?;
        let mut base = NetRequest::new(url);
        base.enable_auto_retry(options & NetRequestOption::AutoRetry as u32 != 0);
        base.base.data.lock().sink = Some(Box::new(sink));
        Ok(Self { base })
    }

    /// Create a cached download (requires meta cache).
    /// Mirrors `Download::makeCached`.
    #[cfg(feature = "meta_cache")]
    pub fn make_cached(url: Url, entry: Arc<MetaEntry>, options: u32, cache: &MetaCache) -> Result<Self, NetworkError> {
        // Implementation would use cache
        Self::make_file(url, entry.path().to_string(), options)
    }

    /// Execute the download.
    pub async fn execute(&self) -> Result<reqwest::Response, NetworkError> {
        self.base.execute().await
    }

    /// Get the URL.
    pub fn url(&self) -> Url {
        self.base.url()
    }

    /// Get error.
    pub fn error(&self) -> NetworkError {
        self.base.error()
    }

    pub fn error_string(&self) -> String {
        self.base.error_string()
    }

    pub fn reply_status_code(&self) -> Option<u16> {
        self.base.reply_status_code()
    }

    pub fn was_successful(&self) -> bool {
        self.base.was_successful()
    }
}

/// Sink for downloading to a byte array (re-export).
pub use crate::net_request::ByteArraySink;
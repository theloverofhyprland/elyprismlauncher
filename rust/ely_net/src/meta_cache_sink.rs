// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `MetaCacheSink` from `launcher/net/MetaCacheSink.h`.
//! Sink that integrates with HttpMetaCache for conditional caching.

use crate::sink::Sink;
use crate::http_meta_cache::{HttpMetaCache, MetaEntry, MetaEntryPtr};
use crate::net_request::TaskState;
use crate::net_utils::NetworkError;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Response;
use std::path::Path;

/// Sink that writes to file and updates HttpMetaCache.
/// Mirrors `Net::MetaCacheSink`.
pub struct MetaCacheSink {
    cache: Arc<HttpMetaCache>,
    entry: MetaEntryPtr,
    file_sink: crate::file_sink::FileSink,
}

impl MetaCacheSink {
    /// Create a new meta cache sink.
    pub fn new(cache: Arc<HttpMetaCache>, entry: MetaEntryPtr) -> Result<Self, NetworkError> {
        let path = entry.full_path().to_string_lossy().to_string();
        let file_sink = crate::file_sink::FileSink::new(path)?;
        Ok(Self {
            cache,
            entry,
            file_sink,
        })
    }
}

#[async_trait]
impl Sink for MetaCacheSink {
    async fn init(&mut self, request: &mut reqwest::Request) -> TaskState {
        // Add conditional headers if we have cached metadata
        if !self.entry.etag.is_empty() {
            request.headers_mut().insert(
                reqwest::header::IF_NONE_MATCH,
                reqwest::header::HeaderValue::from_str(&self.entry.etag).unwrap(),
            );
        }
        if !self.entry.remote_changed_timestamp.is_empty() {
            request.headers_mut().insert(
                reqwest::header::IF_MODIFIED_SINCE,
                reqwest::header::HeaderValue::from_str(&self.entry.remote_changed_timestamp).unwrap(),
            );
        }
        self.file_sink.init(request).await
    }

    async fn write(&mut self, data: &mut Bytes) -> TaskState {
        self.file_sink.write(data).await
    }

    async fn abort(&mut self) -> TaskState {
        self.file_sink.abort().await
    }

    async fn finalize(&mut self, response: &Response) -> TaskState {
        let state = self.file_sink.finalize(response).await;
        
        // If 304 Not Modified, file wasn't downloaded but we should update metadata
        if response.status() == reqwest::StatusCode::NOT_MODIFIED {
            self.entry.set_stale(false);
            self.cache.update_entry(&self.entry);
            return TaskState::Finished;
        }
        
        // Update metadata from response
        if let Some(etag) = response.headers().get(reqwest::header::ETAG) {
            self.entry.etag = etag.to_str().unwrap_or_default().to_string();
        }
        if let Some(last_modified) = response.headers().get(reqwest::header::LAST_MODIFIED) {
            self.entry.remote_changed_timestamp = last_modified.to_str().unwrap_or_default().to_string();
        }
        if let Some(cache_control) = response.headers().get(reqwest::header::CACHE_CONTROL) {
            // Parse max-age
            if let Ok(val) = cache_control.to_str() {
                for part in val.split(',') {
                    let part = part.trim();
                    if part.starts_with("max-age=") {
                        if let Ok(age) = part[8..].parse::<i64>() {
                            self.entry.max_age = age;
                            self.entry.current_age = 0;
                        }
                    }
                }
            }
        }
        
        // Update local timestamp
        self.entry.local_changed_timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as i64;
        
        self.entry.set_stale(false);
        self.cache.update_entry(&self.entry);
        
        state
    }

    fn has_local_data(&self) -> bool {
        self.file_sink.has_local_data()
    }

    fn fail_reason(&self) -> Option<String> {
        self.file_sink.fail_reason()
    }

    fn add_validator(&mut self, validator: Box<dyn crate::validator::Validator>) {
        self.file_sink.add_validator(validator)
    }

    fn validators_mut(&mut self) -> &mut Vec<Box<dyn crate::validator::Validator>> {
        self.file_sink.validators_mut()
    }
}
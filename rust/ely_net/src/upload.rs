// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::Upload` from `launcher/net/Upload.h`.
//! HTTP POST/PUT request with body.

use crate::net_request::{NetRequest, NetRequestOption, TaskState};
use crate::sink::Sink;
use crate::byte_array_sink::ByteArraySink;
use crate::net_utils::NetworkError;
use bytes::Bytes;
use reqwest::Method;
use url::Url;
use parking_lot::Mutex;

/// Upload request. Mirrors `Net::Upload`.
pub struct Upload {
    base: NetRequest,
    post_data: Bytes,
}

impl Upload {
    /// Create a new upload to a byte array.
    /// Mirrors `Upload::makeByteArray`.
    pub fn make_byte_array(url: Url, post_data: Bytes) -> (Self, Arc<Mutex<Vec<u8>>>) {
        let (sink, data) = ByteArraySink::new();
        let mut base = NetRequest::new(url);
        base.base.data.lock().sink = Some(Box::new(sink));
        base.base.data.lock().validators.clear(); // Upload typically doesn't need validators
        
        let upload = Self {
            base,
            post_data,
        };
        
        // Set method to POST
        upload.base.base.client = reqwest::Client::new(); // Would need custom client with POST
        
        (upload, data)
    }

    /// Execute the upload.
    pub async fn execute(&self) -> Result<reqwest::Response, NetworkError> {
        // Override to use POST method
        let mut data = self.base.base.data.lock();
        let mut request = reqwest::Request::new(Method::POST, data.url.clone());
        request.body_mut().replace(self.post_data.clone());
        
        // Apply header proxies
        for proxy in &data.header_proxies {
            proxy.write_headers(&mut request).await;
        }
        
        drop(data);
        self.base.execute_with_retry(request).await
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
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::HeaderProxy` from `launcher/net/HeaderProxy.h`.
//! Interface for adding headers to HTTP requests.

use async_trait::async_trait;
use reqwest::Request;
use std::collections::HashMap;

/// Header pair. Mirrors `Net::HeaderPair`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HeaderPair {
    pub header_name: String,
    pub header_value: String,
}

/// Header proxy trait. Mirrors `Net::HeaderProxy`.
#[async_trait]
pub trait HeaderProxy: Send + Sync {
    /// Get headers for a request.
    async fn headers(&self, request: &Request) -> Vec<HeaderPair>;

    /// Write headers to request.
    async fn write_headers(&self, request: &mut Request) {
        let headers = self.headers(request).await;
        for header in headers {
            request.headers_mut().insert(
                reqwest::header::HeaderName::from_bytes(header.header_name.as_bytes()).unwrap(),
                reqwest::header::HeaderValue::from_str(&header.header_value).unwrap(),
            );
        }
    }
}

/// Raw header proxy - adds fixed headers. Mirrors `RawHeaderProxy`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RawHeaderProxy {
    pub headers: Vec<HeaderPair>,
}

impl RawHeaderProxy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push(HeaderPair {
            header_name: name.into(),
            header_value: value.into(),
        });
        self
    }
}

#[async_trait]
impl HeaderProxy for RawHeaderProxy {
    async fn headers(&self, _request: &Request) -> Vec<HeaderPair> {
        self.headers.clone()
    }
}

/// API header proxy for mod platform APIs. Mirrors `ApiHeaderProxy`.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ApiHeaderProxy {
    pub base_headers: Vec<HeaderPair>,
    pub auth_token: Option<String>,
}

impl ApiHeaderProxy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_auth_token(mut self, token: String) -> Self {
        self.auth_token = Some(token);
        self
    }
}

#[async_trait]
impl HeaderProxy for ApiHeaderProxy {
    async fn headers(&self, _request: &Request) -> Vec<HeaderPair> {
        let mut headers = self.base_headers.clone();
        if let Some(token) = &self.auth_token {
            headers.push(HeaderPair {
                header_name: "Authorization".to_string(),
                header_value: format!("Bearer {}", token),
            });
        }
        headers
    }
}

/// Header proxy that adds user agent.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct UserAgentHeaderProxy {
    pub user_agent: String,
}

impl UserAgentHeaderProxy {
    pub fn new(user_agent: String) -> Self {
        Self { user_agent }
    }
}

#[async_trait]
impl HeaderProxy for UserAgentHeaderProxy {
    async fn headers(&self, _request: &Request) -> Vec<HeaderPair> {
        vec![HeaderPair {
            header_name: "User-Agent".to_string(),
            header_value: self.user_agent.clone(),
        }]
    }
}
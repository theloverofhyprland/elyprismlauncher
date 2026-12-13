// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::NetRequest` from `launcher/net/NetRequest.h`.
//! Base class for HTTP requests with sink, validators, header proxies.

use crate::header_proxy::HeaderProxy;
use crate::sink::Sink;
use crate::validator::Validator;
use crate::net_utils::NetworkError;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::{Request, Response, Client};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use url::Url;
use parking_lot::Mutex;
use std::sync::Arc;

/// Task state. Mirrors `Task::State`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum TaskState {
    NotStarted = 0,
    Running = 1,
    Finished = 2,
    Failed = 3,
    Aborted = 4,
}

impl Default for TaskState {
    fn default() -> Self {
        TaskState::NotStarted
    }
}

/// NetRequest options. Mirrors `Net::NetRequest::Option`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u32)]
pub enum NetRequestOption {
    NoOptions = 0,
    AcceptLocalFiles = 1,
    MakeEternal = 2,
    AutoRetry = 4,
}

impl NetRequestOption {
    pub fn bits(self) -> u32 {
        self as u32
    }
}

impl std::ops::BitOr for NetRequestOption {
    type Output = u32;
    fn bitor(self, rhs: Self) -> u32 {
        self.bits() | rhs.bits()
    }
}

impl std::ops::BitOrAssign for u32 {
    fn bitor_assign(&mut self, rhs: NetRequestOption) {
        *self |= rhs.bits();
    }
}

/// NetRequest core data (without QObject).
pub struct NetRequestData {
    pub url: Url,
    pub options: u32,
    pub sink: Option<Box<dyn Sink>>,
    pub header_proxies: Vec<Box<dyn HeaderProxy>>,
    pub validators: Vec<Box<dyn Validator>>,
    pub retry_count: u32,
    pub max_retries: u32,
    pub auto_retry: bool,
    pub last_progress_time: Option<Instant>,
    pub last_progress_bytes: u64,
    pub error: NetworkError,
    pub error_string: String,
    pub error_response: Vec<u8>,
    pub reply_status_code: Option<u16>,
}

impl NetRequestData {
    pub fn new(url: Url) -> Self {
        Self {
            url,
            options: 0,
            sink: None,
            header_proxies: Vec::new(),
            validators: Vec::new(),
            retry_count: 0,
            max_retries: 3,
            auto_retry: false,
            last_progress_time: None,
            last_progress_bytes: 0,
            error: NetworkError::NoError,
            error_string: String::new(),
            error_response: Vec::new(),
            reply_status_code: None,
        }
    }

    pub fn set_sink(&mut self, sink: Box<dyn Sink>) {
        self.sink = Some(sink);
    }

    pub fn add_header_proxy(&mut self, proxy: Box<dyn HeaderProxy>) {
        self.header_proxies.push(proxy);
    }

    pub fn add_validator(&mut self, validator: Box<dyn Validator>) {
        self.validators.push(validator);
    }

    pub fn enable_auto_retry(&mut self, enable: bool) {
        self.auto_retry = enable;
        if enable {
            self.options |= NetRequestOption::AutoRetry as u32;
        } else {
            self.options &= !(NetRequestOption::AutoRetry as u32);
        }
    }

    pub fn has_option(&self, option: NetRequestOption) -> bool {
        self.options & option as u32 != 0
    }
}

/// Async HTTP request executor.
pub struct NetRequest {
    data: Mutex<NetRequestData>,
    client: Client,
}

impl NetRequest {
    pub fn new(url: Url) -> Self {
        Self {
            data: Mutex::new(NetRequestData::new(url)),
            client: Client::new(),
        }
    }

    pub fn with_client(url: Url, client: Client) -> Self {
        Self {
            data: Mutex::new(NetRequestData::new(url)),
            client,
        }
    }

    pub fn url(&self) -> Url {
        self.data.lock().url.clone()
    }

    pub fn set_url(&self, url: Url) {
        self.data.lock().url = url;
    }

    pub fn add_header_proxy(&self, proxy: Box<dyn HeaderProxy>) {
        self.data.lock().add_header_proxy(proxy);
    }

    pub fn add_validator(&self, validator: Box<dyn Validator>) {
        self.data.lock().validators.push(validator);
    }

    pub fn set_sink(&self, sink: Box<dyn Sink>) {
        self.data.lock().set_sink(sink);
    }

    pub fn enable_auto_retry(&self, enable: bool) {
        self.data.lock().enable_auto_retry(enable);
    }

    pub fn error(&self) -> NetworkError {
        self.data.lock().error
    }

    pub fn error_string(&self) -> String {
        self.data.lock().error_string.clone()
    }

    pub fn reply_status_code(&self) -> Option<u16> {
        self.data.lock().reply_status_code
    }

    pub fn was_successful(&self) -> bool {
        let data = self.data.lock();
        data.error == NetworkError::NoError && data.reply_status_code.map(|c| c < 400).unwrap_or(false)
    }

    /// Execute the request.
    pub async fn execute(&self) -> Result<Response, NetworkError> {
        let mut data = self.data.lock();
        
        // Build request
        let mut request = Request::new(reqwest::Method::GET, data.url.clone());
        
        // Apply header proxies
        for proxy in &data.header_proxies {
            proxy.write_headers(&mut request).await;
        }
        
        // Initialize sink
        if let Some(sink) = &mut data.sink {
            let state = sink.init(&mut request).await;
            if state != TaskState::Running {
                return Err(NetworkError::UnknownNetworkError);
            }
        }
        
        // Initialize validators
        for validator in &data.validators {
            if !validator.init(&mut request).await {
                return Err(NetworkError::UnknownNetworkError);
            }
        }
        
        drop(data);
        
        // Execute with retry logic
        self.execute_with_retry(request).await
    }
    
    async fn execute_with_retry(&self, mut request: Request) -> Result<Response, NetworkError> {
        loop {
            let mut data = self.data.lock();
            data.last_progress_time = Some(Instant::now());
            data.last_progress_bytes = 0;
            drop(data);
            
            let response = self.client.execute(request.try_clone().unwrap()).await;
            
            match response {
                Ok(resp) => {
                    let mut data = self.data.lock();
                    data.reply_status_code = Some(resp.status().as_u16());
                    
                    // Check for redirect
                    if resp.status().is_redirection() {
                        if let Some(location) = resp.headers().get(reqwest::header::LOCATION) {
                            if let Ok(new_url) = Url::parse(location.to_str().unwrap_or("")) {
                                data.url = new_url;
                                drop(data);
                                // Retry with new URL
                                request = Request::new(reqwest::Method::GET, new_url);
                                for proxy in &self.data.lock().header_proxies {
                                    proxy.write_headers(&mut request).await;
                                }
                                continue;
                            }
                        }
                    }
                    
                    // Check for auto retry (429, 5xx)
                    if data.auto_retry && (resp.status() == 429 || resp.status().is_server_error()) {
                        let retry_after = resp.headers()
                            .get(reqwest::header::RETRY_AFTER)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|s| s.parse::<u64>().ok())
                            .unwrap_or(5);
                        
                        data.retry_count += 1;
                        if data.retry_count <= data.max_retries {
                            drop(data);
                            tokio::time::sleep(Duration::from_secs(retry_after)).await;
                            request = Request::new(reqwest::Method::GET, self.data.lock().url.clone());
                            for proxy in &self.data.lock().header_proxies {
                                proxy.write_headers(&mut request).await;
                            }
                            continue;
                        }
                    }
                    
                    // Finalize sink
                    if let Some(sink) = &mut data.sink {
                        let _ = sink.finalize(&resp).await;
                    }
                    
                    // Finalize validators
                    for validator in &data.validators {
                        if !validator.validate(&resp).await {
                            data.error = NetworkError::UnknownContentError;
                            data.error_string = "Validator failed".to_string();
                        }
                    }
                    
                    if data.error == NetworkError::NoError {
                        return Ok(resp);
                    }
                }
                Err(e) => {
                    let mut data = self.data.lock();
                    data.error = NetworkError::ConnectionRefusedError;
                    data.error_string = e.to_string();
                    
                    // Finalize sink on error
                    if let Some(sink) = &mut data.sink {
                        let _ = sink.abort().await;
                    }
                    
                    if data.auto_retry && data.retry_count < data.max_retries {
                        data.retry_count += 1;
                        drop(data);
                        tokio::time::sleep(Duration::from_secs(2_u64.pow(data.retry_count))).await;
                        request = Request::new(reqwest::Method::GET, self.data.lock().url.clone());
                        for proxy in &self.data.lock().header_proxies {
                            proxy.write_headers(&mut request).await;
                        }
                        continue;
                    }
                }
            }
            
            break;
        }
        
        Err(self.data.lock().error)
    }

    /// Abort the request.
    pub async fn abort(&self) -> bool {
        // In reqwest, we drop the future to cancel
        true
    }

    pub fn can_abort(&self) -> bool {
        true
    }
}

/// Factory for creating byte array downloads.
/// Mirrors `Download::makeByteArray` / `Upload::makeByteArray`.
pub struct ByteArraySink {
    data: Arc<Mutex<Vec<u8>>>,
}

impl ByteArraySink {
    pub fn new() -> (Self, Arc<Mutex<Vec<u8>>>) {
        let data = Arc::new(Mutex::new(Vec::new()));
        let sink = Self { data: data.clone() };
        (sink, data)
    }
}

#[async_trait]
impl Sink for ByteArraySink {
    async fn init(&mut self, _request: &mut Request) -> TaskState {
        TaskState::Running
    }

    async fn write(&mut self, data: &mut Bytes) -> TaskState {
        self.data.lock().extend_from_slice(data);
        TaskState::Running
    }

    async fn abort(&mut self) -> TaskState {
        TaskState::Aborted
    }

    async fn finalize(&mut self, _response: &Response) -> TaskState {
        TaskState::Finished
    }

    fn has_local_data(&self) -> bool {
        false
    }

    fn fail_reason(&self) -> Option<String> {
        None
    }

    fn add_validator(&mut self, _validator: Box<dyn Validator>) {
        // Not supported for byte array sink
    }

    fn validators_mut(&mut self) -> &mut Vec<Box<dyn Validator>> {
        static mut EMPTY: Vec<Box<dyn Validator>> = Vec::new();
        unsafe { &mut EMPTY }
    }
}
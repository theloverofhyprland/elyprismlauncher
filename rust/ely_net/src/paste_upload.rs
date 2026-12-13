// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `PasteUpload` from `launcher/net/PasteUpload.h`.
//! Upload logs to paste services (hastebin, paste.gg, mclo.gs).

use crate::upload::Upload;
use crate::byte_array_sink::ByteArraySink;
use crate::net_request::TaskState;
use crate::net_utils::NetworkError;
use crate::sink::Sink;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::{Response, StatusCode};
use url::Url;

/// Paste service type. Mirrors `PasteUpload::PasteType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum PasteType {
    NullPointer = 0,
    Hastebin = 1,
    PasteGG = 2,
    Mclogs = 3,
}

impl PasteType {
    pub fn info(&self) -> PasteTypeInfo {
        match self {
            PasteType::NullPointer => PasteTypeInfo {
                name: "0x0.st".to_string(),
                default_base: "https://0x0.st".to_string(),
                endpoint_path: "/".to_string(),
            },
            PasteType::Hastebin => PasteTypeInfo {
                name: "Hastebin".to_string(),
                default_base: "https://hastebin.com".to_string(),
                endpoint_path: "/documents".to_string(),
            },
            PasteType::PasteGG => PasteTypeInfo {
                name: "Paste.GG".to_string(),
                default_base: "https://api.paste.gg".to_string(),
                endpoint_path: "/v1/pastes".to_string(),
            },
            PasteType::Mclogs => PasteTypeInfo {
                name: "mclo.gs".to_string(),
                default_base: "https://api.mclo.gs".to_string(),
                endpoint_path: "/1/log".to_string(),
            },
        }
    }
}

/// Paste type info. Mirrors `PasteUpload::PasteTypeInfo`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PasteTypeInfo {
    pub name: String,
    pub default_base: String,
    pub endpoint_path: String,
}

impl PasteTypeInfo {
    pub fn full_url(&self) -> String {
        format!("{}{}", self.default_base, self.endpoint_path)
    }
}

/// Paste upload request. Mirrors `PasteUpload`.
pub struct PasteUpload {
    base: Upload,
    log: String,
    paste_link: String,
    paste_type: PasteType,
}

impl PasteUpload {
    /// Create a new paste upload.
    pub fn new(log: String, url: Url, paste_type: PasteType) -> (Self, Arc<Mutex<Vec<u8>>>) {
        let info = paste_type.info();
        let full_url = url.join(&info.endpoint_path).unwrap_or_else(|_| info.full_url().parse().unwrap());
        
        let post_data = format!("content={}", urlencoding::encode(&log)).into_bytes();
        let (upload, data) = Upload::make_byte_array(full_url, post_data.into());
        
        let paste_upload = Self {
            base: upload,
            log,
            paste_link: String::new(),
            paste_type,
        };
        
        (paste_upload, data)
    }

    /// Execute the paste upload.
    pub async fn execute(&mut self) -> Result<(), NetworkError> {
        let response = self.base.execute().await?;
        
        // Parse response to get paste link
        let text = response.text().await.map_err(|_| NetworkError::UnknownContentError)?;
        self.paste_link = self.parse_paste_link(&text)?;
        
        Ok(())
    }

    /// Get the paste link.
    pub fn paste_link(&self) -> &str {
        &self.paste_link
    }

    fn parse_paste_link(&self, response: &str) -> Result<String, NetworkError> {
        match self.paste_type {
            PasteType::NullPointer => {
                // 0x0.st returns plain URL
                Ok(response.trim().to_string())
            }
            PasteType::Hastebin => {
                // Hastebin returns JSON: {"key": "..."}
                let json: serde_json::Value = serde_json::from_str(response)
                    .map_err(|_| NetworkError::UnknownContentError)?;
                let key = json.get("key")
                    .and_then(|v| v.as_str())
                    .ok_or(NetworkError::UnknownContentError)?;
                Ok(format!("https://hastebin.com/{}", key))
            }
            PasteType::PasteGG => {
                // Paste.GG returns JSON with URL
                let json: serde_json::Value = serde_json::from_str(response)
                    .map_err(|_| NetworkError::UnknownContentError)?;
                let url = json.get("result")
                    .and_then(|r| r.get("url"))
                    .and_then(|v| v.as_str())
                    .ok_or(NetworkError::UnknownContentError)?;
                Ok(url.to_string())
            }
            PasteType::Mclogs => {
                // mclo.gs returns JSON with link
                let json: serde_json::Value = serde_json::from_str(response)
                    .map_err(|_| NetworkError::UnknownContentError)?;
                let link = json.get("link")
                    .and_then(|v| v.as_str())
                    .ok_or(NetworkError::UnknownContentError)?;
                Ok(link.to_string())
            }
        }
    }
}

/// Sink for paste upload that extracts the link from response.
pub struct PasteUploadSink {
    paste_upload: PasteUpload,
    byte_array_sink: ByteArraySink,
}

impl PasteUploadSink {
    pub fn new(paste_upload: PasteUpload, byte_array_sink: ByteArraySink) -> Self {
        Self {
            paste_upload,
            byte_array_sink,
        }
    }
}

#[async_trait]
impl Sink for PasteUploadSink {
    async fn init(&mut self, _request: &mut reqwest::Request) -> TaskState {
        TaskState::Running
    }

    async fn write(&mut self, data: &mut Bytes) -> TaskState {
        self.byte_array_sink.write(data).await
    }

    async fn abort(&mut self) -> TaskState {
        self.byte_array_sink.abort().await
    }

    async fn finalize(&mut self, response: &Response) -> TaskState {
        let state = self.byte_array_sink.finalize(response).await;
        
        if response.status() == StatusCode::OK || response.status().is_success() {
            let data = self.byte_array_sink.data.lock();
            let text = String::from_utf8_lossy(&data);
            if let Ok(link) = self.paste_upload.parse_paste_link(&text) {
                self.paste_upload.paste_link = link;
            }
        }
        
        state
    }

    fn has_local_data(&self) -> bool {
        false
    }

    fn fail_reason(&self) -> Option<String> {
        None
    }

    fn add_validator(&mut self, _validator: Box<dyn crate::validator::Validator>) {
    }

    fn validators_mut(&mut self) -> &mut Vec<Box<dyn crate::validator::Validator>> {
        static mut EMPTY: Vec<Box<dyn crate::validator::Validator>> = Vec::new();
        unsafe { &mut EMPTY }
    }
}
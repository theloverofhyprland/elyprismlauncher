// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::ApiDownload` from `launcher/net/ApiDownload.h`.
//! API-specific download helpers with authentication.

use crate::download::Download;
use crate::http_meta_cache::{MetaEntry, MetaEntryPtr};
use crate::net_request::NetRequestOption;
use crate::header_proxy::ApiHeaderProxy;
use crate::net_utils::NetworkError;
use url::Url;
use parking_lot::Mutex;
use std::sync::Arc;

/// Modrinth download metadata.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ModrinthDownloadMeta {
    pub project_id: String,
    pub version_id: String,
    pub file_name: String,
}

impl ModrinthDownloadMeta {
    pub fn new(project_id: String, version_id: String, file_name: String) -> Self {
        Self {
            project_id,
            version_id,
            file_name,
        }
    }
}

/// API Download helpers. Mirrors `Net::ApiDownload`.
pub mod api_download {
    use super::*;

    /// Create a cached download with meta entry.
    /// Mirrors `ApiDownload::makeCached`.
    pub fn make_cached(
        url: Url,
        entry: MetaEntryPtr,
        options: u32,
    ) -> Result<super::Download, super::NetworkError> {
        let mut download = super::Download::make_file(url, entry.full_path().to_string_lossy().to_string(), options)?;
        download.base.base.data.lock().sink = Some(Box::new(super::crate::meta_cache_sink::MetaCacheSink::new(
            super::crate::http_meta_cache::HttpMetaCache::new(PathBuf::new()), // Would use actual cache
            entry.clone(),
        )?));
        Ok(download)
    }

    /// Create a byte array download.
    /// Mirrors `ApiDownload::makeByteArray`.
    pub fn make_byte_array(
        url: Url,
        options: u32,
    ) -> (super::Download, Arc<Mutex<Vec<u8>>>) {
        super::Download::make_byte_array(url, options)
    }

    /// Create a file download with Modrinth metadata.
    /// Mirrors `ApiDownload::makeFile`.
    pub fn make_file(
        url: Url,
        path: String,
        options: u32,
        meta: ModrinthDownloadMeta,
    ) -> Result<super::Download, super::NetworkError> {
        let mut download = super::Download::make_file(url, path, options)?;
        
        // Add Modrinth-specific headers
        download.base.add_header_proxy(Box::new(ApiHeaderProxy::new()
            .with_auth_token(format!("Bearer {}", meta.project_id))));
        
        Ok(download)
    }
}
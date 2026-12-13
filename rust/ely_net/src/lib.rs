// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/net/` - Network layer.
//!
//! Core types: NetRequest, Download, Upload, NetJob, Sink, Validator, HeaderProxy.
//! Qt-dependent parts (QObject, signals/slots) deferred to Phase 3 (cxx-qt bridges).

pub mod byte_array_sink;
pub mod checksum_validator;
pub mod download;
pub mod dummy_sink;
pub mod file_sink;
pub mod header_proxy;
pub mod http_meta_cache;
pub mod logging;
pub mod meta_cache_sink;
pub mod mode;
pub mod net_job;
pub mod net_request;
pub mod net_utils;
pub mod paste_upload;
pub mod sink;
pub mod upload;
pub mod validator;

// Re-exports
pub use byte_array_sink::*;
pub use checksum_validator::*;
pub use download::*;
pub use dummy_sink::*;
pub use file_sink::*;
pub use header_proxy::*;
pub use http_meta_cache::*;
pub use logging::*;
pub use meta_cache_sink::*;
pub use mode::*;
pub use net_job::*;
pub use net_request::*;
pub use net_utils::*;
pub use paste_upload::*;
pub use sink::*;
pub use upload::*;
pub use validator::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mode() {
        assert_eq!(Mode::default(), Mode::Offline);
    }

    #[test]
    fn test_net_utils() {
        assert!(is_application_error(NetworkError::ContentNotFoundError));
        assert!(is_server_error(NetworkError::InternalServerError));
    }
}
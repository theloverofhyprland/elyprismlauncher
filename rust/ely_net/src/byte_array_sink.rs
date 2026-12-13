// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `ByteArraySink` from `launcher/net/ByteArraySink.h`.
//! Sink that accumulates data into a byte array.

use crate::sink::Sink;
use crate::net_request::TaskState;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Response;
use parking_lot::Mutex;
use std::sync::Arc;

/// Sink that accumulates data into a byte array.
/// Mirrors `Net::ByteArraySink`.
pub struct ByteArraySink {
    data: Arc<Mutex<Vec<u8>>>,
}

impl ByteArraySink {
    /// Create a new byte array sink.
    /// Returns the sink and a handle to the accumulated data.
    pub fn new() -> (Self, Arc<Mutex<Vec<u8>>>) {
        let data = Arc::new(Mutex::new(Vec::new()));
        let sink = Self { data: data.clone() };
        (sink, data)
    }
}

impl Default for ByteArraySink {
    fn default() -> Self {
        let (sink, _) = Self::new();
        sink
    }
}

#[async_trait]
impl Sink for ByteArraySink {
    async fn init(&mut self, _request: &mut reqwest::Request) -> TaskState {
        TaskState::Running
    }

    async fn write(&mut self, data: &mut Bytes) -> TaskState {
        self.data.lock().extend_from_slice(data);
        TaskState::Running
    }

    async fn abort(&mut self) -> TaskState {
        self.data.lock().clear();
        TaskState::Aborted
    }

    async fn finalize(&mut self, _response: &Response) -> TaskState {
        TaskState::Finished
    }

    fn has_local_data(&self) -> bool {
        !self.data.lock().is_empty()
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
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `DummySink` from `launcher/net/DummySink.h`.
//! Sink that discards all data (for HEAD requests, etc.).

use crate::sink::Sink;
use crate::net_request::TaskState;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Response;

/// Dummy sink that discards all data.
pub struct DummySink;

impl Default for DummySink {
    fn default() -> Self {
        Self
    }
}

#[async_trait]
impl Sink for DummySink {
    async fn init(&mut self, _request: &mut reqwest::Request) -> TaskState {
        TaskState::Running
    }

    async fn write(&mut self, _data: &mut Bytes) -> TaskState {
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

    fn add_validator(&mut self, _validator: Box<dyn crate::validator::Validator>) {
    }

    fn validators_mut(&mut self) -> &mut Vec<Box<dyn crate::validator::Validator>> {
        static mut EMPTY: Vec<Box<dyn crate::validator::Validator>> = Vec::new();
        unsafe { &mut EMPTY }
    }
}
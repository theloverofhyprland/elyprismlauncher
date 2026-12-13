// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Mirrors `Net::Sink` from `launcher/net/Sink.h`.
//! Trait for handling response data streaming.

use crate::validator::Validator;
use crate::net_request::TaskState;
use async_trait::async_trait;
use bytes::Bytes;
use reqwest::Request;
use std::collections::VecDeque;

/// Sink trait for handling response body data.
/// Mirrors `Net::Sink` virtual methods.
#[async_trait]
pub trait Sink: Send + Sync {
    /// Initialize sink with request. Called before sending request.
    async fn init(&mut self, request: &mut Request) -> TaskState;

    /// Write a chunk of response data.
    async fn write(&mut self, data: &mut Bytes) -> TaskState;

    /// Abort the sink.
    async fn abort(&mut self) -> TaskState;

    /// Finalize sink with response. Called after request completes.
    async fn finalize(&mut self, response: &reqwest::Response) -> TaskState;

    /// Check if sink has local data (e.g., cached file).
    fn has_local_data(&self) -> bool;

    /// Get failure reason if any.
    fn fail_reason(&self) -> Option<String>;

    /// Add a validator.
    fn add_validator(&mut self, validator: Box<dyn Validator>);

    /// Initialize all validators.
    async fn init_all_validators(&mut self, request: &mut Request) -> bool {
        for validator in self.validators_mut() {
            if !validator.init(request).await {
                return false;
            }
        }
        true
    }

    /// Finalize all validators.
    async fn finalize_all_validators(&mut self, response: &reqwest::Response) -> bool {
        for validator in self.validators_mut() {
            if !validator.validate(response).await {
                return false;
            }
        }
        true
    }

    /// Fail all validators.
    async fn fail_all_validators(&mut self) -> bool {
        let mut success = true;
        for validator in self.validators_mut() {
            success &= validator.abort().await;
        }
        success
    }

    /// Write to all validators.
    async fn write_all_validators(&mut self, data: &mut Bytes) -> bool {
        for validator in self.validators_mut() {
            if !validator.write(data).await {
                return false;
            }
        }
        true
    }

    /// Get mutable access to validators (to be implemented by concrete types).
    fn validators_mut(&mut self) -> &mut Vec<Box<dyn Validator>>;
}

/// Base sink implementation with validator support.
pub struct BaseSink {
    validators: Vec<Box<dyn Validator>>,
    fail_reason: Option<String>,
}

impl BaseSink {
    pub fn new() -> Self {
        Self {
            validators: Vec::new(),
            fail_reason: None,
        }
    }
}

impl Default for BaseSink {
    fn default() -> Self {
        Self::new()
    }
}

impl BaseSink {
    pub fn add_validator(&mut self, validator: Box<dyn Validator>) {
        self.validators.push(validator);
    }

    pub fn validators_mut(&mut self) -> &mut Vec<Box<dyn Validator>> {
        &mut self.validators
    }

    pub fn fail_reason(&self) -> Option<String> {
        self.fail_reason.clone()
    }

    pub fn set_fail_reason(&mut self, reason: String) {
        self.fail_reason = Some(reason);
    }
}
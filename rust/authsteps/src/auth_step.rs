// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState};
use std::pin::Pin;

pub trait NetworkProvider: Send + Sync {
    fn get(&self, url: &str, headers: &[(String, String)]) -> Result<Vec<u8>, NetworkError>;
    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> Result<Vec<u8>, NetworkError>;
    fn download(&self, url: &str, headers: &[(String, String)]) -> Result<Vec<u8>, NetworkError>;
}

#[derive(Debug, Clone)]
pub enum NetworkError {
    Http(u16),
    Timeout,
    ConnectionFailed,
    InvalidResponse,
    Other(String),
}

impl std::fmt::Display for NetworkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NetworkError::Http(code) => write!(f, "HTTP error {}", code),
            NetworkError::Timeout => write!(f, "Request timeout"),
            NetworkError::ConnectionFailed => write!(f, "Connection failed"),
            NetworkError::InvalidResponse => write!(f, "Invalid response"),
            NetworkError::Other(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for NetworkError {}

pub trait AuthStepImpl: Send {
    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError>;
    fn abort(&mut self) {}
    fn describe(&self) -> String;
}

#[derive(Debug)]
pub enum AuthStepError {
    Finished(AccountTaskState, String),
    Network(NetworkError),
    Parsing(String),
    Other(String),
}

impl std::fmt::Display for AuthStepError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuthStepError::Finished(state, msg) => write!(f, "{:?}: {}", state, msg),
            AuthStepError::Network(e) => write!(f, "Network error: {}", e),
            AuthStepError::Parsing(e) => write!(f, "Parsing error: {}", e),
            AuthStepError::Other(e) => write!(f, "{}", e),
        }
    }
}

impl std::error::Error for AuthStepError {}

impl From<NetworkError> for AuthStepError {
    fn from(e: NetworkError) -> Self {
        AuthStepError::Network(e)
    }
}

pub struct AuthStepContext<'a> {
    pub data: &'a mut AccountData,
    pub network: &'a dyn NetworkProvider,
}

impl<'a> AuthStepContext<'a> {
    pub fn new(data: &'a mut AccountData, network: &'a dyn NetworkProvider) -> Self {
        Self { data, network }
    }

    pub fn emit_finished(&self, state: AccountTaskState, message: &str) -> AuthStepError {
        AuthStepError::Finished(state, message.to_string())
    }
}
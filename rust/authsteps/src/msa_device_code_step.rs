// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, AccountType, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Deserialize)]
struct DeviceAuthorizationResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: i64,
    interval: Option<i64>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AuthenticationResponse {
    access_token: Option<String>,
    token_type: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    error: Option<String>,
    error_description: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct MSADeviceCodeStep {
    client_id: String,
    scopes: String,
    device_code_url: String,
    token_url: String,
    device_code: String,
    is_aborted: bool,
    interval: i64,
    expiration_time: Option<Instant>,
}

impl MSADeviceCodeStep {
    pub fn new() -> Self {
        Self {
            client_id: String::new(),
            scopes: "XboxLive.SignIn XboxLive.offline_access".to_string(),
            device_code_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode".to_string(),
            token_url: "https://login.microsoftonline.com/consumers/oauth2/v2.0/token".to_string(),
            device_code: String::new(),
            is_aborted: false,
            interval: 5,
            expiration_time: None,
        }
    }

    pub fn with_config(mut self, client_id: String, scopes: String, device_code_url: String, token_url: String) -> Self {
        self.client_id = client_id;
        self.scopes = scopes;
        self.device_code_url = device_code_url;
        self.token_url = token_url;
        self
    }

    fn parse_device_auth_response(&self, data: &[u8]) -> Result<DeviceAuthorizationResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse device auth response: {}", e)))
    }

    fn parse_auth_response(&self, data: &[u8]) -> Result<AuthenticationResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse auth response: {}", e)))
    }
}

impl Default for MSADeviceCodeStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for MSADeviceCodeStep {
    fn describe(&self) -> String {
        "Logging in with Microsoft account (device code).".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        if self.client_id.is_empty() {
            self.client_id = "default_client_id".to_string();
        }

        let body = format!(
            "client_id={}&scope={}",
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&self.scopes)
        );

        let headers = vec![
            ("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let response = network.post(&self.device_code_url, &headers, body.as_bytes())?;
        let device_auth = self.parse_device_auth_response(&response)?;

        if let Some(error) = device_auth.error {
            let desc = device_auth.error_description.unwrap_or(error);
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                format!("Device authorization failed: {}", desc),
            ));
        }

        if device_auth.device_code.is_empty() || device_auth.user_code.is_empty() || device_auth.verification_uri.is_empty() || device_auth.expires_in == 0 {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Device authorization failed: required fields missing".to_string(),
            ));
        }

        if let Some(interval) = device_auth.interval {
            if interval > 0 {
                self.interval = interval;
            }
        }

        self.device_code = device_auth.device_code;
        self.expiration_time = Some(Instant::now() + Duration::from_secs(device_auth.expires_in as u64));

        return Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            format!("AUTH_URL:{},USER_CODE:{},EXPIRES_IN:{}", device_auth.verification_uri, device_auth.user_code, device_auth.expires_in),
        ));
    }

    fn abort(&mut self) {
        self.is_aborted = true;
    }
}

impl MSADeviceCodeStep {
    pub fn poll_token(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        if self.is_aborted {
            return Err(AuthStepError::Finished(AccountTaskState::STATE_FAILED_HARD, "Task aborted".to_string()));
        }

        if let Some(exp_time) = self.expiration_time {
            if Instant::now() >= exp_time {
                return Err(AuthStepError::Finished(AccountTaskState::STATE_FAILED_HARD, "Device code expired".to_string()));
            }
        }

        let body = format!(
            "client_id={}&grant_type=urn:ietf:params:oauth:grant-type:device_code&device_code={}",
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&self.device_code)
        );

        let headers = vec![
            ("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let response = network.post(&self.token_url, &headers, body.as_bytes())?;
        let auth = self.parse_auth_response(&response)?;

        if let Some(error) = auth.error {
            match error.as_str() {
                "slow_down" => {
                    self.interval += 5;
                    return Ok(());
                }
                "authorization_pending" => {
                    return Ok(());
                }
                _ => {
                    let desc = auth.error_description.unwrap_or(error);
                    return Err(AuthStepError::Finished(
                        AccountTaskState::STATE_FAILED_HARD,
                        format!("Device Access failed: {}", desc),
                    ));
                }
            }
        }

        if auth.access_token.is_none() {
            return Ok(());
        }

        self.expiration_time = None;
        data.account_type = AccountType::MSA;
        data.msa_client_id = self.client_id.clone();
        data.msa_token.issue_instant = chrono::Utc::now();
        data.msa_token.not_after = chrono::Utc::now() + chrono::Duration::seconds(auth.expires_in.unwrap_or(3600));
        data.msa_token.extra = auth.extra;
        data.msa_token.refresh_token = auth.refresh_token.unwrap_or_default();
        data.msa_token.token = auth.access_token.unwrap_or_default();
        data.msa_token.validity = Validity::Assumed;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got MSA token".to_string(),
        ))
    }
}
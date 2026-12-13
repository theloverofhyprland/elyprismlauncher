// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, AccountType, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Deserialize)]
struct ElyDeviceAuthResponse {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: i64,
    interval: Option<i64>,
    error: Option<String>,
    error_description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ElyTokenResponse {
    access_token: Option<String>,
    token_type: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
    error: Option<String>,
    error_description: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct ElyDeviceCodeStep {
    client_id: String,
    scopes: String,
    device_code_url: String,
    token_url: String,
    device_code: String,
    is_aborted: bool,
    interval: i64,
    expiration_time: Option<Instant>,
}

impl ElyDeviceCodeStep {
    pub fn new() -> Self {
        Self {
            client_id: "ely_launcher".to_string(),
            scopes: "openid profile email".to_string(),
            device_code_url: "https://auth.ely.by/oauth/device_code".to_string(),
            token_url: "https://auth.ely.by/oauth/token".to_string(),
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

    fn parse_device_auth_response(&self, data: &[u8]) -> Result<ElyDeviceAuthResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse Ely device auth response: {}", e)))
    }

    fn parse_token_response(&self, data: &[u8]) -> Result<ElyTokenResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse Ely token response: {}", e)))
    }
}

impl Default for ElyDeviceCodeStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for ElyDeviceCodeStep {
    fn describe(&self) -> String {
        "Logging in with Ely.by account (device code).".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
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
                format!("Ely device authorization failed: {}", desc),
            ));
        }

        if device_auth.device_code.is_empty() || device_auth.user_code.is_empty() || device_auth.verification_uri.is_empty() || device_auth.expires_in == 0 {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Ely device authorization failed: required fields missing".to_string(),
            ));
        }

        if let Some(interval) = device_auth.interval {
            if interval > 0 {
                self.interval = interval;
            }
        }

        self.device_code = device_auth.device_code;
        self.expiration_time = Some(Instant::now() + Duration::from_secs(device_auth.expires_in as u64));
        data.account_type = AccountType::Ely;

        return Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            format!("AUTH_URL:{},USER_CODE:{},EXPIRES_IN:{}", device_auth.verification_uri, device_auth.user_code, device_auth.expires_in),
        ));
    }

    fn abort(&mut self) {
        self.is_aborted = true;
    }
}

impl ElyDeviceCodeStep {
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
        let token_resp = self.parse_token_response(&response)?;

        if let Some(error) = token_resp.error {
            match error.as_str() {
                "slow_down" => {
                    self.interval += 5;
                    return Ok(());
                }
                "authorization_pending" => {
                    return Ok(());
                }
                _ => {
                    let desc = token_resp.error_description.unwrap_or(error);
                    return Err(AuthStepError::Finished(
                        AccountTaskState::STATE_FAILED_HARD,
                        format!("Ely Device Access failed: {}", desc),
                    ));
                }
            }
        }

        if token_resp.access_token.is_none() {
            return Ok(());
        }

        self.expiration_time = None;
        data.msa_token.issue_instant = chrono::Utc::now();
        data.msa_token.not_after = chrono::Utc::now() + chrono::Duration::seconds(token_resp.expires_in.unwrap_or(3600));
        data.msa_token.extra = token_resp.extra;
        data.msa_token.refresh_token = token_resp.refresh_token.unwrap_or_default();
        data.msa_token.token = token_resp.access_token.unwrap_or_default();
        data.msa_token.validity = Validity::Assumed;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Ely token".to_string(),
        ))
    }
}
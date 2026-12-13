// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, AccountType, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct LauncherLoginResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
    refresh_token: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct LauncherLoginStep {
    username: String,
    password: String,
    client_id: String,
    token_url: String,
}

impl LauncherLoginStep {
    pub fn new(username: String, password: String) -> Self {
        Self {
            username,
            password,
            client_id: "default".to_string(),
            token_url: "https://auth.ely.by/token".to_string(),
        }
    }

    pub fn with_client_id(mut self, client_id: String) -> Self {
        self.client_id = client_id;
        self
    }

    pub fn with_token_url(mut self, token_url: String) -> Self {
        self.token_url = token_url;
        self
    }

    fn parse_response(&self, data: &[u8]) -> Result<LauncherLoginResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse launcher login response: {}", e)))
    }
}

impl Default for LauncherLoginStep {
    fn default() -> Self {
        Self::new(String::new(), String::new())
    }
}

impl AuthStepImpl for LauncherLoginStep {
    fn describe(&self) -> String {
        "Logging in with Ely.by account.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        if self.username.is_empty() || self.password.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Username or password is empty".to_string(),
            ));
        }

        let body = format!(
            "username={}&password={}&client_id={}&grant_type=password",
            urlencoding::encode(&self.username),
            urlencoding::encode(&self.password),
            urlencoding::encode(&self.client_id)
        );

        let headers = vec![
            ("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let response = network.post(&self.token_url, &headers, body.as_bytes())?;
        let login_resp = self.parse_response(&response)?;

        data.account_type = AccountType::Ely;
        data.msa_token.issue_instant = chrono::Utc::now();
        data.msa_token.not_after = chrono::Utc::now() + chrono::Duration::seconds(login_resp.expires_in);
        data.msa_token.token = login_resp.access_token;
        data.msa_token.refresh_token = login_resp.refresh_token.unwrap_or_default();
        data.msa_token.extra = login_resp.extra;
        data.msa_token.validity = Validity::Assumed;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Ely.by token".to_string(),
        ))
    }
}
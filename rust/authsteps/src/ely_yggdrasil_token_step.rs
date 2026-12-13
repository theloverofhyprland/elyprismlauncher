// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct YggdrasilTokenResponse {
    access_token: String,
    #[serde(rename = "clientToken")]
    client_token: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct ElyYggdrasilTokenStep {
    auth_server: String,
    client_token: String,
}

impl ElyYggdrasilTokenStep {
    pub fn new(auth_server: String) -> Self {
        Self {
            auth_server,
            client_token: Uuid::new_v4().to_string(),
        }
    }
}

impl Default for ElyYggdrasilTokenStep {
    fn default() -> Self {
        Self::new("https://auth.ely.by".to_string())
    }
}

impl ElyYggdrasilTokenStep {
    fn parse_response(&self, data: &[u8]) -> Result<YggdrasilTokenResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse Yggdrasil token response: {}", e)))
    }
}

use uuid::Uuid;

impl AuthStepImpl for ElyYggdrasilTokenStep {
    fn describe(&self) -> String {
        "Getting Yggdrasil access token from Ely.by.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        let access_token = &data.msa_token.token;
        if access_token.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Ely access token is empty".to_string(),
            ));
        }

        let url = format!("{}/authenticate", self.auth_server);
        let body = format!(
            r#"{{"accessToken":"{}","clientToken":"{}"}}"#,
            access_token, self.client_token
        );

        let headers = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let response = network.post(&url, &headers, body.as_bytes())?;
        let token_resp = self.parse_response(&response)?;

        data.yggdrasil_token.issue_instant = chrono::Utc::now();
        data.yggdrasil_token.not_after = chrono::Utc::now() + chrono::Duration::hours(24);
        data.yggdrasil_token.token = token_resp.access_token;
        data.yggdrasil_token.extra = token_resp.extra;
        data.yggdrasil_token.validity = Validity::Assumed;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Yggdrasil token".to_string(),
        ))
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, AccountType, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct ElyAuthResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
    refresh_token: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct ElyStep {
    auth_url: String,
    token_url: String,
    client_id: String,
    scopes: String,
}

impl ElyStep {
    pub fn new(auth_url: String, token_url: String) -> Self {
        Self {
            auth_url,
            token_url,
            client_id: "ely_launcher".to_string(),
            scopes: "openid profile email".to_string(),
        }
    }

    pub fn with_client_id(mut self, client_id: String) -> Self {
        self.client_id = client_id;
        self
    }

    pub fn with_scopes(mut self, scopes: String) -> Self {
        self.scopes = scopes;
        self
    }

    fn parse_token_response(&self, data: &[u8]) -> Result<ElyAuthResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse Ely token response: {}", e)))
    }

    fn build_auth_url(&self) -> String {
        format!(
            "{}?client_id={}&response_type=code&scope={}&redirect_uri={}",
            self.auth_url,
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&self.scopes),
            urlencoding::encode("https://auth.ely.by/callback")
        )
    }
}

impl Default for ElyStep {
    fn default() -> Self {
        Self::new(
            "https://auth.ely.by/oauth/authorize".to_string(),
            "https://auth.ely.by/oauth/token".to_string(),
        )
    }
}

impl AuthStepImpl for ElyStep {
    fn describe(&self) -> String {
        "Logging in with Ely.by account (OAuth2).".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        data.account_type = AccountType::Ely;

        let auth_url = self.build_auth_url();
        return Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            format!("AUTH_URL:{}", auth_url),
        ));
    }
}

impl ElyStep {
    pub fn exchange_code(&mut self, data: &mut AccountData, network: &dyn NetworkProvider, code: &str) -> Result<(), AuthStepError> {
        let body = format!(
            "client_id={}&grant_type=authorization_code&code={}&redirect_uri={}",
            urlencoding::encode(&self.client_id),
            urlencoding::encode(code),
            urlencoding::encode("https://auth.ely.by/callback")
        );

        let headers = vec![
            ("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
        ];

        let response = network.post(&self.token_url, &headers, body.as_bytes())?;
        let token_resp = self.parse_token_response(&response)?;

        data.msa_token.issue_instant = chrono::Utc::now();
        data.msa_token.not_after = chrono::Utc::now() + chrono::Duration::seconds(token_resp.expires_in);
        data.msa_token.token = token_resp.access_token;
        data.msa_token.refresh_token = token_resp.refresh_token.unwrap_or_default();
        data.msa_token.extra = token_resp.extra;
        data.msa_token.validity = Validity::Assumed;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Ely token".to_string(),
        ))
    }
}
// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, AccountType, Token, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct MSAOAuthResponse {
    access_token: String,
    token_type: String,
    expires_in: i64,
    refresh_token: Option<String>,
    scope: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

pub struct MSAStep {
    silent: bool,
    client_id: String,
    scopes: String,
    authorize_url: String,
    token_url: String,
}

impl MSAStep {
    pub fn new(silent: bool, client_id: String, scopes: String, authorize_url: String, token_url: String) -> Self {
        Self {
            silent,
            client_id,
            scopes,
            authorize_url,
            token_url,
        }
    }

    fn parse_oauth_response(&self, data: &[u8]) -> Result<MSAOAuthResponse, AuthStepError> {
        serde_json::from_slice(data).map_err(|e| AuthStepError::Parsing(format!("Failed to parse OAuth response: {}", e)))
    }

    fn build_auth_url(&self) -> String {
        format!(
            "{}?client_id={}&response_type=code&scope={}&redirect_uri={}",
            self.authorize_url,
            urlencoding::encode(&self.client_id),
            urlencoding::encode(&self.scopes),
            urlencoding::encode("https://login.microsoftonline.com/common/oauth2/nativeclient")
        )
    }
}

impl AuthStepImpl for MSAStep {
    fn describe(&self) -> String {
        "Logging in with Microsoft account.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        if self.silent {
            if data.msa_client_id != self.client_id {
                return Err(AuthStepError::Finished(
                    AccountTaskState::STATE_DISABLED,
                    "OAuth2 user authentication failed - client identification has changed.".to_string(),
                ));
            }
            if data.msa_token.refresh_token.is_empty() {
                return Err(AuthStepError::Finished(
                    AccountTaskState::STATE_DISABLED,
                    "OAuth2 user authentication failed - refresh token is empty.".to_string(),
                ));
            }

            let body = format!(
                "client_id={}&grant_type=refresh_token&refresh_token={}",
                urlencoding::encode(&self.client_id),
                urlencoding::encode(&data.msa_token.refresh_token)
            );

            let headers = vec![
                ("Content-Type".to_string(), "application/x-www-form-urlencoded".to_string()),
                ("Accept".to_string(), "application/json".to_string()),
            ];

            let response = network.post(&self.token_url, &headers, body.as_bytes())?;
            let oauth = self.parse_oauth_response(&response)?;

            data.msa_client_id = self.client_id.clone();
            data.msa_token.issue_instant = chrono::Utc::now();
            data.msa_token.not_after = chrono::Utc::now() + chrono::Duration::seconds(oauth.expires_in);
            data.msa_token.extra = oauth.extra;
            data.msa_token.refresh_token = oauth.refresh_token.unwrap_or_default();
            data.msa_token.token = oauth.access_token;
            data.msa_token.validity = Validity::Assumed;

            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_WORKING,
                "Got MSA token".to_string(),
            ));
        } else {
            data.account_type = AccountType::MSA;
            data.msa_client_id = self.client_id.clone();
            data.msa_token = Token::default();

            let auth_url = self.build_auth_url();
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_WORKING,
                format!("AUTH_URL:{}", auth_url),
            ));
        }
    }

    fn abort(&mut self) {
    }
}
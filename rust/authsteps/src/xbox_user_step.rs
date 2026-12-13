// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, Token};
use crate::auth_step::{AuthStepContext, AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct XTokenResponse {
    #[serde(rename = "Token")]
    token: String,
    #[serde(rename = "DisplayClaims")]
    display_claims: Option<DisplayClaims>,
}

#[derive(Debug, Deserialize)]
struct DisplayClaims {
    xui: Vec<XuiClaim>,
}

#[derive(Debug, Deserialize)]
struct XuiClaim {
    uhs: String,
}

pub struct XboxUserStep {
    request_id: Option<u64>,
}

impl XboxUserStep {
    pub fn new() -> Self {
        Self { request_id: None }
    }

    fn parse_x_token_response(&self, data: &[u8], kind: &str) -> Result<Token, AuthStepError> {
        let response: XTokenResponse = serde_json::from_slice(data)
            .map_err(|e| AuthStepError::Parsing(format!("Failed to parse {} response: {}", kind, e)))?;

        let uhs = response
            .display_claims
            .and_then(|dc| dc.xui.into_iter().next())
            .map(|xui| xui.uhs)
            .unwrap_or_default();

        let mut extra = std::collections::HashMap::new();
        extra.insert("uhs".to_string(), serde_json::Value::String(uhs));

        Ok(Token {
            token: response.token,
            extra,
            ..Default::default()
        })
    }
}

impl Default for XboxUserStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for XboxUserStep {
    fn describe(&self) -> String {
        "Logging in as an Xbox user.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        let msa_token = &data.msa_token.token;
        if msa_token.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "MSA token is empty".to_string(),
            ));
        }

        let xbox_auth_data = format!(
            r#"{{"Properties":{{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":"d={}"}},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"}}"#,
            msa_token
        );

        let url = "https://user.auth.xboxlive.com/user/authenticate";
        let headers = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
            ("x-xbl-contract-version".to_string(), "1".to_string()),
        ];

        let response = network.post(url, &headers, xbox_auth_data.as_bytes())?;

        let mut token = self.parse_x_token_response(&response, "UToken")?;
        token.validity = crate::account_data::Validity::Assumed;
        data.user_token = token;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Xbox user token".to_string(),
        ))
    }
}
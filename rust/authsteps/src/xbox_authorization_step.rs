// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, Token, Validity};
use crate::auth_step::{AuthStepContext, AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct XSTSResponse {
    #[serde(rename = "Token")]
    token: String,
    #[serde(rename = "DisplayClaims")]
    display_claims: Option<DisplayClaims>,
    #[serde(rename = "XErr")]
    x_err: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct DisplayClaims {
    xui: Vec<XuiClaim>,
}

#[derive(Debug, Deserialize)]
struct XuiClaim {
    uhs: String,
}

pub struct XboxAuthorizationStep {
    token_ref: *mut Token,
    relying_party: String,
    authorization_kind: String,
}

impl XboxAuthorizationStep {
    pub fn new(token: &mut Token, relying_party: String, authorization_kind: String) -> Self {
        Self {
            token_ref: token as *mut Token,
            relying_party,
            authorization_kind,
        }
    }

    fn token(&mut self) -> &mut Token {
        unsafe { &mut *self.token_ref }
    }

    fn process_sts_error(&self, response: &[u8]) -> Option<AuthStepError> {
        let error_response: Result<XSTSResponse, _> = serde_json::from_slice(response);
        if let Ok(resp) = error_response {
            if let Some(error_code) = resp.x_err {
                let message = match error_code {
                    2148916233 => "This Microsoft account does not have an Xbox Live profile. Buy the game on minecraft.net first.".to_string(),
                    2148916235 => "Xbox Live is not available in your country. You've been blocked.".to_string(),
                    2148916238 => "This Microsoft account is underaged and is not linked to a family.\n\nPlease set up your account according to help.minecraft.net.".to_string(),
                    2148916236 => "This Microsoft account requires proof of age to play. Please login to login.live.com to provide proof of age.".to_string(),
                    2148916237 => "This Microsoft account has reached its limit for playtime. This Microsoft account has been blocked from logging in.".to_string(),
                    2148916227 => "This Microsoft account was banned by Xbox for violating one or more Community Standards for Xbox and is unable to be used.".to_string(),
                    2148916229 => "This Microsoft account is currently restricted and your guardian has not given you permission to play online. Login to account.microsoft.com/family/ and have your guardian change your permissions.".to_string(),
                    2148916234 => "This Microsoft account has not accepted Xbox's Terms of Service. Please login and accept them.".to_string(),
                    code => format!("XSTS authentication ended with unrecognized error(s):\n\n{}", code),
                };
                return Some(AuthStepError::Finished(AccountTaskState::STATE_FAILED_SOFT, message));
            }
        }
        None
    }

    fn parse_x_token_response(&self, data: &[u8], kind: &str) -> Result<Token, AuthStepError> {
        let response: XSTSResponse = serde_json::from_slice(data)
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
            validity: Validity::Assumed,
            ..Default::default()
        })
    }
}

impl AuthStepImpl for XboxAuthorizationStep {
    fn describe(&self) -> String {
        format!("Getting authorization to access {} services.", self.authorization_kind)
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        let user_token = &data.user_token.token;
        if user_token.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "User token is empty".to_string(),
            ));
        }

        let xbox_auth_data = format!(
            r#"{{"Properties":{{"SandboxId":"RETAIL","UserTokens":["{}"]}},"RelyingParty":"{}","TokenType":"JWT"}}"#,
            user_token, self.relying_party
        );

        let url = "https://xsts.auth.xboxlive.com/xsts/authorize";
        let headers = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
            ("x-xbl-contract-version".to_string(), "1".to_string()),
        ];

        let response = network.post(url, &headers, xbox_auth_data.as_bytes())?;

        if let Some(error) = self.process_sts_error(&response) {
            return Err(error);
        }

        let mut token = self.parse_x_token_response(&response, &self.authorization_kind)?;

        if token.extra.get("uhs") != data.user_token.extra.get("uhs") {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_SOFT,
                format!("Server has changed {} authorization user hash in the reply. Something is wrong.", self.authorization_kind),
            ));
        }

        *self.token() = token;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            format!("Got authorization to access {}", self.relying_party),
        ))
    }
}
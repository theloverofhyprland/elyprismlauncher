// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, MinecraftEntitlement, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct EntitlementsResponse {
    items: Vec<EntitlementItem>,
    #[serde(rename = "entitlementsRequestId")]
    entitlements_request_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct EntitlementItem {
    name: String,
    #[serde(rename = "ownershipType")]
    ownership_type: Option<String>,
}

pub struct EntitlementsStep {
    request_id: String,
}

impl EntitlementsStep {
    pub fn new() -> Self {
        Self {
            request_id: Uuid::new_v4().to_string(),
        }
    }
}

impl Default for EntitlementsStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for EntitlementsStep {
    fn describe(&self) -> String {
        "Determining game ownership.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        let token = &data.yggdrasil_token.token;
        if token.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Yggdrasil token is empty".to_string(),
            ));
        }

        self.request_id = Uuid::new_v4().to_string();
        let url = format!("https://api.minecraftservices.com/entitlements/license?requestId={}", self.request_id);

        let headers = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
            ("Authorization".to_string(), format!("Bearer {}", token)),
        ];

        let response = network.download(&url, &headers)?;

        let entitlements_resp: EntitlementsResponse = serde_json::from_slice(&response)
            .map_err(|e| AuthStepError::Parsing(format!("Failed to parse entitlements response: {}", e)))?;

        let mut entitlement = MinecraftEntitlement::default();
        for item in entitlements_resp.items {
            match item.name.as_str() {
                "game_minecraft" | "product_minecraft" => {
                    entitlement.owns_minecraft = true;
                    entitlement.can_play_minecraft = true;
                }
                _ => {}
            }
        }
        entitlement.validity = Validity::Assumed;
        data.minecraft_entitlement = entitlement;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got entitlements".to_string(),
        ))
    }
}
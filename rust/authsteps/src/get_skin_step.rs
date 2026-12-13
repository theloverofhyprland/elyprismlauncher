// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, Skin};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SkinResponse {
    id: String,
    url: String,
    variant: Option<String>,
    #[serde(rename = "textureKey")]
    texture_key: Option<String>,
}

pub struct GetSkinStep {
    skin_url: String,
}

impl GetSkinStep {
    pub fn new() -> Self {
        Self {
            skin_url: "https://api.minecraftservices.com/minecraft/profile/skins".to_string(),
        }
    }
}

impl Default for GetSkinStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for GetSkinStep {
    fn describe(&self) -> String {
        "Fetching the Minecraft skin.".to_string()
    }

    fn perform(&mut self, data: &mut AccountData, network: &dyn NetworkProvider) -> Result<(), AuthStepError> {
        let token = &data.yggdrasil_token.token;
        if token.is_empty() {
            return Err(AuthStepError::Finished(
                AccountTaskState::STATE_FAILED_HARD,
                "Yggdrasil token is empty".to_string(),
            ));
        }

        let headers = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Accept".to_string(), "application/json".to_string()),
            ("Authorization".to_string(), format!("Bearer {}", token)),
        ];

        let response = network.download(&self.skin_url, &headers)?;

        let skins: Vec<SkinResponse> = serde_json::from_slice(&response)
            .map_err(|e| AuthStepError::Parsing(format!("Failed to parse skins response: {}", e)))?;

        if let Some(skin) = skins.into_iter().find(|s| s.texture_key.as_deref() == Some("SKIN")) {
            data.minecraft_profile.skin = Skin {
                id: skin.id,
                url: skin.url,
                variant: skin.variant.unwrap_or_else(|| "classic".to_string()),
                data: Vec::new(),
            };
        }

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Minecraft skin".to_string(),
        ))
    }
}
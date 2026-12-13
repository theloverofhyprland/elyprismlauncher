// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::account_data::{AccountData, AccountTaskState, MinecraftProfile, Skin, Validity};
use crate::auth_step::{AuthStepError, AuthStepImpl, NetworkError, NetworkProvider};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct ProfileResponse {
    id: String,
    name: String,
    skins: Option<Vec<SkinResponse>>,
    capes: Option<Vec<CapeResponse>>,
}

#[derive(Debug, Deserialize)]
struct SkinResponse {
    id: String,
    state: String,
    url: String,
    variant: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CapeResponse {
    id: String,
    state: String,
    url: String,
    alias: Option<String>,
}

pub struct MinecraftProfileStep {
    profile_url: String,
}

impl MinecraftProfileStep {
    pub fn new() -> Self {
        Self {
            profile_url: "https://api.minecraftservices.com/minecraft/profile".to_string(),
        }
    }

    pub fn with_url(mut self, url: String) -> Self {
        self.profile_url = url;
        self
    }
}

impl Default for MinecraftProfileStep {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthStepImpl for MinecraftProfileStep {
    fn describe(&self) -> String {
        "Fetching the Minecraft profile.".to_string()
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

        let response = network.download(&self.profile_url, &headers)?;

        let profile_resp: ProfileResponse = serde_json::from_slice(&response)
            .map_err(|e| AuthStepError::Parsing(format!("Failed to parse profile response: {}", e)))?;

        let mut profile = MinecraftProfile::default();
        profile.id = profile_resp.id;
        profile.name = profile_resp.name;
        profile.validity = Validity::Certain;

        if let Some(skins) = profile_resp.skins {
            if let Some(skin) = skins.into_iter().find(|s| s.state == "ACTIVE") {
                profile.skin = Skin {
                    id: skin.id,
                    url: skin.url,
                    variant: skin.variant.unwrap_or_else(|| "classic".to_string()),
                    data: Vec::new(),
                };
            }
        }

        if let Some(capes) = profile_resp.capes {
            for cape in capes {
                if cape.state == "ACTIVE" {
                    profile.capes.insert(cape.id.clone(), crate::account_data::Cape {
                        id: cape.id,
                        url: cape.url,
                        alias: cape.alias.unwrap_or_default(),
                        data: Vec::new(),
                    });
                    if profile.current_cape.is_empty() {
                        profile.current_cape = cape.id;
                    }
                }
            }
        }

        data.minecraft_profile = profile;

        Err(AuthStepError::Finished(
            AccountTaskState::STATE_WORKING,
            "Got Minecraft profile".to_string(),
        ))
    }
}

impl MinecraftProfileStep {
    pub fn handle_not_found(&self, data: &mut AccountData) -> AuthStepError {
        data.minecraft_profile = MinecraftProfile::default();
        AuthStepError::Finished(AccountTaskState::STATE_WORKING, "Account has no Minecraft profile.".to_string())
    }
}
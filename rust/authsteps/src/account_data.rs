// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum Validity {
    None = 0,
    Assumed = 1,
    Certain = 2,
}

impl Default for Validity {
    fn default() -> Self {
        Validity::None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AccountType {
    MSA = 0,
    Ely = 1,
    Offline = 2,
}

impl Default for AccountType {
    fn default() -> Self {
        AccountType::MSA
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AccountState {
    Unchecked = 0,
    Offline = 1,
    Working = 2,
    Online = 3,
    Disabled = 4,
    Errored = 5,
    Expired = 6,
    Gone = 7,
}

impl Default for AccountState {
    fn default() -> Self {
        AccountState::Unchecked
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AccountTaskState {
    STATE_CREATED = 0,
    STATE_WORKING = 1,
    STATE_SUCCEEDED = 2,
    STATE_DISABLED = 3,
    STATE_FAILED_SOFT = 4,
    STATE_FAILED_HARD = 5,
    STATE_FAILED_GONE = 6,
    STATE_OFFLINE = 7,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub issue_instant: DateTime<Utc>,
    pub not_after: DateTime<Utc>,
    pub token: String,
    pub refresh_token: String,
    pub extra: HashMap<String, serde_json::Value>,
    pub validity: Validity,
    pub persistent: bool,
}

impl Default for Token {
    fn default() -> Self {
        Self {
            issue_instant: DateTime::<Utc>::MIN,
            not_after: DateTime::<Utc>::MIN,
            token: String::new(),
            refresh_token: String::new(),
            extra: HashMap::new(),
            validity: Validity::None,
            persistent: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skin {
    pub id: String,
    pub url: String,
    pub variant: String,
    pub data: Vec<u8>,
}

impl Default for Skin {
    fn default() -> Self {
        Self {
            id: String::new(),
            url: String::new(),
            variant: String::new(),
            data: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cape {
    pub id: String,
    pub url: String,
    pub alias: String,
    pub data: Vec<u8>,
}

impl Default for Cape {
    fn default() -> Self {
        Self {
            id: String::new(),
            url: String::new(),
            alias: String::new(),
            data: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftEntitlement {
    pub owns_minecraft: bool,
    pub can_play_minecraft: bool,
    pub validity: Validity,
}

impl Default for MinecraftEntitlement {
    fn default() -> Self {
        Self {
            owns_minecraft: false,
            can_play_minecraft: false,
            validity: Validity::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinecraftProfile {
    pub id: String,
    pub name: String,
    pub skin: Skin,
    pub current_cape: String,
    pub capes: HashMap<String, Cape>,
    pub validity: Validity,
}

impl Default for MinecraftProfile {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            skin: Skin::default(),
            current_cape: String::new(),
            capes: HashMap::new(),
            validity: Validity::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountData {
    pub account_type: AccountType,
    pub msa_client_id: String,
    pub msa_token: Token,
    pub user_token: Token,
    pub mojangservices_token: Token,
    pub yggdrasil_token: Token,
    pub minecraft_profile: MinecraftProfile,
    pub minecraft_entitlement: MinecraftEntitlement,
    pub validity: Validity,
    pub internal_id: String,
    pub error_string: String,
    pub network_error: i32,
    pub account_state: AccountState,
}

impl AccountData {
    pub fn access_token(&self) -> String {
        self.yggdrasil_token.token.clone()
    }

    pub fn profile_id(&self) -> String {
        self.minecraft_profile.id.clone()
    }

    pub fn profile_name(&self) -> String {
        self.minecraft_profile.name.clone()
    }

    pub fn last_error(&self) -> String {
        self.error_string.clone()
    }

    pub fn save_state(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or_default()
    }

    pub fn resume_state_from_v3(&mut self, data: serde_json::Value) -> bool {
        if let Ok(parsed) = serde_json::from_value(data) {
            *self = parsed;
            true
        } else {
            false
        }
    }
}
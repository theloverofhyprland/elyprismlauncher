// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

//! Rust port of `launcher/minecraft/auth/steps/*`
//!
//! Pure Rust implementation of the authentication step hierarchy.
//! Qt/C++ integration layer to be added separately.

mod account_data;
mod auth_step;
mod xbox_user_step;
mod xbox_authorization_step;
mod msa_step;
mod msa_device_code_step;
mod minecraft_profile_step;
mod minecraft_profile_step_ely;
mod entitlements_step;
mod get_skin_step;
mod launcher_login_step;
mod ely_yggdrasil_token_step;
mod ely_step;
mod ely_device_code_step;

pub use account_data::*;
pub use auth_step::*;
pub use xbox_user_step::*;
pub use xbox_authorization_step::*;
pub use msa_step::*;
pub use msa_device_code_step::*;
pub use minecraft_profile_step::*;
pub use minecraft_profile_step_ely::*;
pub use entitlements_step::*;
pub use get_skin_step::*;
pub use launcher_login_step::*;
pub use ely_yggdrasil_token_step::*;
pub use ely_step::*;
pub use ely_device_code_step::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_account_data_default() {
        let data = AccountData::default();
        assert_eq!(data.account_type, AccountType::MSA);
    }

    #[test]
    fn test_xbox_user_step_describe() {
        let step = XboxUserStep::new();
        assert_eq!(step.describe(), "Logging in as an Xbox user.");
    }

    #[test]
    fn test_msa_step_describe() {
        let step = MSAStep::new(false, String::new(), String::new(), String::new(), String::new());
        assert_eq!(step.describe(), "Logging in with Microsoft account.");
    }

    #[test]
    fn test_entitlements_step_describe() {
        let step = EntitlementsStep::new();
        assert_eq!(step.describe(), "Determining game ownership.");
    }

    #[test]
    fn test_get_skin_step_describe() {
        let step = GetSkinStep::new();
        assert_eq!(step.describe(), "Fetching the Minecraft skin.");
    }
}
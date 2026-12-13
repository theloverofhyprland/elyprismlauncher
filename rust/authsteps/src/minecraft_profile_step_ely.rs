// SPDX-FileCopyrightText: 2024
// SPDX-License-Identifier: GPL-3.0-only

use crate::minecraft_profile_step::MinecraftProfileStep;

pub struct MinecraftProfileStepEly {
    inner: MinecraftProfileStep,
}

impl MinecraftProfileStepEly {
    pub fn new() -> Self {
        Self {
            inner: MinecraftProfileStep::new().with_url("https://account.ely.by/api/mojang/services/minecraft/profile".to_string()),
        }
    }
}

impl Default for MinecraftProfileStepEly {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::auth_step::AuthStepImpl for MinecraftProfileStepEly {
    fn describe(&self) -> String {
        self.inner.describe()
    }

    fn perform(&mut self, data: &mut crate::account_data::AccountData, network: &dyn crate::auth_step::NetworkProvider) -> Result<(), crate::auth_step::AuthStepError> {
        self.inner.perform(data, network)
    }
}
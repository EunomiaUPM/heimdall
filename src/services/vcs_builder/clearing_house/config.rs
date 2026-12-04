/*
 * Copyright (C) 2026 - Universidad Politécnica de Madrid - UPM
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

use crate::config::traits::{ClHConfigTrait, IssueConfigTrait, RoleConfigTrait};
use crate::config::types::{AuthorityRole, ClHBuilderConfig};
use crate::config::CoreConfig;
use ymir_config::live::LiveView;
use crate::services::vcs_builder::BuilderConfigDefaultTrait;

pub struct ClearingHouseAuthorityConfig {
    clh_config: ClHBuilderConfig,
    role: AuthorityRole,
    /// The runtime label settings, when the process installed them.
    live_clh: Option<LiveView<Option<ClHBuilderConfig>>>,
}

impl RoleConfigTrait for ClearingHouseAuthorityConfig {
    fn get_role(&self) -> &AuthorityRole {
        &self.role
    }
}

impl BuilderConfigDefaultTrait for ClearingHouseAuthorityConfig {}

impl ClearingHouseAuthorityConfig {
    /// Reads the label settings from the runtime config.
    pub fn with_live_clh(mut self, clh: LiveView<Option<ClHBuilderConfig>>) -> Self {
        self.live_clh = Some(clh);
        self
    }

    /// The label settings in use: the runtime ones, else the file's.
    pub fn clh(&self) -> ClHBuilderConfig {
        self.live_clh
            .as_ref()
            .and_then(|live| live.get())
            .unwrap_or_else(|| self.clh_config.clone())
    }
}

impl ClHConfigTrait for ClearingHouseAuthorityConfig {
    fn get_clh_config(&self) -> &ClHBuilderConfig {
        &self.clh_config
    }
}

impl From<CoreConfig> for ClearingHouseAuthorityConfig {
    fn from(value: CoreConfig) -> Self {
        Self {
            clh_config: value.get_clh_config().clone(),
            role: value.get_role().clone(),
            live_clh: None,
        }
    }
}

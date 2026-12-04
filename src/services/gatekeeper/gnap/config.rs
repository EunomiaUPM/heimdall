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

use ymir_config::traits::{ApiConfigTrait, HostsConfigTrait, VerifyReqConfigTrait};
use ymir_config::live::LiveView;
use ymir_config::types::{CertConfig, CommonHostsConfig, RevocationUnknown, TrustMode};

use crate::config::traits::RoleConfigTrait;
use crate::config::types::AuthorityRole;
use crate::config::CoreConfig;

pub struct GnapConfig {
    hosts: CommonHostsConfig,
    role: AuthorityRole,
    api_path: String,
    // is_cert_allowed: bool,
    // auto_approve_cert: bool,
    /// The file's, or the runtime one.
    cert: LiveView<CertConfig>,
}

impl From<&CoreConfig> for GnapConfig {
    fn from(config: &CoreConfig) -> GnapConfig {
        GnapConfig {
            hosts: config.hosts().clone(),
            role: config.get_role().clone(),
            api_path: config.get_api_version(),
            // is_cert_allowed: config.is_cert_allowed(),
            // auto_approve_cert: config.auto_approve_cert(),
            cert: LiveView::fixed(config.verify_req_config().cert.clone()),
        }
    }
}

impl RoleConfigTrait for GnapConfig {
    fn get_role(&self) -> &AuthorityRole {
        &self.role
    }
}

impl HostsConfigTrait for GnapConfig {
    fn hosts(&self) -> &CommonHostsConfig {
        &self.hosts
    }
}

impl GnapConfig {
    pub fn get_api_path(&self) -> String {
        self.api_path.clone()
    }
    pub fn is_cert_allowed(&self) -> bool {
        self.cert.get().is_cert_allowed
    }
    pub fn auto_approve_cert(&self) -> bool {
        self.cert.get().auto_approve_cert
    }
    pub fn cert_mode(&self) -> TrustMode {
        self.cert.get().mode
    }
    pub fn revocation_unknown(&self) -> RevocationUnknown {
        self.cert.get().revocation_unknown
    }
    /// Reads the certificate settings from the runtime config.
    pub fn with_live_cert(mut self, cert: LiveView<CertConfig>) -> Self {
        self.cert = cert;
        self
    }
}

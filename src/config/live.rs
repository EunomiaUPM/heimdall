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

//! What can change at runtime in heimdall ([`HeimdallLive`]), installed once per process.

use std::sync::{Arc, OnceLock};

use arc_swap::ArcSwap;
use serde::{Deserialize, Serialize};
use ymir_config::live::Live;
use ymir_config::traits::VerifyReqConfigTrait;
use ymir_config::types::{CertConfig, TrustListConfig};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_vc::VcRequirement;

use crate::config::CoreConfig;
use crate::config::traits::IssueConfigTrait;
use crate::config::types::ClHBuilderConfig;

/// Heimdall's runtime config; the rest of [`CoreConfig`] needs a restart.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HeimdallLive {
    /// GNAP clients with a certificate (`verify_req_config.is_cert_allowed`, `auto_approve_cert`).
    pub cert: CertConfig,
    /// Credentials asked to participants (`verify_req_config.vcs_requested`).
    pub vcs_requested: Vec<VcRequirement>,
    /// What the label says (`issue_config.clh_config`); `None` when this role issues no label.
    pub clh_config: Option<ClHBuilderConfig>,
    /// Which services of the EU trusted lists are trust anchors (not in the config file).
    #[serde(default)]
    pub trust_list: TrustListConfig,
}

static LIVE: OnceLock<ArcSwap<HeimdallLive>> = OnceLock::new();

impl HeimdallLive {
    /// The values of the config file.
    pub fn from_config(config: &CoreConfig) -> Self {
        Self {
            cert: config.verify_req_config().cert.clone(),
            vcs_requested: config.get_requested_vcs().to_vec(),
            clh_config: config.issue_config().clh_config.clone(),
            trust_list: TrustListConfig::default(),
        }
    }

    pub fn validate(&self) -> Outcome<()> {
        let bad = |why: &str| Err(Errors::format(BadFormat::Received, why.to_string(), None));
        if self.cert.auto_approve_cert && !self.cert.is_cert_allowed {
            return bad("auto_approve_cert needs is_cert_allowed");
        }
        let list = &self.trust_list;
        if list.enabled && (!list.lotl_url.starts_with("https://") || list.countries.is_empty()) {
            return bad("trust_list needs an https LOTL URL and at least one country");
        }
        if list.enabled && list.service_types.is_empty() {
            return bad("trust_list needs at least one service type");
        }
        if let Some(clh) = &self.clh_config {
            if clh.engine_version.trim().is_empty() || clh.rules_version.trim().is_empty() {
                return bad("clh_config needs engine_version and rules_version");
            }
        }
        Ok(())
    }

    /// Installs it for the process (the composition); a second call keeps the first.
    pub fn install(value: HeimdallLive) -> Live<HeimdallLive> {
        Live::from_static(LIVE.get_or_init(|| ArcSwap::from_pointee(value)))
    }

    /// The installed one: `None` in tests.
    pub fn installed() -> Option<Live<HeimdallLive>> {
        LIVE.get().map(Live::from_static)
    }

    /// Snapshot of the installed one, if any.
    pub fn current() -> Option<Arc<HeimdallLive>> {
        Self::installed().map(|live| live.load())
    }
}

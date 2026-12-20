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

use serde::Serialize;
use ymir_events::{EventCategory, EventPayloadTrait, Topic};
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::VcTypeConfig;

use crate::services::events::EventAction;

/// A credential on its way, without its codes nor the credential itself.
#[derive(Serialize)]
pub struct IssuanceEvent {
    #[serde(skip)]
    action: EventAction,
    grant_id: String,
    subject_name: String,
    vc_type_config: Vec<VcTypeConfig>,
    issuer_did: String,
    credential_id: String,
    holder_did: Option<String>,
    /// Whether the credential has been signed and handed out.
    issued: bool,
}

impl IssuanceEvent {
    pub fn new(issuance: &issuance::Model, action: EventAction) -> Self {
        Self {
            action,
            grant_id: issuance.id.clone(),
            subject_name: issuance.subject_name.clone(),
            vc_type_config: issuance.vc_type_config.clone(),
            issuer_did: issuance.issuer_did.clone(),
            credential_id: issuance.credential_id.clone(),
            holder_did: issuance.build_ctx.holder_did.clone(),
            issued: issuance.credential.is_some(),
        }
    }
}

impl EventPayloadTrait for IssuanceEvent {
    const TOPIC: &'static str = "heimdall:issuance";
    const PAYLOAD_TYPE: &'static str = "heimdall.issuance.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }
}

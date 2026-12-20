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
use ymir_oid4vc::entities::received_verification as verification;
use ymir_oid4vc::verification::VerificationStatus;
use ymir_vc::types::VcRequirement;

use crate::services::events::EventAction;

/// A presentation asked for, without what was presented.
#[derive(Serialize)]
pub struct VerificationEvent {
    #[serde(skip)]
    action: EventAction,
    grant_id: String,
    holder: Option<String>,
    vc_types: Vec<VcRequirement>,
    status: VerificationStatus,
}

impl VerificationEvent {
    pub fn new(verification: &verification::Model, action: EventAction) -> Self {
        Self {
            action,
            grant_id: verification.grant_id.clone(),
            holder: verification.holder.clone(),
            vc_types: verification.vc_type.clone(),
            status: verification.status.clone(),
        }
    }
}

impl EventPayloadTrait for VerificationEvent {
    const TOPIC: &'static str = "heimdall:verification";
    const PAYLOAD_TYPE: &'static str = "heimdall.verification.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }
}

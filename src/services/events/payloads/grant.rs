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

use chrono::{DateTime, Utc};
use serde::Serialize;
use ymir_events::{EventCategory, EventPayloadTrait, Topic};
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;
use ymir_gnap::grant_request::GrantKind;
use ymir_vc::types::VcTypeConfig;

use crate::services::events::EventAction;

/// A request for credentials, without its tokens.
#[derive(Serialize)]
pub struct GrantEvent {
    #[serde(skip)]
    action: EventAction,
    grant_id: String,
    kind: GrantKind,
    participant_id: Option<String>,
    participant_nick: String,
    status: GrantStatus,
    vc_type_config: Option<Vec<VcTypeConfig>>,
    created_at: DateTime<Utc>,
    ended_at: Option<DateTime<Utc>>,
}

impl GrantEvent {
    pub fn new(grant: &grant::Model, action: EventAction) -> Self {
        Self {
            action,
            grant_id: grant.id.clone(),
            kind: grant.kind.clone(),
            participant_id: grant.participant_id.clone(),
            participant_nick: grant.participant_nick.clone(),
            status: grant.status.clone(),
            vc_type_config: grant.vc_type_config.clone(),
            created_at: grant.created_at,
            ended_at: grant.ended_at,
        }
    }
}

impl EventPayloadTrait for GrantEvent {
    const TOPIC: &'static str = "heimdall:grant";
    const PAYLOAD_TYPE: &'static str = "heimdall.grant.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }
}

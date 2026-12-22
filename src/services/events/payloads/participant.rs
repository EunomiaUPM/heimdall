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
use ymir_dataspace::entities::participant;
use ymir_events::{EventCategory, EventPayloadTrait, Topic};

use crate::services::events::EventAction;

/// A participant of the data space, as it is stored.
#[derive(Serialize)]
pub struct ParticipantEvent {
    #[serde(skip)]
    action: EventAction,
    #[serde(flatten)]
    participant: participant::Model,
}

impl ParticipantEvent {
    pub fn new(participant: &participant::Model, action: EventAction) -> Self {
        Self {
            action,
            participant: participant.clone(),
        }
    }
}

impl EventPayloadTrait for ParticipantEvent {
    const TOPIC: &'static str = "heimdall:participant";
    const PAYLOAD_TYPE: &'static str = "heimdall.participant.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }
}

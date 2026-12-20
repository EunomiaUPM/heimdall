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
use ymir_gnap::entities::received_interaction as interaction;

use crate::services::events::EventAction;

/// How a grant goes on with its client, without its nonces nor references.
#[derive(Serialize)]
pub struct InteractionEvent {
    #[serde(skip)]
    action: EventAction,
    grant_id: String,
    method: String,
    callback_uri: String,
}

impl InteractionEvent {
    pub fn new(interaction: &interaction::Model, action: EventAction) -> Self {
        Self {
            action,
            grant_id: interaction.grant_id.clone(),
            method: interaction.method.to_string(),
            callback_uri: interaction.callback_uri.clone(),
        }
    }
}

impl EventPayloadTrait for InteractionEvent {
    const TOPIC: &'static str = "heimdall:interaction";
    const PAYLOAD_TYPE: &'static str = "heimdall.interaction.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }
}

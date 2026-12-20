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

use std::sync::Arc;

use ymir_core::types::access::{RolePath, Visibility};
use ymir_events::{EventContext, EventPayloadTrait, EventSinkTrait, TypedEventSink};
use ymir_gnap::entities::received_grant as grant;
use ymir_oauth::Owner;

use super::payloads::CertificateEvent;

/// Publishes heimdall's events; one that fails is logged, never an error of the request.
pub struct EventsService {
    sink: Arc<dyn EventSinkTrait>,
}

impl EventsService {
    pub fn new(sink: Arc<dyn EventSinkTrait>) -> Self {
        Self { sink }
    }

    /// Publishes `event`, seen by the role that handles `grant`: a received grant has no author.
    pub async fn emit<P: EventPayloadTrait>(&self, grant: &grant::Model, event: &P) {
        let owner = Owner::team(grant.role.clone(), grant.visibility.clone());
        let ctx = EventContext::for_owner(owner).with_grant_id(&grant.id);
        self.sink.emit_or_warn(&ctx, event).await;
    }

    /// Before any grant exists: the role that handles grants sees it.
    pub async fn emit_certificate(&self, event: &CertificateEvent) {
        let owner = Owner::team(RolePath::root(), Visibility::Public);
        self.sink
            .emit_or_warn(&EventContext::for_owner(owner), event)
            .await;
    }
}

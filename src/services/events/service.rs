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

use ::events::{EventCategory, EventContext, EventPayload, EventSeverity, EventSinkTrait, Topic, TypedEventSink};
use async_trait::async_trait;
use serde::Serialize;
use serde_json::Value;
use ymir_data::entities::received::{grant, interaction, verification};
use ymir_data::entities::shared::{issuance, participant};
use ymir_core::types::oauth::RolePath;
use ymir_core::types::participants::Visibility;
use ymir_oauth::Owner;

use crate::services::gatekeeper::gatekeeper_trait::CertNotice;

use crate::data::entities::vc_status;

use super::{EventsTrait, GrantEvent, InteractionEvent, IssuanceEvent, VerificationEvent};
use crate::EVENT_PREFIX;

pub struct EventsService {
    sink: Arc<dyn EventSinkTrait>,
}

impl EventsService {
    pub fn new(sink: Arc<dyn EventSinkTrait>) -> Self {
        Self { sink }
    }

    /// A received grant has no author: the role that handles it, seen as it is.
    fn owner(grant: &grant::Model) -> Owner {
        Owner::team(grant.role.clone(), grant.visibility.clone())
    }

    /// Publishes `record` under `heimdall:<service>:<action>`, as the role handling `grant` sees it.
    async fn emit(&self, grant: &grant::Model, service: &str, action: &str, record: &impl Serialize) {
        let topic = format!("{EVENT_PREFIX}{service}:{action}");
        let event = match (Topic::new(&topic), serde_json::to_value(record)) {
            (Ok(topic), Ok(record)) => HeimdallEvent { topic, record },
            _ => {
                tracing::warn!("Failed to build event {topic}");
                return;
            }
        };
        let ctx = EventContext::for_owner(Self::owner(grant)).with_grant_id(&grant.id);
        if let Err(e) = self.sink.emit(&ctx, &event).await {
            tracing::warn!("Failed to emit event {topic}: {e}");
        }
    }
}

/// A heimdall record as it is, under its own topic.
#[derive(Serialize)]
struct HeimdallEvent {
    #[serde(skip)]
    topic: Topic,
    #[serde(flatten)]
    record: Value,
}

impl EventPayload for HeimdallEvent {
    const TOPIC: &'static str = "heimdall:record";
    const PAYLOAD_TYPE: &'static str = "heimdall.record.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.topic.clone()
    }
}

/// A heimdall record that warns: the same, at warning severity.
#[derive(Serialize)]
struct HeimdallWarning {
    #[serde(skip)]
    topic: Topic,
    #[serde(flatten)]
    record: Value,
}

impl EventPayload for HeimdallWarning {
    const TOPIC: &'static str = "heimdall:warning";
    const PAYLOAD_TYPE: &'static str = "heimdall.warning.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.topic.clone()
    }

    fn severity(&self) -> EventSeverity {
        EventSeverity::Warn
    }
}

#[async_trait]
impl EventsTrait for EventsService {
    async fn certificate(&self, action: &str, notice: &CertNotice) {
        let topic = format!("{EVENT_PREFIX}certificate:{action}");
        let event = match (Topic::new(&topic), serde_json::to_value(notice)) {
            (Ok(topic), Ok(record)) => HeimdallWarning { topic, record },
            _ => {
                tracing::warn!("Failed to build event {topic}");
                return;
            }
        };
        // Before any grant exists: the role that handles grants sees it.
        let ctx = EventContext::for_owner(Owner::team(RolePath::root(), Visibility::Public));
        if let Err(e) = self.sink.emit(&ctx, &event).await {
            tracing::warn!("Failed to emit event {topic}: {e}");
        }
    }

    async fn grant(&self, grant: &grant::Model, action: &str) {
        let payload = GrantEvent::from(grant);
        self.emit(grant, "grant", action, &payload).await;
    }

    async fn issuance(&self, grant: &grant::Model, issuance: &issuance::Model, action: &str) {
        let payload = IssuanceEvent::from(issuance);
        self.emit(grant, "issuance", action, &payload).await;
    }

    async fn interaction(
        &self,
        grant: &grant::Model,
        interaction: &interaction::Model,
        action: &str,
    ) {
        let payload = InteractionEvent::from(interaction);
        self.emit(grant, "interaction", action, &payload).await;
    }

    async fn verification(
        &self,
        grant: &grant::Model,
        verification: &verification::Model,
        action: &str,
    ) {
        let payload = VerificationEvent::from(verification);
        self.emit(grant, "verification", action, &payload).await;
    }

    async fn participant(
        &self,
        grant: &grant::Model,
        participant: &participant::Model,
        action: &str,
    ) {
        self.emit(grant, "participant", action, participant).await;
    }

    async fn vc_status(&self, grant: &grant::Model, status: &vc_status::Model, action: &str) {
        self.emit(grant, "vc_status", action, status).await;
    }
}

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
use ymir_events::{EventCategory, EventPayloadTrait, EventSeverity, Topic};

use crate::services::events::EventAction;
use crate::services::gatekeeper::CertNotice;

/// A client certificate accepted though not trusted, or refused: a warning.
#[derive(Serialize)]
pub struct CertificateEvent {
    #[serde(skip)]
    action: EventAction,
    #[serde(flatten)]
    notice: CertNotice,
}

impl CertificateEvent {
    pub fn new(notice: &CertNotice, action: EventAction) -> Self {
        Self {
            action,
            notice: notice.clone(),
        }
    }
}

impl EventPayloadTrait for CertificateEvent {
    const TOPIC: &'static str = "heimdall:certificate";
    const PAYLOAD_TYPE: &'static str = "heimdall.certificate.v1";
    const CATEGORY: EventCategory = EventCategory::AuditLifecycle;
    const CRATE_NAME: &'static str = "heimdall";

    fn topic(&self) -> Topic {
        self.action.topic(Self::TOPIC)
    }

    fn severity(&self) -> EventSeverity {
        EventSeverity::Warn
    }
}

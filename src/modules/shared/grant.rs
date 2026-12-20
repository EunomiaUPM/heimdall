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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

use async_trait::async_trait;
use chrono::Utc;
use ymir_core::errors::Outcome;
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;

use crate::services::events::EventAction;
use crate::services::events::payloads::GrantEvent;
use crate::services::{HasEvents, HasRepo};

/// How a grant changes, whoever changes it.
#[async_trait]
pub trait GrantModule: HasRepo + HasEvents + Send + Sync + 'static {
    /// Stores the grant in its new `status`, and when it ended if that ends it.
    async fn set_status(
        &self,
        mut grant: grant::Model,
        status: GrantStatus,
    ) -> Outcome<grant::Model> {
        if status == GrantStatus::Finalized {
            grant.ended_at = Some(Utc::now());
        }
        grant.status = status;
        let grant = self.repo().recv_grant().update(grant).await?;
        self.events()
            .emit(&grant, &GrantEvent::new(&grant, EventAction::Edit))
            .await;
        Ok(grant)
    }
}

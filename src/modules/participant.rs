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
use ymir_core::config::address::{AddressConfigTrait, HostSetConfigTrait, Transport};
use ymir_core::errors::Outcome;
use ymir_dataspace::ParticipantType;
use ymir_dataspace::entities::participant::Model;
use ymir_wallet_client::HasWallet;

use crate::services::{HasConfig, HasRepo};

#[async_trait]
pub trait ParticipantModule: HasRepo + HasWallet + HasConfig + Send + Sync + 'static {
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_all(&self) -> Outcome<Vec<Model>> {
        self.repo().participant().get_all(None, None).await
    }

    /// The authority itself is not stored as a participant, so its own DID answers `get_me`.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_by_id(&self, id: String) -> Outcome<Model> {
        let me = self.get_me();
        if id == me.participant_id {
            return Ok(me);
        }
        self.repo().participant().get_by_id(&id).await
    }

    fn get_me(&self) -> Model {
        let now = Utc::now();
        Model {
            participant_id: self.wallet().get_identity().get().did().id().to_string(),
            participant_nick: "Myself".to_string(),
            participant_type: ParticipantType::Authority,
            base_url: self.config().hosts().url(Transport::Http),
            saved_at: now,
            last_interaction: now,
            extra_fields: serde_json::json!({}),
        }
    }
}

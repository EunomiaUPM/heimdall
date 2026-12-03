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

use crate::services::{HasConfig, HasRepo};
use async_trait::async_trait;
use chrono::Utc;
use ymir_config::types::HostType;
use ymir_data::entities::shared::participant::Model;
use ymir_core::errors::Outcome;
use ymir_wallet_client::HasWallet;
use ymir_core::types::participants::ParticipantType;

#[async_trait]
pub trait ParticipantModule: HasRepo + HasWallet + HasConfig + Send + Sync + 'static {
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_all(&self) -> Outcome<Vec<Model>> {
        self.repo().participant().get_all(None, None).await
    }
    /// The authority itself is not stored as a participant, so its own DID answers `get_me`.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_by_id(&self, id: String) -> Outcome<Model> {
        let own = self.wallet().get_identity().read().await.did().id().to_string();
        if id == own {
            return self.get_me().await;
        }
        self.repo().participant().get_by_id(&id).await
    }
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_me(&self) -> Outcome<Model> {
        let lock = self.wallet().get_identity();
        let identity = lock.read().await;
        let now = Utc::now();
        Ok(Model {
            participant_id: identity.did().id().to_string(),
            participant_nick: "Myself".to_string(),
            participant_type: ParticipantType::Authority,
            base_url: self.config().get_host(HostType::Http),
            saved_at: now,
            last_interaction: now,
            extra_fields: serde_json::json!({}),
        })
    }
}

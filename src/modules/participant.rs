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

use std::collections::HashSet;

use async_trait::async_trait;
use chrono::{Duration, Utc};
use serde::Deserialize;
use ymir_core::config::address::{AddressConfigTrait, HostSetConfigTrait, Transport};
use ymir_core::errors::Outcome;
use ymir_dataspace::entities::participant::Model;
use ymir_dataspace::vc_types::PARTICIPANT;
use ymir_dataspace::{DspEndpoint, ListedParticipant, ParticipantType};
use ymir_wallet_client::HasWallet;

use crate::services::vc_builder::LIFETIME_DAYS;
use crate::services::{HasConfig, HasRepo};

#[async_trait]
pub trait ParticipantModule: HasRepo + HasWallet + HasConfig + Send + Sync + 'static {
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_all(&self) -> Outcome<Vec<Model>> {
        self.repo().participant().get_all(None, None).await
    }

    /// The participants whose membership is in force: not expired, revoked nor suspended.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_members(&self) -> Outcome<Vec<ListedParticipant>> {
        let since = Utc::now() - Duration::days(LIFETIME_DAYS);
        let members = self
            .repo()
            .vc_status()
            .holders_in_force(&PARTICIPANT, since)
            .await?;
        let members: HashSet<String> = members.into_iter().collect();
        let known = self.repo().participant().get_all(None, None).await?;
        Ok(known
            .into_iter()
            .filter(|participant| members.contains(&participant.participant_id))
            .map(listed)
            .collect())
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

/// What anyone sees of `participant`, with the DSP endpoint that the crawler found.
fn listed(participant: Model) -> ListedParticipant {
    let dsp = DspEndpoint::deserialize(&participant.extra_fields["dsp"]).ok();
    ListedParticipant {
        participant_id: participant.participant_id,
        participant_nick: participant.participant_nick,
        participant_type: participant.participant_type,
        base_url: participant.base_url,
        dsp,
    }
}

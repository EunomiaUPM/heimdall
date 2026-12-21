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

use crate::types::GrantResponseManager;
use serde::Serialize;
use ymir_config::types::TrustMode;
use async_trait::async_trait;
use axum::body::Bytes;
use axum::http::HeaderMap;
use ymir_data::entities::received::{grant, interaction};
use ymir_data::entities::shared::participant;
use ymir_core::errors::Outcome;
use ymir_core::types::participants::ParticipantType;
use ymir_gnap::grant_request::client::Client;
use ymir_gnap::grant_request::interact::InteractRequest;
use ymir_gnap::grant_request::GrantRequest;
use ymir_gnap::InteractionFinishResponse;

/// What came of the client certificate of a grant.
pub enum CertCheck {
    /// No certificate, or no trust check set up.
    None,
    Trusted,
    /// Accepted though not trusted: light mode, or strict with its revocation not checked and
    /// that accepted.
    Accepted(CertNotice),
    Refused(CertNotice),
}

/// Why a client certificate is not trusted, as the event says it.
#[derive(Serialize, Clone, Debug)]
pub struct CertNotice {
    pub subject: String,
    pub organization_identifier: Option<String>,
    pub reason: String,
    pub mode: TrustMode,
}

#[async_trait]
pub trait GateKeeperTrait: Send + Sync + 'static {
    /// The grant of a request; `participant_type` is what the client claims to be.
    fn build_grant_plan(
        &self,
        class_id: Option<String>,
        participant_type: ParticipantType,
    ) -> Outcome<grant::Plan>;
    fn build_interaction_plan(
        &self,
        id: &str,
        interact: Option<InteractRequest>,
        client: Client,
    ) -> Outcome<interaction::Plan>;
    /// The participant a credential was issued to, of the type its grant claimed.
    fn build_minion_plan(
        &self,
        holder: &str,
        nick: &str,
        base_url: &str,
        participant_type: ParticipantType,
    ) -> participant::Plan;
    fn validate_grant(&self, payload: &Bytes, headers: &HeaderMap) -> Outcome<GrantRequest>;

    fn validate_cont_req(
        &self,
        interaction: &interaction::Model,
        payload: &Bytes,
        headers: &HeaderMap,
    ) -> Outcome<()>;
    /// Whether a client certificate is trusted, by the mode of the runtime config.
    async fn check_cert(&self, grant_request: &GrantRequest) -> Outcome<CertCheck>;
    fn manage_grant(&self, interact: Option<&InteractRequest>) -> Outcome<GrantResponseManager>;
    async fn finish_interaction(
        &self,
        interaction: &interaction::Model,
        verification_result: Outcome<()>,
    ) -> Outcome<InteractionFinishResponse>;
}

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
use axum::body::Bytes;
use axum::http::HeaderMap;
use ymir_core::errors::Outcome;
use ymir_dataspace::ParticipantType;
use ymir_dataspace::entities::participant;
use ymir_gnap::entities::{received_grant as grant, received_interaction as interaction};
use ymir_gnap::finish::InteractionFinishResponse;
use ymir_gnap::grant_request::GrantRequest;
use ymir_gnap::grant_request::client::Client;
use ymir_gnap::grant_request::interact::InteractRequest;

use super::{CertCheck, GrantDecision};

#[async_trait]
pub trait GateKeeperTrait: Send + Sync + 'static {
    /// Reads a grant request and checks that its client signed it.
    fn validate_grant(&self, payload: &Bytes, headers: &HeaderMap) -> Outcome<GrantRequest>;

    /// Whether a client certificate is trusted, by the mode in use.
    async fn check_cert(&self, grant_request: &GrantRequest) -> Outcome<CertCheck>;

    /// How a grant goes on. Without a presentation, its client has to come with a certificate.
    fn decide(&self, grant_request: &GrantRequest) -> Outcome<GrantDecision>;

    fn build_grant_plan(&self, client: &Client) -> Outcome<grant::Plan>;

    fn build_interaction_plan(
        &self,
        id: &str,
        interact: Option<InteractRequest>,
        client: Client,
    ) -> Outcome<interaction::Plan>;

    /// Checks a continuation: its signature, its interaction and its token.
    fn validate_cont_req(
        &self,
        interaction: &interaction::Model,
        payload: &Bytes,
        headers: &HeaderMap,
    ) -> Outcome<()>;

    /// Tells the client how its interaction ended, the way it asked for.
    async fn finish_interaction(
        &self,
        interaction: &interaction::Model,
        result: Outcome<()>,
    ) -> Outcome<InteractionFinishResponse>;

    /// The participant a holder becomes once it has a credential: the nick and what else the
    /// client said of itself, from its grant.
    fn build_participant_plan(
        &self,
        holder: &str,
        grant: &grant::Model,
        participant_type: ParticipantType,
        callback: &str,
    ) -> participant::Plan;
}

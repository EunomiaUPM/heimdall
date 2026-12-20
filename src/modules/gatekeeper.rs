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

use async_trait::async_trait;
use axum::body::Bytes;
use axum::http::HeaderMap;
use ymir_core::errors::{Errors, Outcome};
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::{received_grant as grant, received_interaction as interaction};
use ymir_gnap::errors::GnapErrors;
use ymir_gnap::grant_request::{GrantRequest, GrantRequestKind};
use ymir_gnap::grant_response::{ErrorCode, GrantResponse};
use ymir_issuer::HasIssuer;
use ymir_oid4vc::entities::issuance;
use ymir_oid4vc::issuance::{BuildCtx, CredentialOfferPassing};
use ymir_vc::types::VcTypeConfig;
use ymir_verifier::HasVerifier;

use super::shared::GrantModule;
use crate::services::events::EventAction;
use crate::services::events::payloads::{
    CertificateEvent, GrantEvent, InteractionEvent, IssuanceEvent, VerificationEvent,
};
use crate::services::gatekeeper::{CertCheck, GrantDecision};
use crate::services::{HasConfig, HasGateKeeper};

#[async_trait]
pub trait GatekeeperModule:
    GrantModule + HasGateKeeper + HasVerifier + HasIssuer + HasConfig + Send + Sync + 'static
{
    #[tracing::instrument(level = "info", skip_all)]
    async fn manage_grant_req(&self, payload: Bytes, headers: HeaderMap) -> GrantResponse {
        self.open_grant(&payload, &headers)
            .await
            .unwrap_or_else(refused)
    }

    #[tracing::instrument(level = "info", skip_all)]
    async fn manage_cont_req(
        &self,
        cont_id: String,
        payload: Bytes,
        headers: HeaderMap,
    ) -> GrantResponse {
        self.continue_grant(&cont_id, &payload, &headers)
            .await
            .unwrap_or_else(refused)
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn open_grant(&self, payload: &Bytes, headers: &HeaderMap) -> Outcome<GrantResponse> {
        let request = self.gatekeeper().validate_grant(payload, headers)?;
        self.require_cert(&request).await?;
        let decision = self.gatekeeper().decide(&request)?;

        let opened = self.save_grant(request).await?;
        match decision {
            GrantDecision::AskPresentation => self.ask_presentation(&opened).await,
            GrantDecision::Approve => self.approve(opened.grant, opened.issuance).await,
            GrantDecision::Wait => self.wait_for_operator(opened).await,
        }
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn continue_grant(
        &self,
        cont_id: &str,
        payload: &Bytes,
        headers: &HeaderMap,
    ) -> Outcome<GrantResponse> {
        let interaction = self
            .repo()
            .recv_interaction()
            .get_by_continuation_id(cont_id)
            .await?;
        self.gatekeeper()
            .validate_cont_req(&interaction, payload, headers)?;

        let id = &interaction.grant_id;
        let issuance = self.repo().issuance().get_by_id(id).await?;
        let grant = self.repo().recv_grant().get_by_id(id).await?;
        if grant.status == GrantStatus::Finalized {
            return Err(Errors::gnap(
                ErrorCode::InvalidContinuation,
                "The grant has ended",
            ));
        }
        self.approve(grant, issuance).await
    }

    /// Refuses a client certificate that is not good enough; an accepted one that is not trusted
    /// is only announced.
    async fn require_cert(&self, request: &GrantRequest) -> Outcome<()> {
        match self.gatekeeper().check_cert(request).await? {
            CertCheck::Absent | CertCheck::Trusted => Ok(()),
            CertCheck::Accepted(notice) => {
                self.events()
                    .emit_certificate(&CertificateEvent::new(&notice, EventAction::Accepted))
                    .await;
                Ok(())
            }
            CertCheck::Refused(notice) => {
                self.events()
                    .emit_certificate(&CertificateEvent::new(&notice, EventAction::Refused))
                    .await;
                Err(Errors::forbidden(format!(
                    "Client certificate not trusted: {}",
                    notice.reason
                )))
            }
        }
    }

    /// Stores the grant with what it asks for and how to go on with its client. It is born
    /// `Pending`.
    async fn save_grant(&self, request: GrantRequest) -> Outcome<OpenedGrant> {
        let requested = requested_credentials(request.kind)?;
        let client = request.client;
        let grant = self.gatekeeper().build_grant_plan(&client)?;

        let cert = client.key.material.cert_pem().map(str::to_string);
        let available = self.config().role().available_credentials();
        let issuance = self
            .issuer()
            .build_issuance_plan(
                &grant.role,
                &grant.id,
                BuildCtx::base(&grant.participant_nick, cert),
                requested,
                &available,
            )
            .await?;
        let interaction =
            self.gatekeeper()
                .build_interaction_plan(&grant.id, request.interact, client)?;

        let grant = grant::Plan {
            vc_type_config: Some(issuance.vc_type_config.clone()),
            ..grant
        };

        let grant = self.repo().recv_grant().create(grant).await?;
        self.events()
            .emit(&grant, &GrantEvent::new(&grant, EventAction::Create))
            .await;

        let issuance = self.repo().issuance().create(issuance).await?;
        self.events()
            .emit(&grant, &IssuanceEvent::new(&issuance, EventAction::Create))
            .await;

        let interaction = self.repo().recv_interaction().create(interaction).await?;
        self.events()
            .emit(
                &grant,
                &InteractionEvent::new(&interaction, EventAction::Create),
            )
            .await;

        Ok(OpenedGrant {
            grant,
            issuance,
            interaction,
        })
    }

    /// The grant stays `Pending`: its client has to present credentials.
    async fn ask_presentation(&self, opened: &OpenedGrant) -> Outcome<GrantResponse> {
        let OpenedGrant {
            grant, interaction, ..
        } = opened;
        let vcs = self.config().requested_vcs().get();

        let verification = self
            .verifier()
            .build_vp_plan(&grant.id, &vcs.vcs_requested)?;
        let verification = self.repo().recv_verification().create(verification).await?;
        self.events()
            .emit(
                grant,
                &VerificationEvent::new(&verification, EventAction::Create),
            )
            .await;

        let uri = self
            .verifier()
            .generate_verification_uri(&verification)
            .await?;
        Ok(interaction.pending_response(uri))
    }

    /// `Processing`: someone decides out of band, with nothing for the client to do.
    async fn wait_for_operator(&self, opened: OpenedGrant) -> Outcome<GrantResponse> {
        self.set_status(opened.grant, GrantStatus::Processing)
            .await?;
        Ok(opened.interaction.processing_response())
    }

    /// Approves the grant and offers its credentials to the client's wallet.
    async fn approve(
        &self,
        grant: grant::Model,
        issuance: issuance::Model,
    ) -> Outcome<GrantResponse> {
        self.set_status(grant, GrantStatus::Approved).await?;

        let offer = self.issuer().get_cred_offer_data(&issuance);
        let uri = self
            .issuer()
            .generate_issuing_uri(CredentialOfferPassing::ByValue(offer))?;
        Ok(GrantResponse::vc_approved(uri, issuance.vc_type_config))
    }
}

/// A grant just stored, with what it asks for and how to go on with its client.
pub struct OpenedGrant {
    grant: grant::Model,
    issuance: issuance::Model,
    interaction: interaction::Model,
}

fn requested_credentials(kind: GrantRequestKind) -> Outcome<Vec<VcTypeConfig>> {
    match kind {
        GrantRequestKind::CredentialRequest { credential_request } => {
            Ok(credential_request.credential_configurations)
        }
        GrantRequestKind::AccessToken { .. } => Err(Errors::gnap(
            ErrorCode::InvalidRequest,
            "This Authority issues credentials, not access tokens",
        )),
    }
}

/// An error, as its GNAP code.
fn refused(e: Errors) -> GrantResponse {
    e.log();
    GrantResponse::error(ErrorCode::from(&e))
}

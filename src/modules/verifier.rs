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
use chrono::Utc;
use tracing::warn;
use ymir_core::errors::{Errors, Outcome};
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;
use ymir_gnap::finish::InteractionFinishResponse;
use ymir_oid4vc::entities::received_verification as verification;
use ymir_oid4vc::verification::{DirectPostPayload, VerificationStatus};
use ymir_verifier::HasVerifier;

use super::shared::GrantModule;
use crate::errors::RequestErrors;
use crate::services::HasGateKeeper;
use crate::services::events::EventAction;
use crate::services::events::payloads::{IssuanceEvent, VerificationEvent};

#[async_trait]
pub trait VerifierModule:
    GrantModule + HasGateKeeper + HasVerifier + Send + Sync + 'static
{
    /// Signed Request Object of the verification opened with `state` (OpenID4VP 1.0
    /// `request_uri`), echoing the wallet's `wallet_nonce`, if any.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn request_object(&self, state: String, wallet_nonce: Option<String>) -> Outcome<String> {
        let verification = self.repo().recv_verification().get_by_state(&state).await?;
        self.verifier()
            .request_object(&verification, wallet_nonce)
            .await
    }
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn verify(
        &self,
        state: String,
        payload: DirectPostPayload,
    ) -> Outcome<InteractionFinishResponse> {
        let mut verification = self.repo().recv_verification().get_by_state(&state).await?;
        if verification.status != VerificationStatus::Pending {
            return Err(Errors::already_answered(verification.grant_id));
        }
        let result = self.check_answer(&mut verification, payload).await;
        if let Err(e) = &result {
            warn!("Presentation for {state} rejected: {}", e.reason());
        }

        let id = &verification.grant_id;
        let grant = self.repo().recv_grant().get_by_id(id).await?;
        let interaction = self
            .repo()
            .recv_interaction()
            .get_latest_by_grant(id)
            .await?;

        self.save_answer(&grant, verification).await?;
        if result.is_err() {
            self.set_status(grant, GrantStatus::Finalized).await?;
        }
        self.gatekeeper()
            .finish_interaction(&interaction, result)
            .await
    }

    /// Verifies what the wallet presents, or takes note of its refusal. `verification` ends
    /// either way.
    async fn check_answer(
        &self,
        verification: &mut verification::Model,
        payload: DirectPostPayload,
    ) -> Outcome<()> {
        if let Some(vp_token) = payload.vp_token() {
            self.verifier().verify_all(verification, vp_token).await?;
            return Ok(());
        }
        verification.ended_at = Some(Utc::now());
        verification.status = VerificationStatus::Refused;
        Err(payload
            .refusal()
            .unwrap_or_else(|| Errors::forbidden("no presentation")))
    }

    /// Stores the verification, and its holder and credentials in the issuance they are for.
    async fn save_answer(
        &self,
        grant: &grant::Model,
        verification: verification::Model,
    ) -> Outcome<()> {
        let verification = self.repo().recv_verification().update(verification).await?;
        self.events()
            .emit(
                grant,
                &VerificationEvent::new(&verification, EventAction::Edit),
            )
            .await;

        let mut issuance = self.repo().issuance().get_by_id(&grant.id).await?;
        issuance.build_ctx.holder_did = verification.holder.clone();
        issuance.build_ctx.vcs = verification.vcs.0.clone();
        let issuance = self.repo().issuance().update(issuance).await?;
        self.events()
            .emit(grant, &IssuanceEvent::new(&issuance, EventAction::Edit))
            .await;
        Ok(())
    }
}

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
use ymir_core::errors::{Errors, OrNoneExt, Outcome};
use ymir_core::utils::require_field;
use ymir_dataspace::ParticipantType;
use ymir_dataspace::vc_types::participant_type;
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;
use ymir_oid4vc::issuance::metadata::{AuthServerMetadata, IssuerMetadata, OidcGrantType};
use ymir_oid4vc::issuance::{
    CredentialOffer, CredentialRequest, CredentialResponse, NonceResponse, TokenRequest,
    TokenResponse,
};
use ymir_vc::vcs::EncodedVc;

use super::shared::{CredentialModule, GrantModule};
use crate::services::events::EventAction;
use crate::services::events::payloads::{IssuanceEvent, ParticipantEvent};
use crate::services::{DspCrawler, HasGateKeeper};

#[async_trait]
pub trait IssuerModule:
    CredentialModule + GrantModule + HasGateKeeper + Send + Sync + 'static
{
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_cred_offer_data(&self, id: &str) -> Outcome<CredentialOffer> {
        let model = self.repo().issuance().get_by_id(id).await?;
        Ok(self.issuer().get_cred_offer_data(&model))
    }
    #[tracing::instrument(level = "info", skip_all)]
    fn issuer_metadata(&self) -> IssuerMetadata {
        let vcs = self.config().role().available_credentials();
        self.issuer().get_issuer_metadata(&vcs)
    }

    #[tracing::instrument(level = "info", skip_all)]
    fn oauth_server_metadata(&self) -> AuthServerMetadata {
        self.issuer().get_oauth_server_data()
    }

    /// A fresh `c_nonce` for the wallet's proof (OID4VCI 1.0 Nonce Endpoint).
    fn nonce(&self) -> NonceResponse {
        NonceResponse {
            c_nonce: self.issuer().new_nonce(),
        }
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_token(&self, payload: TokenRequest) -> Outcome<TokenResponse> {
        match payload.grant_type {
            OidcGrantType::PreAuthorizedCode => {
                let issuance = self
                    .repo()
                    .issuance()
                    .get_by_pre_auth_code(&payload.pre_authorized_code)
                    .await
                    .or_none()?
                    .ok_or_else(|| Errors::forbidden("pre_auth_code does not match"))?;
                let spent = self
                    .repo()
                    .issuance()
                    .spend_code(&issuance.id, Utc::now())
                    .await?;
                if !spent {
                    return Err(Errors::forbidden("pre_auth_code was already used"));
                }
                Ok(self.issuer().get_token(&issuance))
            }
            OidcGrantType::AuthorizationCode
            | OidcGrantType::RefreshToken
            | OidcGrantType::ClientCredentials
            | OidcGrantType::Other(_) => Err(Errors::not_impl("unsupported grant type")),
        }
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn get_credential(
        &self,
        payload: CredentialRequest,
        token: String,
    ) -> Outcome<CredentialResponse> {
        let mut issuance = self.repo().issuance().get_by_token(&token).await?;
        // With several offered, the token still serves for the others.
        if issuance.credential.is_some() && issuance.vc_type_config.len() == 1 {
            return Err(Errors::forbidden("token was already used"));
        }
        let valid = self
            .issuer()
            .validate_cred_req(&issuance, payload, &token)
            .await?;
        let holder = valid.holder.id();
        issuance.build_ctx.holder_did = Some(holder.to_string());
        let issuance = self.make_credential(issuance, &valid.config).await?;
        let implied = issuance
            .vc_type_config
            .iter()
            .find_map(|config| participant_type(config.vc_type()));

        let grant = self.repo().recv_grant().get_by_id(&issuance.id).await?;
        self.events()
            .emit(&grant, &IssuanceEvent::new(&issuance, EventAction::Edit))
            .await;
        self.register_holder(&grant, holder, implied).await?;
        self.set_status(grant, GrantStatus::Finalized).await?;

        let jwt = require_field(issuance.credential, "credential")?;
        Ok(CredentialResponse::synchronous(vec![EncodedVc::jwt(jwt)]))
    }

    /// Whoever got a credential is a participant from now on, with its DSP versions asked for in
    /// the background. Of the type its credentials make it (`implied`), else the one it had; an
    /// `Agent` if it is new.
    async fn register_holder(
        &self,
        grant: &grant::Model,
        holder: &str,
        implied: Option<ParticipantType>,
    ) -> Outcome<()> {
        let interaction = self
            .repo()
            .recv_interaction()
            .get_latest_by_grant(&grant.id)
            .await?;
        let known = self.repo().participant().get_by_id(holder).await;
        let known = known.or_none()?;
        let participant_type = implied
            .or_else(|| {
                known
                    .as_ref()
                    .map(|participant| participant.participant_type.clone())
            })
            .unwrap_or(ParticipantType::Agent);
        let participant = self.gatekeeper().build_participant_plan(
            holder,
            grant,
            participant_type,
            &interaction.callback_uri,
        );
        let known = known.is_some();
        let participant = self.repo().participant().force_update(participant).await?;
        let action = match known {
            true => EventAction::Edit,
            false => EventAction::Create,
        };
        self.events()
            .emit(grant, &ParticipantEvent::new(&participant, action))
            .await;

        let crawler = DspCrawler::new(self.repo());
        tokio::spawn(async move { crawler.crawl(participant).await });
        Ok(())
    }
}

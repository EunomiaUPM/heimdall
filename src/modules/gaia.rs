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

//! Gaia-X compliance by plain POST (Loire's compliance API, Danube extensions): a presentation
//! in, a compliance credential out, recorded like any other request.

use async_trait::async_trait;
use chrono::Utc;
use tracing::warn;
use uuid::Uuid;
use ymir_data::entities::received::{grant, verification};
use ymir_data::entities::shared::issuance;
use ymir_core::errors::{Errors, Outcome};
use ymir_verifier::validators::{PresentedVc, check_bindings, validate_vp_holder, verify_vc};
use ymir_issuer::HasIssuer;
use ymir_wallet_client::HasWallet;
use ymir_crypto::dids::Did;
use ymir_gnap::grant_request::GrantKind;
use ymir_gnap::GrantStatus;
use ymir_core::types::participants::{ParticipantType, Visibility};
use ymir_crypto::jwt::{Jwt, JwtHeaderTrait};
use ymir_core::types::oauth::RolePath;
use ymir_oid4vc::issuance::build_ctx::BuildCtx;
use ymir_vc::{VcPayload, VcRequirement, VcType, VcTypeConfig};
use ymir_oid4vc::verification::VerificationStatus;
use ymir_vc::vps::VpPayload;
use ymir_crypto::capabilities::Verifier;

use crate::data::entities::vc_status;
use crate::modules::{issued_types, status_entries};
use crate::services::{HasConfig, HasEvents, HasRepo, HasVcBuilder};
use ymir_gaiax::vc_types as gx;

#[async_trait]
pub trait GaiaModule:
    HasIssuer + HasRepo + HasVcBuilder + HasWallet + HasEvents + HasConfig + Send + Sync + 'static
{
    /// Issues `vc_type` (a compliance credential this role issues) over the presentation
    /// `vp_token`; `vcid` names it.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn gaia_compliance(
        &self,
        vc_type: VcTypeConfig,
        vcid: Option<String>,
        vp_token: &str,
    ) -> Outcome<String> {
        let issued = self.vc_builder().get_role().available_credentials();
        if ![gx::LABEL, gx::PARTICIPANT_COMPLIANCE].contains(vc_type.vc_type())
            || !issued.contains(vc_type.vc_type())
        {
            return Err(Errors::forbidden(format!("{vc_type} is not issued here")));
        }
        let vp = Jwt::<VpPayload>::parse(vp_token)?;
        let claimed = vp.kid()?.did().id().to_string();
        // let requested = self.config().get_requested_vcs().to_vec();
        let requested = self.requested_vcs();
        let own = self.wallet().get_identity().read().await.did().id().to_string();

        let mut grant = self
            .repo()
            .recv_grant()
            .create(grant::Plan {
                id: Uuid::new_v4().to_string(),
                role: RolePath::root(),
                visibility: Visibility::Public,
                participant_nick: claimed.clone(),
                participant_type: ParticipantType::Agent,
                vc_type_config: Some(vec![vc_type.clone()]),
                kind: GrantKind::CredentialRequest,
            })
            .await?;
        let mut issuance = self
            .repo()
            .issuance()
            .create(issuance::Plan {
                role: grant.role.clone(),
                id: grant.id.clone(),
                subject_name: claimed.clone(),
                vc_type_config: vec![vc_type.clone()],
                aud: own.clone(),
                issuer_did: own.clone(),
                build_ctx: BuildCtx::base(claimed.clone(), None),
            })
            .await?;
        let mut ver = self
            .repo()
            .recv_verification()
            .create(verification::Plan {
                grant_id: grant.id.clone(),
                audience: own,
                vc_type: requested.clone(),
            })
            .await?;
        self.events().grant(&grant, "create").await;
        self.events().issuance(&grant, &issuance, "create").await;
        self.events().verification(&grant, &ver, "create").await;

        let result = verify_standalone(vp, &requested).await;
        ver.vpt = Some(vp_token.to_string());
        ver.ended_at = Some(Utc::now());
        match &result {
            Ok((holder, vcs)) => {
                ver.status = VerificationStatus::Verified;
                ver.holder = Some(holder.id().to_string());
                ver.vcs = vcs.clone();
            }
            Err(e) => {
                warn!("Gaia-X presentation rejected: {}", e.reason());
                ver.status = VerificationStatus::Failed;
            }
        }
        let ver = self.repo().recv_verification().update(ver).await?;
        self.events().verification(&grant, &ver, "edit").await;

        let built = match result {
            Ok((holder, vcs)) => {
                if let Some(name) = legal_name(&vcs) {
                    grant.participant_nick = name.clone();
                    issuance.subject_name = name.clone();
                    issuance.build_ctx.subject_name = name;
                }
                issuance.build_ctx.holder_did = Some(holder.id().to_string());
                issuance.build_ctx.vcs = vcs;
                if let Some(vcid) = vcid {
                    issuance.credential_id = vcid;
                }
                self.sign(&mut issuance, vc_type).await
            }
            Err(e) => Err(e),
        };

        grant.status = GrantStatus::Finalized;
        grant.ended_at = Some(Utc::now());
        let grant = self.repo().recv_grant().update(grant).await?;
        self.events().grant(&grant, "edit").await;
        let vc_jwt = built?;
        let issuance = self.repo().issuance().get_by_id(&grant.id).await?;
        self.events().issuance(&grant, &issuance, "edit").await;
        Ok(vc_jwt)
    }

    /// Builds the credential of `issuance`, with its status entry, signs and stores it.
    async fn sign(&self, issuance: &mut issuance::Model, vc_type: VcTypeConfig) -> Outcome<String> {
        let holder = issuance.build_ctx.holder_did.clone().unwrap_or_default();
        let mut claims = self.vc_builder().build_vc(issuance, vc_type)?;
        let status = self
            .repo()
            .vc_status()
            .allocate(vc_status::Plan {
                credential_id: issuance.credential_id.clone(),
                issuance_id: issuance.id.clone(),
                vc_type: issued_types(claims.vc_doc()),
                holder_did: holder,
                subject_name: issuance.subject_name.clone(),
            })
            .await?;
        claims.vc_doc_mut().credential_status =
            Some(status_entries(&*self.config(), status.list_no, status.idx));
        let vc_jwt = self.issuer().sign_claims(&claims).await?.as_str().to_string();
        issuance.credential = Some(vc_jwt.clone());
        self.repo().issuance().update(issuance.clone()).await?;
        Ok(vc_jwt)
    }
}

/// The `name` of the presented legal person, to show the request by it instead of a DID.
fn legal_name(vcs: &[String]) -> Option<String> {
    vcs.iter().find_map(|jwt| {
        let jwt = Jwt::<VcPayload>::parse(jwt).ok()?;
        let doc = jwt.unverified_claims().vc_doc();
        if !doc.r#type.as_slice().iter().any(|t| t == "gx:LegalPerson") {
            return None;
        }
        doc.credential_subject.get("name")?.as_str().map(str::to_string)
    })
}

/// A presentation on its own (no `aud` nor `nonce`): signed by its holder, not expired, with an
/// `id`, its credentials valid and tied to the holder, and one for each `requested` credential.
async fn verify_standalone(
    vp: Jwt<VpPayload>,
    requested: &[VcRequirement],
) -> Outcome<(Did, Vec<String>)> {
    let vp = Verifier::verify_enveloped(vp, None).await?;
    validate_vp_holder(&vp)?;
    if vp.claims().exp().is_some_and(|exp| exp < Utc::now().timestamp()) {
        return Err(Errors::forbidden("The presentation has expired"));
    }
    if vp.claims().vp_doc().id.is_empty() {
        return Err(Errors::forbidden("The presentation has no id"));
    }
    let holder = vp.kid()?.did().clone();

    let jwts = vp.claims().vp_doc().credential_jwts()?;
    let mut presented: Vec<PresentedVc> = Vec::with_capacity(jwts.len());
    for jwt in &jwts {
        presented.push(verify_vc(jwt, &holder).await?);
    }
    check_bindings(&presented)?;
    let types: Vec<VcType> = presented
        .iter()
        .flat_map(|p| p.types())
        .map(|t| {
            let Ok(t) = t.parse::<VcType>();
            t
        })
        .collect();
    if let Some(wanted) = requested.iter().find(|wanted| !wanted.is_met_by(&types)) {
        return Err(Errors::forbidden(format!("Missing required credential: {wanted}")));
    }
    Ok((holder, jwts))
}

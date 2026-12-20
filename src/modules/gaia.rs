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
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::{RolePath, Visibility};
use ymir_core::utils::require_field;
use ymir_crypto::capabilities::Verifier;
use ymir_crypto::jwt::{Jwt, JwtCheck, JwtHeaderTrait};
use ymir_gaiax::vc_types as gx;
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;
use ymir_gnap::grant_request::GrantKind;
use ymir_oid4vc::entities::{issuance, received_verification as verification};
use ymir_oid4vc::issuance::BuildCtx;
use ymir_oid4vc::verification::VerificationStatus;
use ymir_vc::types::{VcRequirement, VcType, VcTypeConfig};
use ymir_vc::vcs::{VcClaimsExt, VcPayload};
use ymir_vc::vps::{VpClaimsExt, VpPayload};
use ymir_verifier::validations::{PresentedVc, check_bindings, validate_vp_holder, verify_vc};
use ymir_wallet_client::HasWallet;

use super::shared::{CredentialModule, GrantModule};
use crate::services::events::EventAction;
use crate::services::events::payloads::{GrantEvent, IssuanceEvent, VerificationEvent};

#[async_trait]
pub trait GaiaModule: CredentialModule + GrantModule + HasWallet + Send + Sync + 'static {
    /// Issues `vc_type` (a compliance credential this role issues) over the presentation
    /// `vp_token`; `vcid` names it.
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn gaia_compliance(
        &self,
        vc_type: VcTypeConfig,
        vcid: Option<String>,
        vp_token: &str,
    ) -> Outcome<String> {
        let issued = self.config().role().available_credentials();
        if ![gx::LABEL, gx::PARTICIPANT_COMPLIANCE].contains(vc_type.vc_type())
            || !issued.contains(vc_type.vc_type())
        {
            return Err(Errors::forbidden(format!("{vc_type} is not issued here")));
        }
        let vp = Jwt::<VpPayload>::parse(vp_token)?;
        let claimed = vp.kid()?.did().id().to_string();
        let requested = self.config().requested_vcs().get().vcs_requested.clone();
        let own = self.wallet().get_identity().get().did().id().to_string();

        let mut grant = self
            .repo()
            .recv_grant()
            .create(grant::Plan {
                id: Uuid::new_v4().to_string(),
                role: RolePath::root(),
                visibility: Visibility::Public,
                participant_nick: claimed.clone(),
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
        self.events()
            .emit(&grant, &GrantEvent::new(&grant, EventAction::Create))
            .await;
        self.events()
            .emit(&grant, &IssuanceEvent::new(&issuance, EventAction::Create))
            .await;
        self.events()
            .emit(&grant, &VerificationEvent::new(&ver, EventAction::Create))
            .await;

        let result = verify_standalone(vp, &requested).await;
        ver.vpt = Some(vp_token.to_string());
        ver.ended_at = Some(Utc::now());
        match &result {
            Ok(presented) => {
                ver.status = VerificationStatus::Verified;
                ver.holder = Some(presented.holder.clone());
                ver.vcs = presented.vcs.clone();
            }
            Err(e) => {
                warn!("Gaia-X presentation rejected: {}", e.reason());
                ver.status = VerificationStatus::Failed;
            }
        }
        let ver = self.repo().recv_verification().update(ver).await?;
        self.events()
            .emit(&grant, &VerificationEvent::new(&ver, EventAction::Edit))
            .await;

        let made = match result {
            Ok(presented) => {
                if let Some(name) = legal_name(&presented.vcs) {
                    grant.participant_nick = name.clone();
                    issuance.subject_name = name.clone();
                    issuance.build_ctx.subject_name = name;
                }
                issuance.build_ctx.holder_did = Some(presented.holder);
                issuance.build_ctx.vcs = presented.vcs;
                if let Some(vcid) = vcid {
                    issuance.credential_id = vcid;
                }
                self.make_credential(issuance, &vc_type).await
            }
            Err(e) => Err(e),
        };

        let grant = self.set_status(grant, GrantStatus::Finalized).await?;
        let issuance = made?;
        self.events()
            .emit(&grant, &IssuanceEvent::new(&issuance, EventAction::Edit))
            .await;
        require_field(issuance.credential, "credential")
    }
}

/// What a presentation on its own leaves: who holds it and its credentials.
struct Presented {
    holder: String,
    vcs: Vec<String>,
}

/// The `name` of the presented legal person, to show the request by it instead of a DID.
fn legal_name(vcs: &[String]) -> Option<String> {
    vcs.iter().find_map(|jwt| {
        let jwt = Jwt::<VcPayload>::parse(jwt).ok()?;
        let doc = jwt.unverified_claims().vc_doc();
        if !doc.r#type.as_slice().iter().any(|t| t == "gx:LegalPerson") {
            return None;
        }
        doc.credential_subject
            .get("name")?
            .as_str()
            .map(str::to_string)
    })
}

/// A presentation on its own (no `aud` nor `nonce`): signed by its holder, not expired, with an
/// `id`, its credentials valid and tied to the holder, and one for each `requested` credential.
async fn verify_standalone(vp: Jwt<VpPayload>, requested: &[VcRequirement]) -> Outcome<Presented> {
    let vp = Verifier::verify_enveloped(vp, JwtCheck::did(None)).await?;
    validate_vp_holder(&vp)?;
    if vp
        .claims()
        .exp()
        .is_some_and(|exp| exp < Utc::now().timestamp())
    {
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
        return Err(Errors::forbidden(format!(
            "Missing required credential: {wanted}"
        )));
    }
    Ok(Presented {
        holder: holder.id().to_string(),
        vcs: jwts,
    })
}

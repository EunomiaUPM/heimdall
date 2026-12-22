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
use ymir_core::errors::{Errors, OrNoneExt, Outcome};
use ymir_core::types::access::{RolePath, Visibility};
use ymir_core::utils::require_field;
use ymir_crypto::Verified;
use ymir_crypto::capabilities::Verifier;
use ymir_crypto::dids::Did;
use ymir_crypto::jwt::{Jwt, JwtCheck, JwtHeaderTrait};
use ymir_gaiax::vc_types as gx;
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant as grant;
use ymir_gnap::grant_request::GrantKind;
use ymir_oid4vc::entities::{issuance, received_verification as verification};
use ymir_oid4vc::issuance::BuildCtx;
use ymir_oid4vc::verification::{PresentedVcs, VerificationStatus};
use ymir_vc::types::{VcRequirement, VcType, VcTypeConfig};
use ymir_vc::vcs::{VcClaimsExt, VcPayload};
use ymir_vc::vps::{VpClaimsExt, VpPayload};
use ymir_verifier::validations::{PresentedVc, check_bindings, validate_vp_holder, verify_vc};
use ymir_wallet_client::HasWallet;

use super::shared::{CredentialModule, GrantModule};
use crate::config::GaiaCompliance;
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
        self.ensure_compliance(&vc_type)?;
        let vp = verify_holder(vp_token).await?;
        self.ensure_admitted(vp.kid()?.did()).await?;
        let requested = self.config().requested_vcs().get().vcs_requested.clone();

        let OpenedRequest {
            mut grant,
            issuance,
            verification,
        } = self
            .open_request(&vc_type, vp.kid()?.did(), &requested)
            .await?;
        let presented = verify_credentials(&vp, &requested).await;
        self.close_verification(&grant, verification, &vp, &presented)
            .await?;

        let made = match presented {
            Ok(vcs) => {
                if let Some(name) = legal_name(&vcs) {
                    grant.participant_nick = name;
                }
                self.issue_over(vcs, issuance, &vc_type, vcid).await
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

    fn ensure_compliance(&self, vc_type: &VcTypeConfig) -> Outcome<()> {
        let issued = self.config().role().available_credentials();
        let asked = vc_type.vc_type();
        if [gx::LABEL, gx::PARTICIPANT_COMPLIANCE].contains(asked) && issued.contains(asked) {
            return Ok(());
        }
        Err(Errors::forbidden(format!("{vc_type} is not issued here")))
    }

    /// Whether the config lets `holder` ask.
    async fn ensure_admitted(&self, holder: &Did) -> Outcome<()> {
        if self.config().gaia_compliance() == GaiaCompliance::Open {
            return Ok(());
        }
        let participant = self.repo().participant().get_by_id(holder.id()).await;
        match participant.or_none()? {
            Some(_) => Ok(()),
            None => Err(Errors::forbidden("Only for the participants of heimdall")),
        }
    }

    /// Records the request of `holder`, whose signature is already checked.
    async fn open_request(
        &self,
        vc_type: &VcTypeConfig,
        holder: &Did,
        requested: &[VcRequirement],
    ) -> Outcome<OpenedRequest> {
        let holder = holder.id().to_string();
        let own = self.wallet().get_identity().get().did().id().to_string();
        let grant = grant::Plan {
            id: Uuid::new_v4().to_string(),
            role: RolePath::root(),
            visibility: Visibility::Public,
            participant_nick: holder.clone(),
            extra_fields: None,
            vc_type_config: Some(vec![vc_type.clone()]),
            kind: GrantKind::CredentialRequest,
        };
        let mut build_ctx = BuildCtx::base(holder.clone(), None);
        build_ctx.holder_did = Some(holder.clone());
        let issuance = issuance::Plan {
            role: grant.role.clone(),
            id: grant.id.clone(),
            subject_name: holder,
            vc_type_config: vec![vc_type.clone()],
            aud: own.clone(),
            issuer_did: own.clone(),
            build_ctx,
        };
        let verification = verification::Plan {
            grant_id: grant.id.clone(),
            audience: own,
            vc_type: requested.to_vec(),
        };

        let grant = self.repo().recv_grant().create(grant).await?;
        self.events()
            .emit(&grant, &GrantEvent::new(&grant, EventAction::Create))
            .await;
        let issuance = self.repo().issuance().create(issuance).await?;
        self.events()
            .emit(&grant, &IssuanceEvent::new(&issuance, EventAction::Create))
            .await;
        let verification = self.repo().recv_verification().create(verification).await?;
        self.events()
            .emit(
                &grant,
                &VerificationEvent::new(&verification, EventAction::Create),
            )
            .await;

        Ok(OpenedRequest {
            grant,
            issuance,
            verification,
        })
    }

    async fn close_verification(
        &self,
        grant: &grant::Model,
        mut verification: verification::Model,
        vp: &Verified<Jwt<VpPayload>>,
        presented: &Outcome<Vec<String>>,
    ) -> Outcome<()> {
        verification.vpt = Some(vp.as_str().to_string());
        verification.ended_at = Some(Utc::now());
        match presented {
            Ok(vcs) => {
                verification.status = VerificationStatus::Verified;
                verification.holder = Some(vp.kid()?.did().id().to_string());
                verification.vcs = PresentedVcs(vcs.clone());
            }
            Err(e) => {
                warn!("Gaia-X presentation rejected: {}", e.reason());
                verification.status = VerificationStatus::Failed;
            }
        }
        let verification = self.repo().recv_verification().update(verification).await?;
        self.events()
            .emit(
                grant,
                &VerificationEvent::new(&verification, EventAction::Edit),
            )
            .await;
        Ok(())
    }

    /// The credential over what was presented. It keeps its own id if another one already took
    /// `vcid`: they would share their place in the status list.
    async fn issue_over(
        &self,
        vcs: Vec<String>,
        mut issuance: issuance::Model,
        vc_type: &VcTypeConfig,
        vcid: Option<String>,
    ) -> Outcome<issuance::Model> {
        if let Some(name) = legal_name(&vcs) {
            issuance.subject_name = name.clone();
            issuance.build_ctx.subject_name = name;
        }
        issuance.build_ctx.vcs = vcs;
        if let Some(vcid) = vcid {
            let taken = self.repo().vc_status().get_by_id(&vcid).await.or_none()?;
            if taken.is_none() {
                issuance.credential_id = vcid;
            }
        }
        self.make_credential(issuance, vc_type).await
    }
}

/// A request just stored, with the credential it asks for and the presentation to verify.
pub struct OpenedRequest {
    grant: grant::Model,
    issuance: issuance::Model,
    verification: verification::Model,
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
/// `id`.
async fn verify_holder(vp_token: &str) -> Outcome<Verified<Jwt<VpPayload>>> {
    let vp = Jwt::<VpPayload>::parse(vp_token)?;
    let vp = Verifier::verify_enveloped(vp, JwtCheck::did(None)).await?;
    validate_vp_holder(&vp)?;
    let now = Utc::now().timestamp();
    if vp.claims().exp().is_some_and(|exp| exp < now) {
        return Err(Errors::forbidden("The presentation has expired"));
    }
    if vp.claims().vp_doc().id.is_empty() {
        return Err(Errors::forbidden("The presentation has no id"));
    }
    Ok(vp)
}

/// The credentials in `vp`: valid, tied to its holder, and one for each `requested` credential.
async fn verify_credentials(
    vp: &Verified<Jwt<VpPayload>>,
    requested: &[VcRequirement],
) -> Outcome<Vec<String>> {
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
    Ok(jwts)
}

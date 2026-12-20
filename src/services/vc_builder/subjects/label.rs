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

use std::str::FromStr;

use serde_json::Value;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::jwt::Jwt;
use ymir_gaiax::label::{CompliantCredential, GxLabelCredSubject};
use ymir_gaiax::vc_types as gx;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::VcType;
use ymir_vc::vcs::{VcClaimsExt, VcPayload};

use super::evidence::evidence;
use crate::config::ClearingHouseConfig;

/// A Gaia-X label, or compliance, over the credentials presented: a legal person, the Gaia-X terms
/// and a registration number.
pub fn subject(
    issuance: &issuance::Model,
    vc_type: &VcType,
    config: &ClearingHouseConfig,
) -> Outcome<Value> {
    evidence(issuance.build_ctx.holder_did.as_ref())?;

    let compliant_credentials = issuance
        .build_ctx
        .vcs
        .iter()
        .map(|vc| compliant(vc))
        .collect::<Outcome<Vec<_>>>()?;
    let types: Vec<VcType> = compliant_credentials
        .iter()
        .map(|vc| {
            let Ok(vc_type) = VcType::from_str(&vc.credential_type);
            vc_type
        })
        .collect();

    for (met, missing) in [
        (types.contains(&gx::LEGAL_PERSON), "LegalPerson"),
        (
            types.contains(&gx::ISSUER),
            "Issuer (Gaia-X terms and conditions)",
        ),
        (
            types.iter().any(gx::is_registration_number),
            "any LegalRegistrationNumber (VatID, LeiCode, TaxID, ...)",
        ),
    ] {
        if !met {
            return Err(Errors::forbidden(format!(
                "Missing required credential: {missing}"
            )));
        }
    }

    Ok(serde_json::to_value(GxLabelCredSubject {
        id: format!("{}#cs", issuance.credential_id),
        label_level: (*vc_type == gx::LABEL).then(|| config.label_level.clone()),
        engine_version: config.engine_version.clone(),
        rules_version: config.rules_version.clone(),
        compliant_credentials,
        validated_criteria: vec![config.validated_criteria.clone()],
    })?)
}

/// How the label names a presented credential: its id, its type and its digest.
fn compliant(credential: &str) -> Outcome<CompliantCredential> {
    let jwt: Jwt<VcPayload> = Jwt::parse(credential)?;
    let claims = jwt.unverified_claims();
    let doc = claims.vc_doc();

    let id = Some(doc.id.clone())
        .filter(|id| !id.is_empty())
        .or_else(|| claims.jti().map(str::to_string));
    let credential_type = doc
        .r#type
        .iter()
        .find(|t| t.as_str() != "VerifiableCredential")
        .ok_or_else(|| Errors::unauthorized("Credential type missing"))?
        .clone();

    Ok(CompliantCredential {
        id,
        credential_type,
        digest_sri: CompliantCredential::digest_of(credential)?,
    })
}

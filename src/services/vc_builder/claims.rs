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

use chrono::{Duration, Utc};
use serde_json::Value;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_crypto::jwt::JwtClaims;
use ymir_gaiax::vc_types::GaiaXDocument;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::{VcType, W3cDataModelVersion};
use ymir_vc::vcs::{VcDocumentBuilder, VcIssuer, VcJwtClaimsBuilder, VcPayload};

/// How long a credential lasts.
pub const LIFETIME_DAYS: i64 = 365;

/// The claims of a credential of `vc_type` about `subject`, from today and for a year.
pub fn of(
    issuance: &issuance::Model,
    vc_type: &VcType,
    subject: Value,
) -> Outcome<JwtClaims<VcPayload>> {
    let subject_id = subject
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Unable to retrieve credential subject id",
            )
        })?
        .to_string();

    let now = Utc::now();
    let end = now + Duration::days(LIFETIME_DAYS);

    let doc = VcDocumentBuilder::new(vc_type, W3cDataModelVersion::default())
        .gaia_x()
        .id(&issuance.credential_id)
        .issuer(VcIssuer::named(&issuance.issuer_did, "HeimdallAuthority"))
        .credential_subject(subject)
        .valid_from(now)
        .valid_until(end)
        .build();

    Ok(VcJwtClaimsBuilder::new(W3cDataModelVersion::default())
        .iss(&issuance.issuer_did)
        .subject(subject_id)
        .jti(&issuance.credential_id)
        .iat(now)
        .exp(end)
        .vc(doc)
        .build())
}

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

use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_crypto::certs::Certificate;
use ymir_gaiax::registration_number::subject_from_certificate;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::VcType;

use super::evidence::evidence;

/// The number of `vc_type` in the certificate the grant came with. It is its own node, as in
/// Gaia-X: the legal person links to it.
pub fn subject(issuance: &issuance::Model, vc_type: &VcType) -> Outcome<Value> {
    evidence(issuance.build_ctx.holder_did.as_ref())?;
    let pem = evidence(issuance.build_ctx.cert.as_deref())?;
    let cert = Certificate::try_from_pem(pem)?;
    subject_from_certificate(vc_type, &format!("{}#cs", issuance.credential_id), &cert)
}

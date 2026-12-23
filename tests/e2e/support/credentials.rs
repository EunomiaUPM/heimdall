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

use chrono::Utc;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use ymir_crypto::capabilities::{Signer, Verifier};
use ymir_crypto::integrity::HasProofPurpose;
use ymir_crypto::jwt::{HasJwtType, Jwt, JwtCheck, JwtClaims};
use ymir_gaiax::vc_types::GAIA_X_CONTEXT;
use ymir_vc::entities::vc;
use ymir_vc::vcs::{EncodedVc, VcClaimsExt, VcPayload};
use ymir_vc::vps::VpPayload;
use ymir_wallet_client::WalletTrait;
use ymir_wallet_client::services::fafnir::FafnirService;

use super::party::Party;

const VC_CONTEXT: &str = "https://www.w3.org/ns/credentials/v2";

/// A credential of `me` about itself, to store in its wallet.
pub fn own_credential(me: &Party, vc_type: &str, id: &str, claims: Value) -> vc::Plan {
    let mut subject = json!({ "id": format!("{id}#cs"), "type": vc_type });
    for (claim, value) in claims.as_object().unwrap() {
        subject[claim] = value.clone();
    }
    let jwt = signed::<VcPayload>(
        me,
        json!({
            "@context": [VC_CONTEXT, GAIA_X_CONTEXT],
            "id": id,
            "type": ["VerifiableCredential", vc_type],
            "issuer": me.id(),
            "credentialSubject": subject,
        }),
    );
    vc::Plan {
        vc_body: EncodedVc::jwt(jwt),
    }
}

/// A presentation with nothing in it.
pub fn empty_presentation(me: &Party) -> String {
    signed::<VpPayload>(
        me,
        json!({
            "@context": [VC_CONTEXT],
            "id": "urn:vp",
            "type": ["VerifiablePresentation"],
            "holder": me.id(),
            "verifiableCredential": [],
        }),
    )
}

/// The same token with another signature.
pub fn forged(jwt: &str) -> String {
    let (signed, signature) = jwt.rsplit_once('.').unwrap();
    let first = if signature.starts_with('A') { 'B' } else { 'A' };
    format!("{signed}.{first}{}", &signature[1..])
}

/// The credentials in `wallet`.
pub async fn credentials_of(wallet: &FafnirService) -> Vec<Value> {
    let stored = wallet.retrieve_all_vcs().await.unwrap();
    stored.iter().map(|vc| document(&jwt_of(vc))).collect()
}

pub fn jwt_of(vc: &vc::Model) -> String {
    match &vc.vc_body {
        EncodedVc::Jwt(jwt) => jwt.to_string(),
        _ => panic!("a credential that is not a JWT"),
    }
}

/// The credential in `jwt`.
pub fn document(jwt: &str) -> Value {
    let jwt = Jwt::<VcPayload>::parse(jwt).unwrap();
    serde_json::to_value(jwt.unverified_claims().vc_doc()).unwrap()
}

/// The DID that signed a credential, with its signature checked.
pub async fn signer_of(jwt: &str) -> String {
    let jwt = Jwt::<VcPayload>::parse(jwt).unwrap();
    let verified = Verifier::verify_enveloped(jwt, JwtCheck::did(None))
        .await
        .unwrap();
    verified.signer_did().unwrap().id().to_string()
}

fn signed<T>(me: &Party, document: Value) -> String
where
    T: Serialize + DeserializeOwned + HasJwtType + HasProofPurpose,
{
    let payload: T = serde_json::from_value(document).unwrap();
    let claims = JwtClaims::new(payload)
        .with_iss(me.id())
        .with_iat(Utc::now());
    let jwt = Signer::sign_enveloped(&me.ctx, &claims).unwrap();
    jwt.as_str().to_string()
}

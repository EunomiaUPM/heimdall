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
use reqwest::Client;
use serde_json::{Value, json};
use url::Url;
use ymir_crypto::capabilities::Signer;
use ymir_crypto::jwt::JwtClaims;
use ymir_oid4vc::issuance::DidPossession;

use super::answer::{Answer, text};
use super::party::Party;

const PRE_AUTHORIZED: &str = "urn:ietf:params:oauth:grant-type:pre-authorized_code";

/// OpenID4VCI step by step, to do what a wallet would not.
pub struct Issuance {
    /// The pre-authorized code of the offer.
    pub code: String,
    issuer: String,
    configuration: String,
    token_url: String,
    nonce_url: String,
    credential_url: String,
    http: Client,
}

impl Issuance {
    pub async fn of(offer: &str) -> Self {
        let http = Client::new();
        let offer = Url::parse(offer).unwrap();
        let mut parameters = offer.query_pairs();
        let (_, offer) = parameters.find(|(k, _)| k == "credential_offer").unwrap();
        let offer: Value = serde_json::from_str(&offer).unwrap();
        let issuer = text(&offer["credential_issuer"]);

        let known = async |name: &str| {
            let url = format!("{issuer}/.well-known/{name}");
            Answer::to(http.get(url)).await.ok()
        };
        let metadata = known("openid-credential-issuer").await;
        let oauth = known("oauth-authorization-server").await;
        Self {
            code: text(&offer["grants"][PRE_AUTHORIZED]["pre-authorized_code"]),
            configuration: text(&offer["credential_configuration_ids"][0]),
            token_url: text(&oauth["token_endpoint"]),
            nonce_url: text(&metadata["nonce_endpoint"]),
            credential_url: text(&metadata["credential_endpoint"]),
            issuer,
            http,
        }
    }

    pub async fn token_for(&self, code: &str) -> Answer {
        let form = [
            ("grant_type", PRE_AUTHORIZED),
            ("pre-authorized_code", code),
        ];
        Answer::to(self.http.post(&self.token_url).form(&form)).await
    }

    /// The access token for the code of the offer.
    pub async fn token(&self) -> String {
        text(&self.token_for(&self.code).await.ok()["access_token"])
    }

    pub async fn nonce(&self) -> String {
        let answer = Answer::to(self.http.post(&self.nonce_url)).await;
        text(&answer.ok()["c_nonce"])
    }

    /// Asks for the credential, for the key of `holder`.
    pub async fn credential(&self, token: &str, nonce: &str, holder: &Party) -> Answer {
        let claims = JwtClaims::new(DidPossession {})
            .with_iss(holder.id())
            .with_aud(&self.issuer)
            .with_iat(Utc::now())
            .with_nonce(nonce);
        let proof = Signer::sign_enveloped(&holder.ctx, &claims).unwrap();
        let body = json!({
            "credential_configuration_id": self.configuration,
            "proofs": { "jwt": [proof.as_str()] },
        });
        let request = self.http.post(&self.credential_url).bearer_auth(token);
        Answer::to(request.json(&body)).await
    }
}

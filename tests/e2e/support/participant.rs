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

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use reqwest::Client;
use serde_json::{Value, json};
use ymir_crypto::capabilities::{HttpSig, HttpSigKey, SignedRequest};
use ymir_crypto::certs::Certificate;
use ymir_crypto::keys::{KeyMaterial, PrivateKey};
use ymir_gaiax::vc_types::VAT_ID;
use ymir_vc::types::{VcFormat, VcType, VcTypeConfig};
use ymir_wallet_client::WalletTrait;
use ymir_wallet_client::services::fafnir::FafnirService;

use super::answer::{Answer, text};
use super::credentials::{credentials_of, own_credential};
use super::grant::{Grant, offer_in};
use super::party::Party;
use super::service::Service;
use super::wallet::{connect, start_wallet};

const KEY: &str = include_str!("../identities/participant_key.pem");
const CERT: &str = include_str!("../identities/participant_cert.pem");

type Callbacks = Arc<Mutex<HashMap<String, Value>>>;

/// How a participant asks to be known.
#[derive(Clone, Copy)]
pub enum Start {
    /// By its certificate alone.
    Certificate,
    /// By presenting credentials.
    Presentation,
}

/// A company, with its certificate and its wallet, that asks heimdall for credentials.
pub struct Participant {
    pub me: Party,
    pub wallet: FafnirService,
    /// Where it hears the callbacks.
    pub url: String,
    cert: Certificate,
    access_url: String,
    http: Client,
    callbacks: Callbacks,
    requests: AtomicU32,
    _wallet: Service,
}

impl Participant {
    /// With its wallet in `dir`, to ask at `access_url`.
    pub async fn new(dir: PathBuf, access_url: String) -> Self {
        let service = start_wallet(dir).await;
        let callbacks = Callbacks::default();
        Self {
            me: Party::of_key(KEY),
            wallet: connect(&service, KEY, CERT).await,
            url: listen(callbacks.clone()).await,
            cert: Certificate::try_from_pem(CERT).unwrap(),
            access_url,
            http: Client::new(),
            callbacks,
            requests: AtomicU32::new(0),
            _wallet: service,
        }
    }

    // ===== GNAP ==================================================================================

    /// Asks for a credential with its certificate.
    pub async fn ask(&self, vc_type: &VcType, start: Start) -> Grant {
        let (mut grant, body) = self.request(vc_type, start);
        grant.answer = self.send(&body, self.me.key()).await;
        grant
    }

    /// The same, with its bare key and no certificate.
    pub async fn ask_without_certificate(&self, vc_type: &VcType, start: Start) -> Grant {
        let (mut grant, mut body) = self.request(vc_type, start);
        let mut jwk = self.me.key().public_jwk();
        jwk["kid"] = json!("client-key");
        body["client"]["key"] = json!({ "proof": "httpsig", "jwk": jwk });
        let key = HttpSigKey {
            material: &KeyMaterial::PublicKey(jwk),
            key: self.me.key(),
        };
        grant.answer = self.signed(&key, &self.access_url, &body, None).await;
        grant
    }

    /// A request, not sent yet, and the grant it will be.
    pub fn request(&self, vc_type: &VcType, start: Start) -> (Grant, Value) {
        let n = self.requests.fetch_add(1, Ordering::Relaxed);
        let grant = Grant {
            nick: format!("Participant {n}"),
            callback: format!("callback-{n}"),
            nonce: format!("client-nonce-{n}"),
            answer: Answer {
                status: Default::default(),
                body: Value::Null,
            },
        };
        let start = match start {
            Start::Certificate => "await",
            Start::Presentation => "oid4vp",
        };
        let configuration = VcTypeConfig::new(vc_type.clone(), VcFormat::JwtVcJson).to_string();
        let body = json!({
            "credential_request": { "credential_configurations": [configuration] },
            "client": {
                "key": { "proof": "httpsig", "cert": self.cert.x5c() },
                "class_id": "heimdall-e2e",
                "display": { "name": grant.nick },
            },
            "interact": {
                "start": [start],
                "finish": {
                    "method": "push",
                    "uri": format!("{}/{}", self.url, grant.callback),
                    "nonce": grant.nonce,
                    "hash_method": "sha-256",
                },
            },
        });
        (grant, body)
    }

    /// Sends `body` as a grant request with its certificate, signed with `key`.
    pub async fn send(&self, body: &Value, key: &PrivateKey) -> Answer {
        let material = KeyMaterial::Cert(self.cert.x5c());
        let key = HttpSigKey {
            material: &material,
            key,
        };
        self.signed(&key, &self.access_url, body, None).await
    }

    /// Goes on with `grant` after its callback.
    pub async fn go_on(&self, grant: &Grant) -> Answer {
        let interact_ref = self.interact_ref(grant);
        let token = grant.continue_token();
        self.go_on_with(grant, &interact_ref, &token).await
    }

    pub async fn go_on_with(&self, grant: &Grant, interact_ref: &str, token: &str) -> Answer {
        let material = KeyMaterial::Cert(self.cert.x5c());
        let key = HttpSigKey {
            material: &material,
            key: self.me.key(),
        };
        let body = json!({ "interact_ref": interact_ref });
        let uri = grant.continue_uri();
        self.signed(&key, &uri, &body, Some(token)).await
    }

    /// What heimdall sent to the callback of `grant`, before answering whoever ended it.
    pub fn callback(&self, grant: &Grant) -> Value {
        let callbacks = self.callbacks.lock().unwrap();
        callbacks.get(&grant.callback).cloned().unwrap_or_default()
    }

    pub fn interact_ref(&self, grant: &Grant) -> String {
        text(&self.callback(grant)["interact_ref"])
    }

    async fn signed(
        &self,
        key: &HttpSigKey<'_>,
        url: &str,
        body: &Value,
        token: Option<&str>,
    ) -> Answer {
        let body = serde_json::to_vec(body).unwrap();
        let request = SignedRequest {
            method: "POST",
            url,
            body: &body,
        };
        let auth = token.map(|token| format!("GNAP {token}"));
        let mut headers =
            HttpSig::build(key, &request, "application/json", auth.as_deref()).unwrap();
        headers.remove("content-length"); // reqwest writes it.
        if let Some(auth) = auth {
            headers.insert("authorization", auth.parse().unwrap());
        }
        Answer::to(self.http.post(url).headers(headers).body(body)).await
    }

    // ===== ITS CREDENTIALS =======================================================================

    /// Takes the credential of an approved grant to its wallet.
    pub async fn collect(&self, answer: &Answer) {
        self.wallet
            .process_oid4vci(&offer_in(answer))
            .await
            .unwrap();
    }

    /// Gets its registration number, and what goes with it for a Gaia-X label: who it is and that
    /// it accepts the terms, both signed by itself. Returns the id of the number.
    pub async fn gather_label_credentials(&self) -> String {
        let grant = self.ask(&VAT_ID, Start::Certificate).await;
        self.collect(&grant.answer).await;
        let vat_id = text(&credentials_of(&self.wallet).await[0]["id"]);
        let number = json!({ "id": format!("{vat_id}#cs") });
        let person = json!({ "name": "ACME", "gx:registrationNumber": number });
        let terms = json!({ "gx:gaiaxTermsAndConditions": "x" });
        for plan in [
            own_credential(&self.me, "gx:LegalPerson", "urn:vc:person", person),
            own_credential(&self.me, "gx:Issuer", "urn:vc:terms", terms),
        ] {
            self.wallet.store_vc(plan).await.unwrap();
        }
        vat_id
    }
}

async fn listen(callbacks: Callbacks) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let router = Router::new()
        .route("/{callback}", post(hear))
        .route("/.well-known/dspace-version", get(dsp_versions))
        .with_state(callbacks);
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    format!("http://127.0.0.1:{port}")
}

async fn hear(State(callbacks): State<Callbacks>, Path(id): Path<String>, Json(body): Json<Value>) {
    callbacks.lock().unwrap().insert(id, body);
}

async fn dsp_versions() -> Json<Value> {
    Json(json!({ "protocolVersions": [{ "version": "2025-1", "path": "/dsp" }] }))
}

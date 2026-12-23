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

use reqwest::Client;
use reqwest::redirect::Policy;
use serde_json::{Value, json};

use super::answer::{Answer, text};
use super::database::TestDatabase;
use super::grant::Grant;
use super::service::{Service, empty_folder, free_port};
use super::wallet::start_wallet;

const KEY: &str = include_str!("../identities/authority_key.pem");
const PUBLIC_KEY: &str = include_str!("../identities/authority_public_key.pem");
const CERT: &str = include_str!("../identities/authority_cert.pem");

/// Issues everything, takes a certificate and approves by itself.
const AUTOMATIC: &str = "\
role: EcoAuthority
gaia_compliance: participants
cert: { is_cert_allowed: true, auto_approve_cert: true }
requested_vcs: { vcs_requested: ['gx:LegalPerson', 'gx:Issuer', ['gx:VatID', 'gx:LeiCode', 'gx:TaxID']] }
";

/// heimdall with its wallet, and the calls of its console.
pub struct Heimdall {
    pub service: Service,
    pub database: TestDatabase,
    pub http: Client,
    _wallet: Service,
}

impl Heimdall {
    pub async fn start(test: &str) -> Self {
        Self::start_with(test, AUTOMATIC).await
    }

    /// With the sections of `config`; where it is and what it uses are set here.
    pub async fn start_with(test: &str, config: &str) -> Self {
        let mut heimdall = Self::install(test, config).await;
        heimdall.service.start(&[]).await;
        heimdall
    }

    /// Everything done but starting it.
    pub async fn install(test: &str, config: &str) -> Self {
        let heimdall = Self::prepare(test).await;
        heimdall.configure(config);
        heimdall.service.setup();
        heimdall
    }

    /// Its folder with its secrets, its database and its wallet; no config yet.
    pub async fn prepare(test: &str) -> Self {
        let dir = empty_folder(test);
        std::fs::create_dir(dir.join("secrets")).unwrap();
        for (file, content) in [
            ("private_key.pem", KEY),
            ("public_key.pem", PUBLIC_KEY),
            ("cert.pem", CERT),
        ] {
            std::fs::write(dir.join("secrets").join(file), content).unwrap();
        }
        let database = TestDatabase::empty(test, &dir).await;
        let wallet = start_wallet(dir.join("wallet")).await;
        let binary = env!("CARGO_BIN_EXE_heimdall");
        Self {
            service: Service::new(binary, dir, free_port()),
            database,
            http: Client::builder().redirect(Policy::none()).build().unwrap(),
            _wallet: wallet,
        }
    }

    pub fn configure(&self, config: &str) {
        let dir = self.service.dir.display();
        self.service.configure(&format!(
            "address: {{ http: {{ protocol: http, host: 127.0.0.1, port: {port} }} }}\n\
             db: {db}\n\
             vault: {{ backend: file, dir: '{dir}/store', seed_dir: '{dir}' }}\n\
             wallet: {{ api: {{ http: {{ protocol: http, host: 127.0.0.1, port: {wallet} }} }} }}\n\
             did: {{ type: Jwk }}\n\
             trust_list: {{ enabled: false }}\n\
             {config}",
            port = self.service.port,
            db = self.database.config,
            wallet = self._wallet.port,
        ));
    }

    pub fn wallet_port(&self) -> u16 {
        self._wallet.port
    }

    pub fn url(&self) -> String {
        self.service.url()
    }

    pub fn api(&self, path: &str) -> String {
        format!("{}/api/v1{path}", self.url())
    }

    // ===== CALLS =================================================================================

    /// `path` from the root of the host.
    pub async fn get(&self, path: &str) -> Answer {
        Answer::to(self.http.get(format!("{}{path}", self.url()))).await
    }

    pub async fn get_api(&self, path: &str) -> Answer {
        Answer::to(self.http.get(self.api(path))).await
    }

    pub async fn post_api(&self, path: &str, body: Value) -> Answer {
        Answer::to(self.http.post(self.api(path)).json(&body)).await
    }

    // ===== THE CONSOLE ===========================================================================

    /// Its own DID.
    pub async fn did(&self) -> String {
        text(&self.get_api("/minions/myself").await.ok()["participant_id"])
    }

    /// Every request received.
    pub async fn requests(&self) -> Vec<Value> {
        let all = self.get_api("/approver/all").await.ok();
        all.as_array().unwrap().clone()
    }

    /// The record of `grant`.
    pub async fn request(&self, grant: &Grant) -> Value {
        let requests = self.requests().await;
        let mine = |r: &&Value| r["participant_nick"] == grant.nick.as_str();
        requests.iter().find(mine).expect("the request").clone()
    }

    pub async fn status_of(&self, grant: &Grant) -> String {
        text(&self.request(grant).await["status"])
    }

    /// An operator decides on `grant`.
    pub async fn decide(&self, grant: &Grant, approve: bool) -> Answer {
        let id = text(&self.request(grant).await["id"]);
        let decision = json!({ "approve": approve });
        self.post_api(&format!("/approver/{id}"), decision).await
    }

    /// Saves a section of the config, over its version `over`.
    pub async fn save_section(&self, section: &str, value: Value, over: Option<Value>) -> Answer {
        let url = self.api(&format!("/keystore/live/{section}"));
        let mut body = json!({ "value": value });
        if let Some(version) = over {
            body["expectedVersion"] = version;
        }
        Answer::to(self.http.put(url).json(&body)).await
    }
}

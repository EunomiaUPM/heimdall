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

//! The status of what was issued: suspended for a while, or revoked for good.

use serde_json::{Value, json};
use ymir_gaiax::vc_types::VAT_ID;
use ymir_vc::status::Bitstring;

use super::support::answer::{Answer, text};
use super::support::credentials::{credentials_of, document, signer_of};
use super::support::participant::Start;
use super::support::scene::Scene;

const REVOCATION: usize = 0;
const SUSPENSION: usize = 1;

/// A credential issued to the participant.
struct Issued {
    scene: Scene,
    credential: Value,
    /// Its row in the console.
    row: Value,
}

impl Issued {
    async fn new(test: &str) -> Self {
        let scene = Scene::new(test).await;
        let grant = scene.participant.ask(&VAT_ID, Start::Certificate).await;
        scene.participant.collect(&grant.answer).await;
        let credential = credentials_of(&scene.participant.wallet).await.remove(0);
        let rows = scene.heimdall.get_api("/issued/all").await.ok();
        Self {
            scene,
            credential,
            row: rows[0].clone(),
        }
    }

    async fn act(&self, action: &str) -> Answer {
        let id = text(&self.row["issuance_id"]);
        let path = format!("/issued/{id}/{action}");
        self.scene.heimdall.post_api(&path, json!({})).await
    }

    /// Whether a verifier would find it marked in the list of `purpose`.
    async fn is_marked(&self, purpose: usize) -> bool {
        let entry = &self.credential["credentialStatus"][purpose];
        let list = text(&entry["statusListCredential"]);
        let place: usize = text(&entry["statusListIndex"]).parse().unwrap();

        let list = Answer::to(self.scene.heimdall.http.get(list)).await.ok();
        let list = text(&list);
        assert_eq!(signer_of(&list).await, self.scene.heimdall.did().await);
        let places = text(&document(&list)["credentialSubject"]["encodedList"]);
        Bitstring::decode(&places).unwrap().get(place).unwrap()
    }
}

#[tokio::test]
async fn the_console_lists_what_was_issued() {
    let issued = Issued::new("issued_rows").await;
    let entry = &issued.credential["credentialStatus"][REVOCATION];
    assert_eq!(issued.row["credential_id"], issued.credential["id"]);
    assert_eq!(issued.row["holder_did"], issued.scene.participant.me.id());
    assert_eq!(
        issued.row["idx"].to_string(),
        text(&entry["statusListIndex"])
    );
}

#[tokio::test]
async fn a_suspended_credential_is_reinstated() {
    let issued = Issued::new("suspended").await;
    assert!(!issued.is_marked(SUSPENSION).await);
    assert!(issued.act("suspend").await.is_ok());
    assert!(issued.is_marked(SUSPENSION).await);
    assert!(issued.act("reinstate").await.is_ok());
    assert!(!issued.is_marked(SUSPENSION).await);
}

#[tokio::test]
async fn a_revoked_credential_is_not() {
    let issued = Issued::new("revoked").await;
    assert!(!issued.is_marked(REVOCATION).await);
    assert!(issued.act("revoke").await.is_ok());
    assert!(issued.is_marked(REVOCATION).await);
    assert!(issued.act("reinstate").await.is_refusal());
    assert!(issued.is_marked(REVOCATION).await);
}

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

//! Requests that a person decides, in the console.

use serde_json::{Value, json};
use ymir_gaiax::vc_types::VAT_ID;

use super::support::answer::text;
use super::support::grant::Grant;
use super::support::heimdall::Heimdall;
use super::support::participant::Start;
use super::support::scene::Scene;

const MANUAL: &str = "cert: { is_cert_allowed: true, auto_approve_cert: false }\n";

/// A request with a certificate, waiting for a person.
async fn waiting(test: &str) -> (Scene, Grant) {
    let scene = Scene::of(Heimdall::start_with(test, MANUAL).await).await;
    let grant = scene.participant.ask(&VAT_ID, Start::Certificate).await;
    assert_eq!(grant.answer.status, 202, "{grant:?}");
    assert!(grant.offer().is_empty());
    (scene, grant)
}

#[tokio::test]
async fn an_approved_request_ends_in_its_credential() {
    let (scene, grant) = waiting("approved").await;
    let Scene {
        heimdall,
        participant,
    } = &scene;
    let id = text(&heimdall.request(&grant).await["id"]);
    let path = format!("/approver/{id}/details");
    let details = heimdall.get_api(&path).await.ok();
    assert_eq!(details["issuance"]["id"], id);
    assert!(details["interaction"].is_object());
    assert_eq!(details["verification"], Value::Null);

    assert!(heimdall.decide(&grant, true).await.is_ok());
    let approved = participant.go_on(&grant).await;
    participant.collect(&approved).await;

    // It ended: neither goes on nor is decided again.
    assert!(participant.go_on(&grant).await.is_refusal());
    assert_eq!(heimdall.decide(&grant, false).await.status, 409);
}

#[tokio::test]
async fn a_rejected_request_stays_rejected() {
    let (scene, grant) = waiting("rejected").await;
    let heimdall = &scene.heimdall;
    assert_eq!(heimdall.decide(&grant, false).await.status, 422);
    assert!(scene.participant.callback(&grant)["rejected"].is_string());
    assert_eq!(heimdall.status_of(&grant).await, "Finalized");
    assert_eq!(heimdall.decide(&grant, true).await.status, 409);
}

/// The participant did not hear of it, so the operator has to be able to repeat it.
#[tokio::test]
async fn an_approval_that_did_not_arrive_can_be_repeated() {
    let (scene, _) = waiting("not_heard").await;
    let participant = &scene.participant;
    let (mut grant, mut body) = participant.request(&VAT_ID, Start::Certificate);
    body["interact"]["finish"]["uri"] = json!("http://127.0.0.1:1/nobody");
    grant.answer = participant.send(&body, participant.me.key()).await;

    let first = scene.heimdall.decide(&grant, true).await;
    assert!(!first.is_ok(), "{first:?}");
    assert_eq!(scene.heimdall.decide(&grant, true).await, first);
}

#[tokio::test]
async fn automatic_approval_is_turned_on_without_a_restart() {
    let (scene, _) = waiting("turned_on").await;
    let automatic = json!({ "is_cert_allowed": true, "auto_approve_cert": true });
    let saved = scene.heimdall.save_section("cert", automatic, None).await;
    assert!(saved.is_ok(), "{saved:?}");
    let grant = scene.participant.ask(&VAT_ID, Start::Certificate).await;
    assert_eq!(grant.answer.status, 200);
}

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

//! GNAP: who may ask for a credential.

use serde_json::Value;
use ymir_dataspace::vc_types::PARTICIPANT;
use ymir_gaiax::vc_types::{LABEL, VAT_ID};
use ymir_vc::types::VcType;

use super::support::participant::Start;
use super::support::party::Party;
use super::support::scene::Scene;

#[tokio::test]
async fn a_certificate_is_enough_for_its_registration_number() {
    let Scene {
        heimdall,
        participant,
    } = Scene::new("by_certificate").await;
    let grant = participant.ask(&VAT_ID, Start::Certificate).await;
    assert_eq!(grant.answer.status, 200);
    assert!(grant.offer().starts_with("openid-credential-offer://"));
    participant.collect(&grant.answer).await;
    assert_eq!(heimdall.status_of(&grant).await, "Finalized");

    // From now on it is one of the participants, and in the catalog.
    let known = heimdall.get_api("/minions/all").await.ok();
    let me = |p: &&Value| p["participant_id"] == participant.me.id();
    let me = known.as_array().unwrap().iter().find(me).unwrap();
    assert_eq!(me["participant_type"], "Agent");
    assert_eq!(me["base_url"], participant.url);
    let catalog = heimdall.get("/.well-known/federated-catalog").await.ok();
    assert!(catalog.to_string().contains(participant.me.id()));
}

#[tokio::test]
async fn a_request_signed_with_another_key_is_refused() {
    let scene = Scene::new("another_key").await;
    let participant = &scene.participant;
    let (_, body) = participant.request(&VAT_ID, Start::Certificate);
    let refused = participant.send(&body, Party::stranger().key()).await;
    assert!(refused.is_refusal(), "{refused:?}");
    assert!(!refused.body["error"].is_null());
}

#[tokio::test]
async fn what_is_not_issued_here_is_not_offered() {
    let scene = Scene::new("not_issued_here").await;
    let participant = &scene.participant;
    let nothing = VcType::from_static("Nothing");
    let grant = participant.ask(&nothing, Start::Certificate).await;
    assert!(grant.answer.is_refusal(), "{grant:?}");
    assert!(!grant.answer.body["error"].is_null());
}

#[tokio::test]
async fn without_a_certificate_it_has_to_present_credentials() {
    let scene = Scene::new("no_certificate").await;
    let participant = &scene.participant;
    let grant = participant
        .ask_without_certificate(&PARTICIPANT, Start::Certificate)
        .await;
    let answer = grant.answer;
    assert_eq!(answer.status, 403);
    assert_eq!(answer.body["error"], "request_denied");

    let grant = participant
        .ask_without_certificate(&LABEL, Start::Presentation)
        .await;
    assert_eq!(grant.answer.status, 200);
    assert!(grant.presentation_request().starts_with("openid4vp://"));
}

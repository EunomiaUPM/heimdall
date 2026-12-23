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

//! OpenID4VP inside a grant: a label, for whoever presents what it needs.

use reqwest::Client;
use url::Url;
use ymir_gaiax::vc_types::LABEL;
use ymir_gnap::finish::interaction_hash;
use ymir_gnap::grant_request::interact::HashMethod;
use ymir_wallet_client::WalletTrait;

use super::support::answer::Answer;
use super::support::credentials::credentials_of;
use super::support::grant::Grant;
use super::support::participant::Start;
use super::support::scene::Scene;

/// A participant with the credentials for a label, that has asked for it.
async fn asked_for_label(test: &str) -> (Scene, Grant) {
    let scene = Scene::new(test).await;
    scene.participant.gather_label_credentials().await;
    let grant = scene.participant.ask(&LABEL, Start::Presentation).await;
    assert_eq!(grant.answer.status, 200, "{grant:?}");
    (scene, grant)
}

#[tokio::test]
async fn a_label_is_issued_over_what_was_presented() {
    let (scene, grant) = asked_for_label("label").await;
    let Scene {
        heimdall,
        participant,
    } = &scene;
    assert_eq!(heimdall.status_of(&grant).await, "Pending");

    let request = grant.presentation_request();
    participant.wallet.process_oid4vp(&request).await.unwrap();
    let hash = interaction_hash(
        &HashMethod::Sha256,
        &grant.nonce,
        &grant.finish_nonce(),
        &participant.interact_ref(&grant),
        &heimdall.api("/gate/access"),
    );
    assert_eq!(participant.callback(&grant)["hash"], hash.unwrap());

    let approved = participant.go_on(&grant).await;
    participant.collect(&approved).await;
    let held = credentials_of(&participant.wallet).await;
    let label = |vc: &&serde_json::Value| vc["type"].to_string().contains("gx:LabelCredential");
    let label = held.iter().find(label).unwrap()["credentialSubject"].to_string();
    assert!(label.contains("\"SC\""), "{label}");
    assert_eq!(label.matches("digestSRI").count(), 3, "{label}");
}

#[tokio::test]
async fn only_who_started_the_grant_goes_on_with_it() {
    let (scene, grant) = asked_for_label("continue").await;
    let participant = &scene.participant;
    let request = grant.presentation_request();
    participant.wallet.process_oid4vp(&request).await.unwrap();

    let (interact_ref, token) = (participant.interact_ref(&grant), grant.continue_token());
    for (interact_ref, token) in [("wrong", token.as_str()), (&interact_ref, "wrong")] {
        let refused = participant.go_on_with(&grant, interact_ref, token).await;
        assert!(refused.is_refusal(), "{refused:?}");
    }
    let approved = participant.go_on(&grant).await;
    assert!(approved.is_ok(), "{approved:?}");

    let log = scene.heimdall.service.log("start");
    assert!(
        !log.is_empty() && !log.contains(&token),
        "the token is there"
    );
}

#[tokio::test]
async fn a_request_is_answered_once() {
    let (scene, grant) = asked_for_label("answered_once").await;
    let participant = &scene.participant;
    let request = grant.presentation_request();
    participant.wallet.process_oid4vp(&request).await.unwrap();
    let callback = participant.callback(&grant);

    // Now against, and straight to the verifier: the wallet would not send it.
    let state = state_of(&request);
    let url = scene.heimdall.api(&format!("/verifier/verify/{state}"));
    let form = [("error", "access_denied"), ("state", &state)];
    let refused = Answer::to(Client::new().post(url).form(&form)).await;
    assert!(refused.is_refusal(), "{refused:?}");
    assert_eq!(participant.callback(&grant), callback);
}

#[tokio::test]
async fn a_refused_presentation_ends_the_grant() {
    let (scene, grant) = asked_for_label("refused").await;
    let participant = &scene.participant;
    let request = grant.presentation_request();
    participant.wallet.refuse_oid4vp(&request).await.unwrap();
    assert!(participant.callback(&grant)["rejected"].is_string());
    assert_eq!(scene.heimdall.status_of(&grant).await, "Finalized");
}

/// The state of a presentation request: the end of the address of its object.
fn state_of(request: &str) -> String {
    let request = Url::parse(request).unwrap();
    let mut parameters = request.query_pairs();
    let (_, uri) = parameters.find(|(name, _)| name == "request_uri").unwrap();
    uri.rsplit('/').next().unwrap().to_string()
}

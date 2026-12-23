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

//! Gaia-X compliance by plain POST: a presentation in, a label out.

use ymir_core::errors::Outcome;
use ymir_gaiax::ComplianceRequest;
use ymir_gaiax::vc_types::{ISSUER, LEGAL_PERSON, VAT_ID};
use ymir_vc::entities::vc;
use ymir_wallet_client::WalletTrait;

use super::support::answer::Answer;
use super::support::credentials::{document, empty_presentation, forged, jwt_of};
use super::support::heimdall::Heimdall;
use super::support::party::Party;
use super::support::scene::Scene;

/// A label called `id`, for what the participant has.
async fn label(scene: &Scene, id: &str) -> Outcome<vc::Model> {
    let request = ComplianceRequest {
        url: scene.heimdall.api("/gaia/compliance"),
        vcid: Some(id.to_string()),
        types: vec![LEGAL_PERSON, ISSUER, VAT_ID],
    };
    scene.participant.wallet.request_compliance(&request).await
}

async fn post(heimdall: &Heimdall, presentation: String) -> Answer {
    let request = heimdall.http.post(heimdall.api("/gaia/compliance"));
    let request = request.header("content-type", "application/vp+jwt");
    Answer::to(request.body(presentation)).await
}

#[tokio::test]
async fn each_label_has_its_own_place_in_the_status_list() {
    let scene = Scene::new("labels").await;
    scene.participant.gather_label_credentials().await;
    let one = label(&scene, "urn:label:1").await.unwrap();
    let other = label(&scene, "urn:label:2").await.unwrap();
    assert_eq!(
        (one.id.as_str(), other.id.as_str()),
        ("urn:label:1", "urn:label:2")
    );

    let place = |vc| document(&jwt_of(vc))["credentialStatus"][0]["statusListIndex"].clone();
    assert_ne!(place(&one), place(&other));
}

#[tokio::test]
async fn what_is_not_a_good_presentation_leaves_nothing() {
    let scene = Scene::new("bad_presentations").await;
    let heimdall = &scene.heimdall;
    let forged = forged(&empty_presentation(&scene.participant.me));
    for presentation in ["not a presentation".to_string(), forged] {
        let refused = post(heimdall, presentation).await;
        assert!(refused.is_refusal(), "{refused:?}");
    }
    assert!(heimdall.requests().await.is_empty());
}

#[tokio::test]
async fn a_stranger_is_refused_if_it_is_only_for_participants() {
    let heimdall = Heimdall::start("strangers").await;
    let refused = post(&heimdall, empty_presentation(&Party::stranger())).await;
    assert_eq!(refused.status, 403, "{refused:?}");
    assert!(heimdall.requests().await.is_empty());
}

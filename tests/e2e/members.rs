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

//! The list of participants: who is in the data space, for anyone.

use std::time::Duration;

use serde_json::{Value, json};
use ymir_dataspace::vc_types::{CATALOG, PARTICIPANT};
use ymir_gaiax::vc_types::VAT_ID;
use ymir_vc::types::VcType;

use super::support::answer::text;
use super::support::heimdall::Heimdall;
use super::support::participant::Start;
use super::support::scene::Scene;

const LIST: &str = "/.well-known/participants";

/// The participant asks for a credential, and stores it.
async fn obtain(scene: &Scene, vc_type: &VcType) {
    let grant = scene.participant.ask(vc_type, Start::Certificate).await;
    scene.participant.collect(&grant.answer).await;
}

async fn members(heimdall: &Heimdall) -> Vec<Value> {
    let list = heimdall.get(LIST).await.ok();
    list.as_array().unwrap().clone()
}

/// An operator does `action` on the membership of the participant.
async fn act(heimdall: &Heimdall, action: &str) {
    let rows = heimdall.get_api("/issued/all").await.ok();
    let membership = |row: &&Value| row["vc_type"] == PARTICIPANT.to_string();
    let row = rows.as_array().unwrap().iter().find(membership).unwrap();
    let path = format!("/issued/{}/{action}", text(&row["issuance_id"]));
    assert!(heimdall.post_api(&path, json!({})).await.is_ok());
}

#[tokio::test]
async fn only_a_membership_in_force_puts_one_in_it() {
    let scene = Scene::new("members").await;
    let heimdall = &scene.heimdall;
    obtain(&scene, &VAT_ID).await;
    assert!(members(heimdall).await.is_empty());

    obtain(&scene, &PARTICIPANT).await;
    assert_eq!(members(heimdall).await.len(), 1);
    act(heimdall, "suspend").await;
    assert!(members(heimdall).await.is_empty());
    act(heimdall, "reinstate").await;
    assert_eq!(members(heimdall).await.len(), 1);
    act(heimdall, "revoke").await;
    assert!(members(heimdall).await.is_empty());
}

#[tokio::test]
async fn it_says_how_to_reach_each_one_and_nothing_else() {
    let scene = Scene::new("reach_members").await;
    obtain(&scene, &PARTICIPANT).await;
    let url = &scene.participant.url;

    // heimdall asks it where it speaks DSP in the background.
    let mut member = Value::Null;
    for _ in 0..50 {
        member = members(&scene.heimdall).await.remove(0);
        if !member["dsp"].is_null() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let expected = json!({
        "participant_id": scene.participant.me.id(),
        "participant_nick": member["participant_nick"],
        "participant_type": "Agent",
        "base_url": url,
        "dsp": {
            "base": format!("{url}/dsp"),
            "versions": [{ "version": "2025-1", "path": "/dsp" }],
        },
    });
    assert_eq!(member, expected);
}

#[tokio::test]
async fn a_member_that_becomes_a_catalog_is_listed_as_one() {
    let scene = Scene::new("catalog_member").await;
    obtain(&scene, &PARTICIPANT).await;
    obtain(&scene, &CATALOG).await;
    let member = members(&scene.heimdall).await.remove(0);
    assert_eq!(member["participant_type"], "Catalog");
}

#[tokio::test]
async fn an_authority_without_members_has_no_list() {
    let heimdall = Heimdall::start_with("no_members", "role: LegalAuthority\n").await;
    assert_eq!(heimdall.get(LIST).await.status, 404);
}

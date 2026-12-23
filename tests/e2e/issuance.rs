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

//! OpenID4VCI: what is issued, to whom, and that each step works once.

use chrono::{Duration, Utc};
use sea_orm::{ConnectionTrait, Statement};
use ymir_gaiax::vc_types::{GAIA_X_CONTEXT, LEI_CODE, VAT_ID};
use ymir_wallet_client::WalletTrait;

use super::support::credentials::{document, jwt_of, signer_of};
use super::support::issuance::Issuance;
use super::support::participant::Start;
use super::support::party::Party;
use super::support::scene::Scene;

/// An approved request, before the wallet does anything.
async fn offered(test: &str) -> (Scene, Issuance) {
    let scene = Scene::new(test).await;
    let grant = scene.participant.ask(&VAT_ID, Start::Certificate).await;
    let issuance = Issuance::of(&grant.offer()).await;
    (scene, issuance)
}

#[tokio::test]
async fn the_credential_says_what_the_certificate_does() {
    let Scene {
        heimdall,
        participant,
    } = Scene::new("vat_id").await;
    let grant = participant.ask(&VAT_ID, Start::Certificate).await;
    participant.collect(&grant.answer).await;

    let stored = participant.wallet.retrieve_all_vcs().await.unwrap();
    assert_eq!(stored.len(), 1);
    let jwt = jwt_of(&stored[0]);
    assert_eq!(signer_of(&jwt).await, heimdall.did().await);
    let credential = document(&jwt);
    let subject = &credential["credentialSubject"];
    assert_eq!(subject["gx:vatID"], "ESB12345678");
    assert_eq!(subject["gx:countryCode"], "ES");
    let context = credential["@context"].to_string();
    assert!(context.contains(GAIA_X_CONTEXT));
    // One place to revoke it and another to suspend it.
    assert_eq!(credential["credentialStatus"].as_array().unwrap().len(), 2);
    assert!(credential["validUntil"].is_string());
}

#[tokio::test]
async fn a_number_that_the_certificate_lacks_is_not_issued() {
    let scene = Scene::new("no_lei").await;
    let participant = &scene.participant;
    let grant = participant.ask(&LEI_CODE, Start::Certificate).await;
    let offer = grant.offer();
    assert!(offer.is_empty() || participant.wallet.process_oid4vci(&offer).await.is_err());
    assert!(
        participant
            .wallet
            .retrieve_all_vcs()
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn the_code_gives_one_token() {
    let (_scene, issuance) = offered("one_token").await;
    assert!(issuance.token_for("wrong").await.is_refusal());
    let token = issuance.token_for(&issuance.code).await;
    assert_eq!(token.status, 200);
    assert_eq!(token.body["expires_in"], 600);
    assert!(issuance.token_for(&issuance.code).await.is_refusal());
}

#[tokio::test]
async fn of_two_at_once_one_gets_the_token() {
    let (scene, issuance) = offered("two_at_once").await;
    let (one, other) = tokio::join!(
        issuance.token_for(&issuance.code),
        issuance.token_for(&issuance.code)
    );
    assert_ne!(one.is_ok(), other.is_ok(), "{one:?} {other:?}");
    let log = scene.heimdall.service.log("start");
    assert!(!log.contains("database is locked"));
}

#[tokio::test]
async fn the_token_gives_one_credential() {
    let (scene, issuance) = offered("one_credential").await;
    let me = &scene.participant.me;
    let token = issuance.token().await;
    let nonce = issuance.nonce().await;
    let wrong = issuance.credential("wrong", &nonce, me).await;
    assert!(wrong.is_refusal(), "{wrong:?}");

    let nonce = issuance.nonce().await;
    let issued = issuance.credential(&token, &nonce, me).await.ok();
    assert!(issued["credentials"][0]["credential"].is_string());
    let nonce = issuance.nonce().await;
    let again = issuance.credential(&token, &nonce, me).await;
    assert!(again.is_refusal(), "{again:?}");
}

#[tokio::test]
async fn a_nonce_is_of_the_issuer_and_works_once() {
    let (scene, first) = offered("nonces").await;
    let participant = &scene.participant;
    let token = first.token().await;
    let refused = first.credential(&token, "made-up", &participant.me).await;
    assert_eq!(refused.status, 400);
    assert_eq!(refused.body["error"], "invalid_nonce");
    let nonce = first.nonce().await;
    let issued = first.credential(&token, &nonce, &participant.me).await;
    assert!(issued.is_ok(), "{issued:?}");

    let grant = participant.ask(&VAT_ID, Start::Certificate).await;
    let second = Issuance::of(&grant.offer()).await;
    let token = second.token().await;
    let refused = second.credential(&token, &nonce, &participant.me).await;
    assert_eq!(refused.body["error"], "invalid_nonce");
}

#[tokio::test]
#[ignore = "pending: today whoever has the code gets the credential, with any DID"]
async fn it_goes_to_the_key_that_asked_for_it() {
    let (_scene, issuance) = offered("bound_to_key").await;
    let token = issuance.token().await;
    let nonce = issuance.nonce().await;
    let stranger = Party::stranger();
    let refused = issuance.credential(&token, &nonce, &stranger).await;
    assert!(refused.is_refusal(), "{refused:?}");
}

/// Its date is put back in the database, instead of waiting.
#[tokio::test]
async fn the_token_lasts_ten_minutes() {
    let (scene, issuance) = offered("old_token").await;
    let token = issuance.token().await;
    let database = scene.heimdall.database.connect().await;
    let aged = Statement::from_sql_and_values(
        database.get_database_backend(),
        "UPDATE issuances SET token_issued_at = $1",
        [(Utc::now() - Duration::minutes(11)).into()],
    );
    assert_eq!(database.execute(aged).await.unwrap().rows_affected(), 1);

    let nonce = issuance.nonce().await;
    let me = &scene.participant.me;
    let refused = issuance.credential(&token, &nonce, me).await;
    assert_eq!(refused.status, 403, "{refused:?}");
}

/// Told as a wrong code, the wallet would throw away a good one.
#[tokio::test]
async fn a_database_that_fails_is_not_a_wrong_code() {
    let (scene, issuance) = offered("database_fails").await;
    let database = scene.heimdall.database.connect().await;
    database
        .execute_unprepared("ALTER TABLE issuances RENAME TO issuances_away")
        .await
        .unwrap();
    let failed = issuance.token_for(&issuance.code).await;
    assert!(failed.status.is_server_error(), "{failed:?}");
}

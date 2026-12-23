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

//! The sections of the config that change while heimdall runs.

use serde_json::{Value, json};

use super::support::heimdall::Heimdall;

const CONFIG: &str = "cert: { is_cert_allowed: true }\n";

async fn cert_section(heimdall: &Heimdall) -> Value {
    heimdall.get_api("/keystore/live/cert").await.ok()
}

fn automatic() -> Value {
    json!({ "is_cert_allowed": true, "auto_approve_cert": true })
}

#[tokio::test]
async fn a_saved_section_is_the_one_in_use() {
    let heimdall = Heimdall::start_with("section_saved", CONFIG).await;
    let saved = heimdall.save_section("cert", automatic(), None).await;
    assert!(saved.is_ok(), "{saved:?}");

    let section = cert_section(&heimdall).await;
    assert_eq!(section["value"]["auto_approve_cert"], true);
    assert_eq!(section["version"], 1);
    let config = heimdall.get_api("/keystore/config").await.ok();
    assert!(config.to_string().contains("\"auto_approve_cert\":true"));
}

#[tokio::test]
async fn a_wrong_section_or_an_old_version_is_refused() {
    let heimdall = Heimdall::start_with("section_refused", CONFIG).await;
    let wrong = json!({ "auto_approve_cert": true });
    let refused = heimdall.save_section("cert", wrong, None).await;
    assert_eq!(refused.status, 400);

    assert!(
        heimdall
            .save_section("cert", automatic(), None)
            .await
            .is_ok()
    );
    let other = json!({ "is_cert_allowed": false });
    let refused = heimdall.save_section("cert", other, None).await;
    assert_eq!(refused.status, 409);
    let section = cert_section(&heimdall).await;
    assert_eq!(section["value"]["auto_approve_cert"], true);
}

#[tokio::test]
async fn it_outlives_a_restart_until_told_to_go_back_to_the_file() {
    let mut heimdall = Heimdall::start_with("section_restart", CONFIG).await;
    let saved = heimdall.save_section("cert", automatic(), None).await;
    assert!(saved.is_ok(), "{saved:?}");

    for (arguments, automatic) in [(&[][..], true), (&["--overwrite-config"][..], false)] {
        heimdall.service.stop();
        heimdall.service.start(arguments).await;
        let section = cert_section(&heimdall).await;
        assert_eq!(section["value"]["auto_approve_cert"], automatic);
    }
}

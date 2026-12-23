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

//! What heimdall is as soon as it starts: its role, its documents and who can call it.

use serde_json::{Value, json};

use super::support::answer::Answer;
use super::support::heimdall::Heimdall;

const METADATA: &str = "/.well-known/openid-credential-issuer";

/// What tells a role from another.
struct Role {
    name: &'static str,
    credentials: usize,
    /// It issues Gaia-X labels, and asks for what they need.
    labels: bool,
}

async fn check_role(test: &str, role: Role) {
    let config = format!("role: {}\n", role.name);
    let heimdall = Heimdall::start_with(test, &config).await;

    let metadata = heimdall.get(METADATA).await.ok();
    assert_eq!(metadata["credential_issuer"], heimdall.url());
    let offered = &metadata["credential_configurations_supported"];
    assert_eq!(offered.as_object().unwrap().len(), role.credentials);

    let mut sections = vec!["cert", "requested_vcs", "trust_list"];
    if role.labels {
        sections.insert(1, "clearing_house");
    }
    assert_eq!(
        heimdall.get_api("/keystore/live").await.ok(),
        json!(sections)
    );
    let requested = heimdall.get_api("/keystore/live/requested_vcs").await.ok();
    let requested = requested["value"]["vcs_requested"].as_array().unwrap();
    assert_eq!(!requested.is_empty(), role.labels);

    assert_eq!(has_compliance(&heimdall).await, role.labels);
    assert_eq!(announces_compliance(&heimdall).await, role.labels);
}

async fn has_compliance(heimdall: &Heimdall) -> bool {
    let answer = heimdall.post_api("/gaia/compliance", json!("x")).await;
    answer.status != 404
}

async fn announces_compliance(heimdall: &Heimdall) -> bool {
    let did = heimdall.get("/.well-known/did.json").await.ok();
    let services = did["service"].as_array().unwrap();
    services.iter().any(|s| s["type"] == "GaiaXCompliance")
}

#[tokio::test]
async fn a_legal_authority_issues_registration_numbers() {
    let role = Role {
        name: "LegalAuthority",
        credentials: 7,
        labels: false,
    };
    check_role("legal_authority", role).await;
}

#[tokio::test]
async fn a_clearing_house_issues_labels() {
    let role = Role {
        name: "ClearingHouse",
        credentials: 2,
        labels: true,
    };
    check_role("clearing_house", role).await;
}

#[tokio::test]
async fn a_data_space_authority_issues_memberships() {
    let role = Role {
        name: "DataSpaceAuthority",
        credentials: 3,
        labels: false,
    };
    check_role("data_space_authority", role).await;
}

#[tokio::test]
async fn an_eco_authority_issues_everything() {
    let role = Role {
        name: "EcoAuthority",
        credentials: 12,
        labels: true,
    };
    check_role("eco_authority", role).await;
}

#[tokio::test]
async fn compliance_is_there_only_if_the_config_says() {
    let mut heimdall = Heimdall::start_with("compliance_off", "gaia_compliance: off\n").await;
    assert!(!has_compliance(&heimdall).await);
    assert!(!announces_compliance(&heimdall).await);

    heimdall.service.stop();
    heimdall.configure("gaia_compliance: participants\n");
    heimdall.service.start(&[]).await;
    assert!(has_compliance(&heimdall).await);
}

#[tokio::test]
async fn a_config_that_makes_no_sense_does_not_start() {
    let config = "cert: { auto_approve_cert: true }\n";
    let mut heimdall = Heimdall::install("wrong_config", config).await;
    assert!(heimdall.service.try_start(&[]).await.is_err());
    let log = heimdall.service.log("start");
    assert!(log.contains("needs is_cert_allowed"), "{log}");
}

/// The file with which heimdall runs from its code, with its paths and ports changed by variables.
#[tokio::test]
async fn the_development_config_works() {
    let mut heimdall = Heimdall::prepare("development_config").await;
    let yaml = std::fs::read_to_string("config/heimdall.dev.yaml").unwrap();
    heimdall.service.configure(&yaml);
    let dir = heimdall.service.dir.display().to_string();
    let port = heimdall.service.port.to_string();
    for (option, value) in [
        ("ADDRESS__HTTP__PORT", port.clone()),
        (
            "WALLET__API__HTTP__PORT",
            heimdall.wallet_port().to_string(),
        ),
        ("DB__PATH", format!("{dir}/development.db")),
        ("VAULT__DIR", format!("{dir}/store")),
        ("VAULT__SEED_DIR", dir.clone()),
        ("TRUST_LIST__ENABLED", "false".to_string()),
    ] {
        let name = format!("EUNOMIA_HEIMDALL__{option}");
        heimdall.service.set_variable(&name, &value);
    }
    heimdall.service.setup();
    heimdall.service.start(&[]).await;

    let config = heimdall.get_api("/keystore/config").await.ok();
    assert!(config.to_string().contains(&format!("\"port\":{port}")));
    assert!(heimdall.service.dir.join("development.db").exists());
}

#[tokio::test]
async fn the_console_has_what_it_reads() {
    let heimdall = Heimdall::start("console_reads").await;
    let session = heimdall.get_api("/me").await.ok();
    assert_eq!(session["root"], true, "without an OAuth provider");
    let myself = heimdall.get_api("/minions/myself").await.ok();
    assert_eq!(myself["participant_type"], "Authority");
    for path in [
        "/keystore/config",
        "/wallet/did",
        "/events",
        "/docs/openapi.json",
    ] {
        assert!(heimdall.get_api(path).await.is_ok(), "{path}");
    }
    for path in ["/", "/admin"] {
        assert_eq!(heimdall.get(path).await.status, 307, "{path}");
    }
}

/// The console has no login of its own: a web open in the same machine must not read it.
#[tokio::test]
async fn other_webs_only_read_what_is_public() {
    let heimdall = Heimdall::start("cors").await;
    let allowed = async |url: String| {
        let request = heimdall
            .http
            .get(url)
            .header("origin", "http://other.example");
        let headers = request.send().await.unwrap().headers().clone();
        headers.get("access-control-allow-origin").cloned()
    };
    for private in ["/approver/all", "/keystore/config"] {
        assert_eq!(allowed(heimdall.api(private)).await, None, "{private}");
    }
    let metadata = format!("{}{METADATA}", heimdall.url());
    assert_eq!(allowed(metadata).await.unwrap(), "*");
}

#[tokio::test]
async fn a_status_list_that_does_not_exist_is_not_found() {
    let heimdall = Heimdall::start("no_status_list").await;
    let Answer { status, body } = heimdall.get_api("/status-lists/revocation/99").await;
    assert_eq!(status, 404, "{body}");
    assert_ne!(body, Value::Null);
}

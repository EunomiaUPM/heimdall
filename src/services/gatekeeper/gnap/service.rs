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
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */

use async_trait::async_trait;
use axum::body::Bytes;
use axum::http::HeaderMap;
use std::sync::Arc;

use tracing::{info, warn};
use ymir_crypto::capabilities::HttpSig;
use ymir_config::traits::HostsConfigTrait;
use ymir_config::types::{HostType, RevocationUnknown, TrustMode};
use ymir_data::entities::received::{grant, interaction};
use ymir_data::entities::shared::participant;
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::client::ClientTrait;
use ymir_gnap::grant_request::client::{Client, KeyMaterial, KeyProof};
use ymir_gnap::grant_request::interact::{FinishMethod, HashMethod, InteractRequest, InteractStart};
use ymir_gnap::grant_request::{GrantKind, GrantRequest};
use ymir_gnap::{
    ApprovedCallbackBody, CallbackBody, ContinueRequest, InteractionFinishResponse,
    RejectedCallbackBody,
};
use ymir_core::types::http::HttpBody;
use ymir_crypto::keys::{Certificate, DbKeySource, KeySource, PublicKey, oid};
use ymir_core::types::oauth::RolePath;
use ymir_core::types::participants::{ParticipantType, Visibility};
use ymir_vc::Rejection;
use ymir_http::routes::base;
use ymir_core::utils::{create_opaque_token, http_client, json_headers, trim_4_base};
use ymir_http::extract::extract_gnap_token;
use ymir_trust::CertTrust;

use super::GnapConfig;
use crate::http::routes::gate;
use crate::services::gatekeeper::GateKeeperTrait;
use crate::services::gatekeeper::gatekeeper_trait::{CertCheck, CertNotice};
use crate::types::GrantResponseManager;

pub struct GnapGateKeeperService {
    config: GnapConfig,
    /// Checks the chain of a client certificate; without it, only its dates are.
    trust: Option<Arc<dyn CertTrust>>,
}

impl GnapGateKeeperService {
    pub fn new(config: GnapConfig) -> Self {
        GnapGateKeeperService { config, trust: None }
    }

    pub fn with_trust(mut self, trust: Arc<dyn CertTrust>) -> Self {
        self.trust = Some(trust);
        self
    }
}

#[async_trait]
impl GateKeeperTrait for GnapGateKeeperService {
    fn build_grant_plan(&self, class_id: Option<String>) -> Outcome<grant::Plan> {
        let class_id = class_id.ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Missing field class_id (used for nick) in the petition",
                None,
            )
        })?;

        Ok(grant::Plan {
            id: uuid::Uuid::new_v4().to_string(),
            role: RolePath::root(),
            visibility: Visibility::Public,
            participant_nick: class_id,
            vc_type_config: None,
            kind: GrantKind::CredentialRequest,
        })
    }

    fn build_interaction_plan(
        &self,
        id: &str,
        interact: Option<InteractRequest>,
        client: Client,
    ) -> Outcome<interaction::Plan> {
        let interact = interact.ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Petition malformed, interact field expected",
                None,
            )
        })?;

        let finish = interact.finish.ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Petition malformed. Expected inclusion of finish indicator in request",
                None,
            )
        })?;

        let method = match finish.method {
            FinishMethod::Other(other) => {
                return Err(Errors::not_impl(
                    format!("Interact method {other} not supported"),
                    None,
                ))
            }
            supported => supported,
        };

        let callback_uri = finish.uri.ok_or_else(|| {
            Errors::format(
                BadFormat::Received,
                "Petition malformed. Expected inclusion of a callback uri in request",
                None,
            )
        })?;

        if let Some(HashMethod::Other(other)) = &finish.hash_method {
            return Err(Errors::not_impl(
                format!("Unsupported hash method {other}"),
                None,
            ));
        }

        let key_source = match client.key.material {
            KeyMaterial::Jwk { jwk } => DbKeySource::PublicKey(jwk),
            KeyMaterial::Cert { cert } => DbKeySource::Cert(cert),
        };

        let host = format!(
            "{}{}{}",
            self.config.hosts().get_host(HostType::Http),
            self.config.get_api_path(),
            gate::PREFIX,
        );
        let grant_endpoint = format!("{host}{}", gate::ACCESS);
        let continuation_endpoint = format!("{host}{}", base(gate::CONTINUE));
        let continuation_token = create_opaque_token();

        let interaction = interaction::Plan {
            grant_id: id.to_string(),
            start: interact.start,
            method,
            callback_uri,
            key_source,
            client_nonce: finish.nonce,
            hash_method: finish.hash_method,
            hints: interact.hints,
            grant_endpoint,
            continuation_endpoint,
            continuation_id: None,
            continuation_token,
            continuation_wait: None,
        };

        Ok(interaction)
    }
    fn build_minion_plan(&self, holder: &str, nick: &str, base_url: &str) -> participant::Plan {
        let base_url = trim_4_base(&base_url);
        participant::Plan {
            participant_id: holder.to_string(),
            participant_nick: nick.to_string(),
            participant_type: ParticipantType::Agent,
            base_url,
            extra_fields: None,
        }
    }
    #[tracing::instrument(level = "info", skip_all, err)]
    fn validate_grant(&self, payload: &Bytes, headers: &HeaderMap) -> Outcome<GrantRequest> {
        let grant_request: GrantRequest = serde_json::from_slice(payload)?;

        match grant_request.client.key.proof {
            KeyProof::HttpSig => {}
            other => {
                return Err(Errors::not_impl(
                    format!("Proof method {} not implemented", other),
                    None,
                ))
            }
        }

        let key_source = match &grant_request.client.key.material {
            KeyMaterial::Jwk { jwk } => {
                let pub_key = PublicKey::parse_from_jwk(jwk)?;
                KeySource::PublicKey(pub_key)
            }
            KeyMaterial::Cert { cert } => {
                let cert = Certificate::try_from_pem(cert)?;
                KeySource::Cert(cert)
            }
        };

        let grant_endpoint = format!(
            "{}{}{}{}",
            self.config.get_host(HostType::Http),
            self.config.get_api_path(),
            gate::PREFIX,
            gate::ACCESS
        );

        HttpSig::verify(headers, &key_source, "POST", &grant_endpoint, payload)?;

        Ok(grant_request)
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    fn validate_cont_req(
        &self,
        interaction: &interaction::Model,
        payload: &Bytes,
        headers: &HeaderMap,
    ) -> Outcome<()> {
        info!("Validating continue request");

        let ref_body: ContinueRequest = serde_json::from_slice(payload)?;

        let key_source = match &interaction.key_source {
            DbKeySource::Cert(pem) => {
                let cert = Certificate::try_from_pem(pem)?;
                KeySource::Cert(cert)
            }
            DbKeySource::PublicKey(jwk) => {
                let pub_key = PublicKey::parse_from_jwk(jwk)?;
                KeySource::PublicKey(pub_key)
            }
        };

        HttpSig::verify(
            headers,
            &key_source,
            "POST",
            &interaction.continuation_endpoint,
            payload,
        )?;

        if ref_body.interact_ref != interaction.interact_ref {
            return Err(Errors::security(
                format!(
                    "Interact reference '{}' does not match '{}'",
                    ref_body.interact_ref, interaction.interact_ref
                ),
                None,
            ));
        }

        let token = extract_gnap_token(headers)?;
        if token != interaction.continuation_token {
            return Err(Errors::security(
                format!(
                    "Token '{}' does not match '{}'",
                    token, interaction.continuation_token
                ),
                None,
            ));
        }

        Ok(())
    }

    /// In strict mode a client certificate has to reach a trust anchor and be an EU qualified one
    /// of an organisation (seal or representative); when its revocation cannot be checked,
    /// `revocation_unknown` says. Light mode accepts it and says why it is not trusted. A revoked
    /// one is refused in both. The issuance takes its numbers from this same certificate.
    async fn check_cert(&self, grant_request: &GrantRequest) -> Outcome<CertCheck> {
        let KeyMaterial::Cert { cert } = &grant_request.client.key.material else {
            return Ok(CertCheck::None);
        };
        let Some(trust) = &self.trust else {
            return Ok(CertCheck::None);
        };
        let chain = Certificate::chain_from_pem(cert)?;
        let leaf = &chain[0];
        let mode = self.config.cert_mode();
        let notice = |reason: &str| CertNotice {
            subject: leaf.subject(),
            organization_identifier: leaf.subject_attr(oid::ORGANIZATION_IDENTIFIER),
            reason: reason.to_string(),
            mode,
        };
        // Strict refuses what light only logs.
        let by_mode = |reason: &str| {
            warn!(reason, ?mode, "Client certificate not trusted");
            match mode {
                TrustMode::Light => CertCheck::Accepted(notice(reason)),
                TrustMode::Strict => CertCheck::Refused(notice(reason)),
            }
        };
        let decision = match trust.check(&chain).await {
            Ok(decision) => decision,
            Err(e) => return Ok(by_mode(e.reason())),
        };
        // A revoked certificate is refused in every mode.
        if let Err(e) = decision.require_not_revoked() {
            warn!(reason = e.reason(), "Client certificate revoked");
            return Ok(CertCheck::Refused(notice(e.reason())));
        }
        if let Err(e) = decision.require_qualified_organisation() {
            return Ok(by_mode(e.reason()));
        }
        if let Err(e) = decision.require_known_revocation() {
            return Ok(match self.config.revocation_unknown() {
                RevocationUnknown::Refuse => by_mode(e.reason()),
                RevocationUnknown::Accept => {
                    warn!(reason = e.reason(), "Client certificate accepted without its revocation checked");
                    CertCheck::Accepted(notice(e.reason()))
                }
            });
        }
        info!(
            subject = %decision.subject,
            anchor = %decision.anchor,
            qc_types = ?decision.profile.qc_types,
            revocation = ?decision.revocation,
            "Client certificate trusted"
        );
        Ok(CertCheck::Trusted)
    }

    fn manage_grant(&self, interact: Option<&InteractRequest>) -> Outcome<GrantResponseManager> {
        match interact {
            Some(interact) if interact.start.contains(&InteractStart::Oid4VP) => {
                Ok(GrantResponseManager::Pending)
            }
            _ if !self.config.is_cert_allowed() => Err(Errors::forbidden(
                "Certificate-only grants are not allowed by this Authority",
                None,
            )),
            _ if self.config.auto_approve_cert() => Ok(GrantResponseManager::Approved),
            _ => Ok(GrantResponseManager::Processing),
        }
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn finish_interaction(
        &self,
        interaction: &interaction::Model,
        verification_result: Outcome<()>,
    ) -> Outcome<InteractionFinishResponse> {
        info!("Finishing interaction");
        let reason = verification_result
            .as_ref()
            .err()
            .and_then(Rejection::public_reason)
            .map(str::to_string);
        match interaction.method {
            FinishMethod::Redirect => match verification_result {
                Ok(_) => {
                    let uri = format!(
                        "{}?hash={}&interact_ref={}",
                        interaction.callback_uri, interaction.hash, interaction.interact_ref
                    );
                    Ok(InteractionFinishResponse::Success(Some(uri)))
                }
                Err(e) => {
                    let uri = format!("{}?rejected={}", interaction.callback_uri, e);
                    Ok(InteractionFinishResponse::Failure(Some(uri), reason))
                }
            },
            FinishMethod::Push => {
                let (body, was_approved) = match verification_result {
                    Ok(_) => (
                        CallbackBody::Approved(ApprovedCallbackBody {
                            interact_ref: interaction.interact_ref.clone(),
                            hash: interaction.hash.clone(),
                        }),
                        true,
                    ),
                    Err(e) => (
                        CallbackBody::Rejected(RejectedCallbackBody {
                            rejected: e.to_string(),
                        }),
                        false,
                    ),
                };

                http_client()
                    .post(
                        &interaction.callback_uri,
                        Some(json_headers()),
                        HttpBody::json(&body)?,
                    )
                    .await?;

                if was_approved {
                    Ok(InteractionFinishResponse::Success(None))
                } else {
                    Ok(InteractionFinishResponse::Failure(None, reason))
                }
            }
            FinishMethod::Other(_) => {
                unreachable!("build_interaction_plan filters out this state")
            }
        }
    }
}

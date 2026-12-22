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

use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Bytes;
use axum::http::HeaderMap;
use tracing::{info, warn};
use ymir_client::{ClientTrait, HttpBody, http_client};
use ymir_core::config::address::{AddressConfigTrait, ApiAddress, Transport};
use ymir_core::errors::{BadFormat, Errors, Outcome};
use ymir_core::types::Live;
use ymir_core::types::access::{RolePath, Visibility};
use ymir_core::utils::{base_url, create_opaque_token, json_headers};
use ymir_crypto::capabilities::{HttpSig, SignedRequest};
use ymir_crypto::certs::{Certificate, oid};
use ymir_dataspace::ParticipantType;
use ymir_dataspace::entities::participant;
use ymir_gnap::continuation::ContinueRequest;
use ymir_gnap::entities::{received_grant as grant, received_interaction as interaction};
use ymir_gnap::errors::GnapErrors;
use ymir_gnap::finish::{
    ApprovedCallbackBody, CallbackBody, InteractionFinishResponse, InteractionSecrets,
    RejectedCallbackBody,
};
use ymir_gnap::grant_request::client::{Client, KeyProof};
use ymir_gnap::grant_request::interact::{
    FinishMethod, HashMethod, InteractRequest, InteractStart,
};
use ymir_gnap::grant_request::{GrantKind, GrantRequest};
use ymir_gnap::grant_response::ErrorCode;
use ymir_http::extract::Extract;
use ymir_http::routes::base;
use ymir_trust::{CertTrustTrait, RevocationUnknown, TrustMode};
use ymir_vc::Rejection;

use super::{CertCheck, CertNotice, GateKeeperTrait, GrantDecision};
use crate::config::CertConfig;
use crate::http::routes::gate;

/// [`GateKeeperTrait`] over GNAP (RFC 9635), with the client's key proved by HTTP signatures.
pub struct GnapGateKeeperService {
    address: ApiAddress,
    cert: Live<CertConfig>,
    /// Checks the chain of a client certificate.
    trust: Arc<dyn CertTrustTrait>,
}

impl GnapGateKeeperService {
    pub fn new(
        address: ApiAddress,
        cert: Live<CertConfig>,
        trust: Arc<dyn CertTrustTrait>,
    ) -> Self {
        Self {
            address,
            cert,
            trust,
        }
    }

    /// The public URL of one of the gate's routes.
    fn url(&self, route: &str) -> String {
        format!(
            "{}{}{route}",
            self.address.base_url(Transport::Http),
            gate::PREFIX
        )
    }
}

#[async_trait]
impl GateKeeperTrait for GnapGateKeeperService {
    #[tracing::instrument(level = "info", skip_all, err)]
    fn validate_grant(&self, payload: &Bytes, headers: &HeaderMap) -> Outcome<GrantRequest> {
        let grant_request: GrantRequest = serde_json::from_slice(payload)?;
        let key = &grant_request.client.key;

        if !matches!(key.proof, KeyProof::HttpSig) {
            return Err(Errors::not_impl(format!(
                "Proof method {} not implemented",
                key.proof
            )));
        }
        let signed = SignedRequest {
            method: "POST",
            url: &self.url(gate::ACCESS),
            body: payload,
        };
        HttpSig::verify(headers, &key.material, &signed)?;

        Ok(grant_request)
    }

    /// In strict mode a client certificate has to reach a trust anchor and be an EU qualified one
    /// of an organisation (seal or representative); when its revocation cannot be checked,
    /// `revocation_unknown` says. Light mode accepts it and says why it is not trusted. A revoked
    /// one is refused in both. The issuance takes its numbers from this same certificate.
    async fn check_cert(&self, grant_request: &GrantRequest) -> Outcome<CertCheck> {
        let Some(pem) = grant_request.client.key.material.cert_pem() else {
            return Ok(CertCheck::Absent);
        };
        let chain = Certificate::chain_from_pem(pem)?;
        let leaf = &chain[0];
        let config = self.cert.get();
        let mode = config.mode;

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

        let decision = match self.trust.check(&chain).await {
            Ok(decision) => decision,
            Err(e) => return Ok(by_mode(e.reason())),
        };
        if let Err(e) = decision.require_not_revoked() {
            warn!(reason = e.reason(), "Client certificate revoked");
            return Ok(CertCheck::Refused(notice(e.reason())));
        }
        if let Err(e) = decision.require_qualified_organisation() {
            return Ok(by_mode(e.reason()));
        }
        if let Err(e) = decision.require_known_revocation() {
            return Ok(match config.revocation_unknown {
                RevocationUnknown::Refuse => by_mode(e.reason()),
                RevocationUnknown::Accept => {
                    warn!(
                        reason = e.reason(),
                        "Client certificate accepted without its revocation checked"
                    );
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

    fn decide(&self, grant_request: &GrantRequest) -> Outcome<GrantDecision> {
        let interact = grant_request.interact.as_ref();
        if interact.is_some_and(|i| i.start.contains(&InteractStart::Oid4VP)) {
            return Ok(GrantDecision::AskPresentation);
        }
        if grant_request.client.key.material.cert_pem().is_none() {
            return Err(Errors::forbidden(
                "Without a presentation, a client certificate is needed",
            ));
        }
        let cert = self.cert.get();
        if !cert.is_cert_allowed {
            return Err(Errors::forbidden(
                "Certificate-only grants are not allowed by this Authority",
            ));
        }
        Ok(match cert.auto_approve_cert {
            true => GrantDecision::Approve,
            false => GrantDecision::Wait,
        })
    }

    fn build_grant_plan(&self, client: &Client) -> Outcome<grant::Plan> {
        let nick = client
            .name()
            .ok_or_else(|| malformed("client.display.name (used for nick)"))?
            .to_string();

        Ok(grant::Plan {
            id: uuid::Uuid::new_v4().to_string(),
            role: RolePath::root(),
            visibility: Visibility::Public,
            participant_nick: nick,
            extra_fields: Some(client.extra_fields()),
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
        let interact = interact.ok_or_else(|| malformed("interact"))?;
        let finish = interact
            .finish
            .ok_or_else(|| malformed("interact.finish"))?;
        let callback_uri = finish.uri.ok_or_else(|| malformed("interact.finish.uri"))?;
        if let FinishMethod::Other(other) = finish.method {
            return Err(Errors::not_impl(format!(
                "Interact method {other} not supported"
            )));
        }
        // RFC 9635 §2.5.2: sha-256 unless the client says another.
        let hash_method = finish.hash_method.unwrap_or(HashMethod::Sha256);
        let secrets =
            InteractionSecrets::new(&hash_method, &finish.nonce, &self.url(gate::ACCESS))?;

        Ok(interaction::Plan {
            grant_id: id.to_string(),
            start: interact.start,
            method: finish.method,
            callback_uri,
            key_source: client.key.material,
            client_nonce: finish.nonce,
            hash_method,
            hints: interact.hints,
            secrets,
            continuation_endpoint: self.url(base(gate::CONTINUE)),
            continuation_id: None,
            continuation_token: create_opaque_token(),
            continuation_wait: None,
        })
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    fn validate_cont_req(
        &self,
        interaction: &interaction::Model,
        payload: &Bytes,
        headers: &HeaderMap,
    ) -> Outcome<()> {
        info!("Validating continue request");

        let body: ContinueRequest = serde_json::from_slice(payload)?;
        let signed = SignedRequest {
            method: "POST",
            url: &interaction.continuation_endpoint,
            body: payload,
        };
        HttpSig::verify(headers, &interaction.key_source, &signed)?;

        if body.interact_ref != interaction.interact_ref {
            return Err(Errors::gnap(
                ErrorCode::InvalidInteraction,
                "Interact reference does not match",
            ));
        }
        if Extract::gnap_token(headers)? != interaction.continuation_token {
            return Err(Errors::gnap(
                ErrorCode::InvalidContinuation,
                "Continuation token does not match",
            ));
        }
        Ok(())
    }

    #[tracing::instrument(level = "info", skip_all, err)]
    async fn finish_interaction(
        &self,
        interaction: &interaction::Model,
        result: Outcome<()>,
    ) -> Outcome<InteractionFinishResponse> {
        info!("Finishing interaction");

        let reason = result
            .as_ref()
            .err()
            .and_then(Rejection::public_reason)
            .map(str::to_string);

        let redirect = match interaction.method {
            FinishMethod::Push => {
                let body = match &result {
                    Ok(()) => CallbackBody::Approved(ApprovedCallbackBody {
                        interact_ref: interaction.interact_ref.clone(),
                        hash: interaction.hash.clone(),
                    }),
                    Err(e) => CallbackBody::Rejected(RejectedCallbackBody {
                        rejected: e.to_string(),
                    }),
                };
                http_client()
                    .post(
                        &interaction.callback_uri,
                        Some(json_headers()),
                        HttpBody::json(&body)?,
                    )
                    .await?;
                None
            }
            _ => {
                let query = match &result {
                    Ok(()) => format!(
                        "hash={}&interact_ref={}",
                        interaction.hash, interaction.interact_ref
                    ),
                    Err(e) => format!("rejected={e}"),
                };
                Some(format!("{}?{query}", interaction.callback_uri))
            }
        };

        Ok(match result {
            Ok(()) => InteractionFinishResponse::Success(redirect),
            Err(_) => InteractionFinishResponse::Failure { redirect, reason },
        })
    }

    fn build_participant_plan(
        &self,
        holder: &str,
        grant: &grant::Model,
        participant_type: ParticipantType,
        callback: &str,
    ) -> participant::Plan {
        participant::Plan {
            participant_id: holder.to_string(),
            participant_nick: grant.participant_nick.clone(),
            participant_type,
            base_url: base_url(callback),
            extra_fields: Some(grant.extra_fields.clone()),
        }
    }
}

fn malformed(field: &str) -> Errors {
    Errors::format(
        BadFormat::Received,
        format!("Malformed grant request: {field} expected"),
    )
}

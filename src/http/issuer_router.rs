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

use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::rejection::{FormRejection, JsonRejection};
use axum::extract::{Query, State};
use axum::http::header::CACHE_CONTROL;
use axum::http::{HeaderMap, HeaderValue};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use ymir_core::errors::AppResult;
use ymir_http::extract::{Extract, ExtractedHeaders};
use ymir_issuer::http::IssuerRoutes;
use ymir_oid4vc::issuance::metadata::{AuthServerMetadata, IssuerMetadata};
use ymir_oid4vc::issuance::{
    CredentialOffer, CredentialRequest, CredentialResponse, NonceResponse, TokenRequest,
    TokenResponse,
};

use crate::modules::IssuerModule;

pub struct IssuerRouter {
    issuer: Arc<dyn IssuerModule>,
}

impl IssuerRouter {
    pub fn new(issuer: Arc<dyn IssuerModule>) -> Self {
        Self { issuer }
    }

    /// OID4VCI routes for the holder's wallet, open (authenticated by the pre-authorized code
    /// and the access token it gets).
    pub fn external(self) -> Router {
        Router::new()
            .route(IssuerRoutes::CREDENTIAL_OFFER, get(Self::cred_offer))
            .route(IssuerRoutes::TOKEN, post(Self::get_token))
            .route(IssuerRoutes::CREDENTIAL, post(Self::post_credential))
            .route(IssuerRoutes::NONCE, post(Self::post_nonce))
            .with_state(self.issuer)
    }

    /// Issuer and authorization server metadata, at the root of the host.
    pub fn well_known(&self) -> Router {
        Router::new()
            .route(IssuerRoutes::METADATA, get(Self::get_issuer))
            .route(IssuerRoutes::AS_METADATA, get(Self::get_oauth_server))
            .with_state(self.issuer.clone())
    }

    async fn cred_offer(
        State(issuer): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
        Query(params): Query<HashMap<String, String>>,
    ) -> AppResult<(HeaderMap, Json<CredentialOffer>)> {
        let id = Extract::query_param(&params, "id")?;
        let offer = issuer.get_cred_offer_data(&id).await?;
        Ok((trace.response_headers(), Json(offer)))
    }

    async fn get_issuer(
        State(issuer): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
    ) -> AppResult<(HeaderMap, Json<IssuerMetadata>)> {
        Ok((trace.response_headers(), Json(issuer.issuer_metadata())))
    }

    async fn get_oauth_server(
        State(issuer): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
    ) -> AppResult<(HeaderMap, Json<AuthServerMetadata>)> {
        Ok((
            trace.response_headers(),
            Json(issuer.oauth_server_metadata()),
        ))
    }

    async fn get_token(
        State(issuer): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
        payload: Result<Form<TokenRequest>, FormRejection>,
    ) -> AppResult<(HeaderMap, Json<TokenResponse>)> {
        let payload = Extract::form(payload)?;
        let token = issuer.get_token(payload).await?;
        Ok((trace.response_headers(), Json(token)))
    }

    /// The nonce is single use, so the answer must not be cached (OID4VCI 1.0 §7.2).
    async fn post_nonce(
        State(issuer): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
    ) -> (HeaderMap, Json<NonceResponse>) {
        let mut headers = trace.response_headers();
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
        (headers, Json(issuer.nonce()))
    }

    async fn post_credential(
        State(authority): State<Arc<dyn IssuerModule>>,
        trace: ExtractedHeaders,
        headers: HeaderMap,
        payload: Result<Json<CredentialRequest>, JsonRejection>,
    ) -> AppResult<(HeaderMap, Json<CredentialResponse>)> {
        let payload = Extract::payload(payload)?;
        let token = Extract::bearer_token(&headers)?;
        let vc = authority.get_credential(payload, token).await?;
        Ok((trace.response_headers(), Json(vc)))
    }
}

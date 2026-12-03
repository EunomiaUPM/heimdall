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

use std::sync::Arc;

use axum::extract::rejection::FormRejection;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use serde_json::json;
use ymir_core::errors::AppResult;
use ymir_http::http_tracing::ExtractedHeaders;
use ymir_http::routes::verifier;
use ymir_gnap::InteractionFinishResponse;
use ymir_oid4vc::verification::vp_def::VPDef;
use ymir_oid4vc::verification::request_object::REQUEST_OBJECT_MEDIA_TYPE;
use ymir_oid4vc::verification::{DirectPostResponse, RequestUriPost, VerifyPayload};
use ymir_http::extract::extract_form_payload;

use crate::modules::VerifierModule;

pub struct VerifierRouter {
    verifier: Arc<dyn VerifierModule>,
}

impl VerifierRouter {
    pub fn new(verifier: Arc<dyn VerifierModule>) -> Self {
        Self { verifier }
    }
    /// OID4VP routes for the holder's wallet, open (the presentation authenticates itself).
    pub fn external(self) -> Router {
        Router::new()
            .route(verifier::PD, get(Self::vp_definition))
            .route(verifier::VERIFY, post(Self::verify))
            .route(
                verifier::REQUEST,
                get(Self::request_object).post(Self::request_object_post),
            )
            .with_state(self.verifier)
    }
    async fn vp_definition(
        State(verifier): State<Arc<dyn VerifierModule>>,
        headers: ExtractedHeaders,
        Path(state): Path<String>,
    ) -> AppResult<(HeaderMap, Json<VPDef>)> {
        let vpd = verifier.get_vp_def(state).await?;
        Ok((headers.response_headers(), Json(vpd)))
    }

    async fn verify(
        State(verifier): State<Arc<dyn VerifierModule>>,
        headers: ExtractedHeaders,
        Path(state): Path<String>,
        payload: Result<Form<VerifyPayload>, FormRejection>,
    ) -> AppResult {
        let payload = extract_form_payload(payload)?;

        let refused = payload.refusal().is_some();
        let (verified, redirect_uri, reason) = match verifier.verify(state, payload).await? {
            InteractionFinishResponse::Success(uri) => (true, uri, None),
            InteractionFinishResponse::Failure(uri, reason) => (false, uri, reason),
        };
        if verified || refused {
            let body = Json(DirectPostResponse::new(redirect_uri));
            return Ok((StatusCode::OK, headers.response_headers(), body).into_response());
        }
        let error = json!({
            "error": "invalid_request",
            "error_description": reason.as_deref().unwrap_or("the presentation did not verify"),
            "redirect_uri": redirect_uri,
        });
        Ok((StatusCode::BAD_REQUEST, headers.response_headers(), Json(error)).into_response())
    }

    /// The Request Object of a request by reference (OpenID4VP 1.0 §5.10), fetched with GET.
    async fn request_object(
        State(verifier): State<Arc<dyn VerifierModule>>,
        headers: ExtractedHeaders,
        Path(state): Path<String>,
    ) -> AppResult {
        Self::serve_request_object(verifier, headers, state, None).await
    }

    /// The same with `request_uri_method=post`: the wallet sends its metadata and a
    /// `wallet_nonce` that the Request Object echoes.
    async fn request_object_post(
        State(verifier): State<Arc<dyn VerifierModule>>,
        headers: ExtractedHeaders,
        Path(state): Path<String>,
        payload: Result<Form<RequestUriPost>, FormRejection>,
    ) -> AppResult {
        let payload = extract_form_payload(payload)?;
        Self::serve_request_object(verifier, headers, state, payload.wallet_nonce).await
    }

    async fn serve_request_object(
        verifier: Arc<dyn VerifierModule>,
        headers: ExtractedHeaders,
        state: String,
        wallet_nonce: Option<String>,
    ) -> AppResult {
        let jwt = verifier.request_object(state, wallet_nonce).await?;
        let content_type = [(CONTENT_TYPE, REQUEST_OBJECT_MEDIA_TYPE)];
        Ok((headers.response_headers(), content_type, jwt).into_response())
    }
}

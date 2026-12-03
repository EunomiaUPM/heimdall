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

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;
use ymir_data::entities::received::grant::Model;
use ymir_core::errors::AppResult;
use ymir_http::http_tracing::ExtractedHeaders;
use ymir_gnap::InteractionFinishResponse;
use ymir_gnap::VcDecisionApproval;
use ymir_core::types::oauth::UserInfo;
use ymir_http::extract::extract_payload;

use crate::http::routes::approver;
use crate::modules::ApproverModule;

pub struct ApproverRouter {
    approver: Arc<dyn ApproverModule>,
}

impl ApproverRouter {
    pub fn new(approver: Arc<dyn ApproverModule>) -> Self {
        Self { approver }
    }
    /// Routes to review and decide on credential requests; mounted behind the OAuth guard.
    pub fn internal(self) -> Router {
        Router::new()
            .route(approver::ALL, get(Self::get_all_requests))
            .route(
                approver::BY_ID,
                get(Self::get_one_request).post(Self::manage_request),
            )
            .route(approver::DETAILS, get(Self::get_one_with_details))
            .with_state(self.approver)
    }

    async fn get_all_requests(
        State(approver): State<Arc<dyn ApproverModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
    ) -> AppResult<(HeaderMap, Json<Vec<Model>>)> {
        let grants = approver.get_all(&user).await?;
        Ok((headers.response_headers(), Json(grants)))
    }

    async fn get_one_request(
        State(approver): State<Arc<dyn ApproverModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<Model>)> {
        let grant = approver.get_by_id(&user, id).await?;
        Ok((headers.response_headers(), Json(grant)))
    }
    async fn get_one_with_details(
        State(gatekeeper): State<Arc<dyn ApproverModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<Value>)> {
        let details = gatekeeper.get_by_id_with_details(&user, id).await?;
        Ok((headers.response_headers(), Json(details)))
    }

    async fn manage_request(
        State(gatekeeper): State<Arc<dyn ApproverModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
        payload: Result<Json<VcDecisionApproval>, JsonRejection>,
    ) -> AppResult {
        let payload = extract_payload(payload)?;
        let response = match gatekeeper.manage_req(&user, id, payload).await? {
            InteractionFinishResponse::Success(Some(uri)) => (StatusCode::OK, uri).into_response(),
            InteractionFinishResponse::Success(None) => StatusCode::OK.into_response(),
            InteractionFinishResponse::Failure(Some(uri), _) => {
                (StatusCode::UNPROCESSABLE_ENTITY, uri).into_response()
            }
            InteractionFinishResponse::Failure(None, _) => {
                StatusCode::UNPROCESSABLE_ENTITY.into_response()
            }
        };
        Ok((headers.response_headers(), response).into_response())
    }
}

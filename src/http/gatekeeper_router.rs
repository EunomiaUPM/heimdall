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

use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_gnap::grant_response::GrantResponse;
use ymir_http::extract::ExtractedHeaders;

use super::routes::gate;
use crate::modules::GatekeeperModule;

pub struct GateKeeperRouter {
    gatekeeper: Arc<dyn GatekeeperModule>,
}

impl GateKeeperRouter {
    pub fn new(gatekeeper: Arc<dyn GatekeeperModule>) -> Self {
        Self { gatekeeper }
    }

    /// GNAP routes for the agents, open (requests are signed by the client's key).
    pub fn external(self) -> Router {
        Router::new()
            .route(gate::ACCESS, post(Self::access_req))
            .route(gate::CONTINUE, post(Self::continue_req))
            .with_state(self.gatekeeper)
    }

    async fn access_req(
        State(gatekeeper): State<Arc<dyn GatekeeperModule>>,
        trace: ExtractedHeaders,
        headers: HeaderMap,
        payload: Bytes,
    ) -> AppResult {
        let response = gatekeeper.manage_grant_req(payload, headers).await;

        Ok(Self::answer(trace, response))
    }

    async fn continue_req(
        State(gatekeeper): State<Arc<dyn GatekeeperModule>>,
        trace: ExtractedHeaders,
        headers: HeaderMap,
        Path(id): Path<String>,
        payload: Bytes,
    ) -> AppResult {
        let response = gatekeeper.manage_cont_req(id, payload, headers).await;

        Ok(Self::answer(trace, response))
    }

    fn answer(trace: ExtractedHeaders, response: GrantResponse) -> Response {
        let status = match &response {
            GrantResponse::Error(e) => e.error.code().class().status(),
            GrantResponse::Processing { .. } => StatusCode::ACCEPTED,
            _ => StatusCode::OK,
        };
        (status, trace.response_headers(), Json(response)).into_response()
    }
}

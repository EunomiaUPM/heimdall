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

use axum::Router;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::routing::get;
use ymir_core::errors::AppResult;
use ymir_http::extract::ExtractedHeaders;

use super::routes::status_lists;
use crate::modules::StatusListModule;

pub struct StatusListRouter {
    status: Arc<dyn StatusListModule>,
}

impl StatusListRouter {
    pub fn new(status: Arc<dyn StatusListModule>) -> Self {
        Self { status }
    }

    /// The signed status lists, open for any verifier.
    pub fn external(self) -> Router {
        Router::new()
            .route(status_lists::BY_ID, get(Self::get_list))
            .with_state(self.status)
    }

    async fn get_list(
        State(status): State<Arc<dyn StatusListModule>>,
        headers: ExtractedHeaders,
        Path((purpose, list_no)): Path<(String, i32)>,
    ) -> AppResult<impl IntoResponse> {
        let jwt = status.status_list_credential(&purpose, list_no).await?;
        Ok((
            [(CONTENT_TYPE, "application/vc+jwt")],
            headers.response_headers(),
            jwt,
        ))
    }
}

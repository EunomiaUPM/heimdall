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

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::routing::{get, post};
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_core::types::access::UserInfo;
use ymir_http::extract::ExtractedHeaders;

use super::routes::issued_vcs;
use crate::data::vc_status::Model;
use crate::modules::{IssuedVcDetails, IssuedVcsModule, StatusChange};

pub struct IssuedVcsRouter {
    issued: Arc<dyn IssuedVcsModule>,
}

impl IssuedVcsRouter {
    pub fn new(issued: Arc<dyn IssuedVcsModule>) -> Self {
        Self { issued }
    }

    /// Issued credentials and their status; mounted behind the OAuth guard.
    pub fn internal(self) -> Router {
        Router::new()
            .route(issued_vcs::ALL, get(Self::get_all))
            .route(issued_vcs::BY_ID, get(Self::get_one))
            .route(issued_vcs::REVOKE, post(Self::revoke))
            .route(issued_vcs::SUSPEND, post(Self::suspend))
            .route(issued_vcs::REINSTATE, post(Self::reinstate))
            .with_state(self.issued)
    }

    async fn get_all(
        State(issued): State<Arc<dyn IssuedVcsModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
    ) -> AppResult<(HeaderMap, Json<Vec<Model>>)> {
        let all = issued.get_all(&user).await?;
        Ok((headers.response_headers(), Json(all)))
    }

    async fn get_one(
        State(issued): State<Arc<dyn IssuedVcsModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<IssuedVcDetails>)> {
        let details = issued.get_by_id(&user, id).await?;
        Ok((headers.response_headers(), Json(details)))
    }

    async fn revoke(
        State(issued): State<Arc<dyn IssuedVcsModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<Model>)> {
        let status = issued
            .change_status(&user, id, StatusChange::Revoke)
            .await?;
        Ok((headers.response_headers(), Json(status)))
    }

    async fn suspend(
        State(issued): State<Arc<dyn IssuedVcsModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<Model>)> {
        let status = issued
            .change_status(&user, id, StatusChange::Suspend)
            .await?;
        Ok((headers.response_headers(), Json(status)))
    }

    async fn reinstate(
        State(issued): State<Arc<dyn IssuedVcsModule>>,
        user: UserInfo,
        headers: ExtractedHeaders,
        Path(id): Path<String>,
    ) -> AppResult<(HeaderMap, Json<Model>)> {
        let status = issued
            .change_status(&user, id, StatusChange::Reinstate)
            .await?;
        Ok((headers.response_headers(), Json(status)))
    }
}

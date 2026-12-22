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

use axum::extract::State;
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_dataspace::entities::participant;
use ymir_http::extract::ExtractedHeaders;

use super::routes::fed_catalog;
use crate::modules::FedCatalogModule;

/// The federated catalog: for now, only the list of participants.
pub struct FedCatalogRouter {
    federator: Arc<dyn FedCatalogModule>,
}

impl FedCatalogRouter {
    pub fn new(federator: Arc<dyn FedCatalogModule>) -> FedCatalogRouter {
        FedCatalogRouter { federator }
    }

    /// The federated catalog, at the root of the host.
    pub fn well_known(&self) -> Router {
        Router::new()
            .route(fed_catalog::CATALOG, get(Self::get_all))
            .with_state(self.federator.clone())
    }

    async fn get_all(
        State(federator): State<Arc<dyn FedCatalogModule>>,
        headers: ExtractedHeaders,
    ) -> AppResult<(HeaderMap, Json<Vec<participant::Model>>)> {
        let participants = federator.get_all().await?;
        Ok((headers.response_headers(), Json(participants)))
    }
}

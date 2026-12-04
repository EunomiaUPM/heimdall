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

//! The config heimdall booted with, read-only under `{api}/keystore/config` (root only).

use std::sync::Arc;

use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use ymir_core::errors::AppResult;
use ymir_core::types::oauth::{RoleTrait, UserInfo};

use crate::config::CoreConfig;

/// Where the keystore nests it.
pub const PREFIX: &str = "/config";

#[derive(Clone)]
pub struct ConfigRouter {
    config: Arc<CoreConfig>,
}

impl ConfigRouter {
    pub fn new(config: CoreConfig) -> Self {
        Self { config: Arc::new(config) }
    }

    pub fn router(self) -> Router {
        Router::new().route("/", get(Self::get_config)).with_state(self)
    }

    /// No secrets here: they live in the vault.
    async fn get_config(
        State(state): State<ConfigRouter>,
        user: UserInfo,
    ) -> AppResult<Json<CoreConfig>> {
        user.require_root()?;
        Ok(Json((*state.config).clone()))
    }
}

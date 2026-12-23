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

use axum::Router;
use axum::extract::Request;
use axum::http::Method;
use axum::middleware::{Next, from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use ymir_core::config::address::AddressConfigTrait;
use ymir_http::routers::OpenapiRouter;
use ymir_issuer::http::IssuerRoutes;
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
use ymir_oauth::{OauthHttpMiddleware, SessionRouter};
use ymir_verifier::http::VerifierRoutes;
use ymir_wallet_client::http::WalletRouter;

use super::routes::{
    approver, console, docs, gaia, gate, issued_vcs, minions, status_lists, wallet,
};
use super::{
    ApproverRouter, GaiaRouter, GateKeeperRouter, IssuedVcsRouter, IssuerRouter, ParticipantRouter,
    StatusListRouter, VerifierRouter,
};
use crate::config::GaiaCompliance;
use crate::core::Core;
use crate::services::HasConfig;

/// Everything heimdall serves: the public documents and the console at the root, the protocols and
/// the console's API under `/api/<version>`.
pub struct HeimdallRouter {
    core: Arc<Core>,
    validator: Arc<dyn OauthTokenValidatorTrait>,
    openapi: String,
}

impl HeimdallRouter {
    pub fn new(
        core: Arc<Core>,
        validator: Arc<dyn OauthTokenValidatorTrait>,
        openapi: String,
    ) -> Self {
        Self {
            core,
            validator,
            openapi,
        }
    }

    pub fn router(self) -> Router {
        let api = self.protocols().merge(self.console_api());
        self.documents()
            .merge(Self::console())
            .nest(&self.core.config().api_path(), api)
    }

    /// The DID document, the issuer's metadata and the participants, if it admits them.
    fn documents(&self) -> Router {
        let readable = WalletRouter::new(self.core.clone())
            .well_known()
            .merge(IssuerRouter::new(self.core.clone()).well_known());
        let documents = Self::readable_from_browsers(readable);
        match self.core.config().role().admits_participants() {
            true => documents.merge(ParticipantRouter::new(self.core.clone()).well_known()),
            false => documents,
        }
    }

    /// Open: each protocol authenticates its own calls.
    fn protocols(&self) -> Router {
        let issuer = IssuerRouter::new(self.core.clone()).external();
        let verifier = VerifierRouter::new(self.core.clone()).external();
        let gatekeeper = GateKeeperRouter::new(self.core.clone()).external();
        let lists = StatusListRouter::new(self.core.clone()).external();
        let router = Router::new()
            .nest(IssuerRoutes::PREFIX, issuer)
            .nest(VerifierRoutes::PREFIX, verifier)
            .nest(gate::PREFIX, gatekeeper)
            .nest(status_lists::PREFIX, Self::readable_from_browsers(lists))
            .nest(
                docs::PREFIX,
                OpenapiRouter::new(self.openapi.clone()).router(),
            );
        match self.core.config().gaia_compliance() {
            GaiaCompliance::Off => router,
            GaiaCompliance::Participants | GaiaCompliance::Open => {
                router.nest(gaia::PREFIX, GaiaRouter::new(self.core.clone()).external())
            }
        }
    }

    /// Behind the OAuth guard.
    fn console_api(&self) -> Router {
        let guard = from_fn_with_state(self.validator.clone(), OauthHttpMiddleware::run);
        Router::new()
            .merge(SessionRouter::router())
            .nest(
                wallet::PREFIX,
                WalletRouter::new(self.core.clone()).internal(),
            )
            .nest(
                approver::PREFIX,
                ApproverRouter::new(self.core.clone()).internal(),
            )
            .nest(
                issued_vcs::PREFIX,
                IssuedVcsRouter::new(self.core.clone()).internal(),
            )
            .nest(
                minions::PREFIX,
                ParticipantRouter::new(self.core.clone()).internal(),
            )
            .route_layer(guard)
    }

    /// The React build, under `/admin/`.
    fn console() -> Router {
        let build =
            ServeDir::new("./react/dist").fallback(ServeFile::new("./react/dist/index.html"));
        Router::new()
            .route(console::ROOT, get(Self::to_console))
            .nest_service(console::PREFIX, build)
            .layer(from_fn(Self::console_slash))
    }

    async fn to_console() -> Redirect {
        Redirect::temporary(&format!("{}/", console::PREFIX))
    }

    async fn console_slash(req: Request, next: Next) -> Response {
        if req.uri().path() == console::PREFIX {
            return Self::to_console().await.into_response();
        }
        next.run(req).await
    }

    /// Public documents the consoles of the participants read from the browser; nothing else is
    /// open to other origins.
    fn readable_from_browsers(router: Router) -> Router {
        router.layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET]),
        )
    }
}

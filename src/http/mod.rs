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

pub mod config_router;
mod fed_catalog_router;
mod gaia_router;
mod gatekeeper_router;
mod issuer_router;
mod participant_router;
pub mod routes;
mod session;
mod status_list_router;
mod vcs_router;
mod verifier_router;

pub use config_router::ConfigRouter;
pub use fed_catalog_router::FedCatalogRouter;
pub use gaia_router::GaiaRouter;
pub use gatekeeper_router::GateKeeperRouter;
pub use issuer_router::IssuerRouter;
pub use participant_router::ParticipantRouter;
pub use session::SessionHandlers;
pub use status_list_router::StatusListRouter;
pub use vcs_router::ApproverRouter;
pub use verifier_router::VerifierRouter;

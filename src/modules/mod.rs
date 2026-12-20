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

//! What heimdall does, a trait per capability.

mod approver;
mod fed_catalog;
mod gaia;
mod gatekeeper;
mod issued_vcs;
mod issuer;
mod participant;
pub mod shared;
mod status_list;
mod verifier;

pub use approver::{ApproverModule, VcDecisionApproval};
pub use fed_catalog::FedCatalogModule;
pub use gaia::GaiaModule;
pub use gatekeeper::GatekeeperModule;
pub use issued_vcs::{IssuedVcDetails, IssuedVcsModule, StatusChange};
pub use issuer::IssuerModule;
pub use participant::ParticipantModule;
pub use status_list::StatusListModule;
pub use verifier::VerifierModule;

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

//! Paths of heimdall's own routers, also used by the services that build URLs to them. They go after
//! `/api/<version>`, except the `/.well-known` documents and the console, at the root of the host.
//! ymir's routers keep theirs (`SessionRoutes`, `WalletRoutes`, `IssuerRoutes`, `VerifierRoutes`,
//! `OpenapiRouter`).

/// The authority's wallet.
pub mod wallet {
    pub const PREFIX: &str = "/wallet";
}

/// The config heimdall runs with, for root. It hangs from the keystore's own prefix.
pub mod config {
    pub const PREFIX: &str = "/config";
}

/// Participants the authority has issued credentials to.
pub mod minions {
    pub const PREFIX: &str = "/minions";
    pub const ALL: &str = "/all";
    pub const MYSELF: &str = "/myself";
    pub const BY_ID: &str = "/{id}";
}

/// Credential requests received, for an operator to approve or reject.
pub mod approver {
    pub const PREFIX: &str = "/approver";
    pub const ALL: &str = "/all";
    pub const BY_ID: &str = "/{id}";
    pub const DETAILS: &str = "/{id}/details";
}

/// GNAP, for the agents' credential requests; [`ACCESS`](gate::ACCESS) is in the DID document.
pub mod gate {
    pub const PREFIX: &str = "/gate";
    /// Grant request of an agent.
    pub const ACCESS: &str = "/access";
    /// Continuation of a grant, by its continuation id.
    pub const CONTINUE: &str = "/continue/{id}";
}

/// Gaia-X compliance by plain POST, for whoever issues labels: a VP-JWT in, the credential out
/// (`?vcid=` names it; without a type, a `gx:LabelCredential`).
pub mod gaia {
    pub const PREFIX: &str = "/gaia";
    pub const COMPLIANCE: &str = "/compliance";
    pub const COMPLIANCE_BY_TYPE: &str = "/compliance/{vc_type}";
}

/// Bitstring Status Lists of the issued credentials, for any verifier.
pub mod status_lists {
    pub const PREFIX: &str = "/status-lists";
    pub const BY_ID: &str = "/{purpose}/{list_no}";
}

/// Credentials the authority has issued, for an operator to revoke, suspend or reinstate.
pub mod issued_vcs {
    pub const PREFIX: &str = "/issued";
    pub const ALL: &str = "/all";
    pub const BY_ID: &str = "/{id}";
    pub const REVOKE: &str = "/{id}/revoke";
    pub const SUSPEND: &str = "/{id}/suspend";
    pub const REINSTATE: &str = "/{id}/reinstate";
}

/// Federated catalog: the participants of the data space, for the agents to import.
pub mod fed_catalog {
    pub const CATALOG: &str = "/.well-known/federated-catalog";
}

/// API documentation.
pub mod docs {
    pub const PREFIX: &str = "/docs";
}

/// The console, a React build.
pub mod console {
    /// Redirects to the console.
    pub const ROOT: &str = "/";
    pub const PREFIX: &str = "/admin";
}

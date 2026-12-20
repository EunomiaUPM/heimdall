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

use serde::{Deserialize, Serialize};
use ymir_client::config::{HostAliases, HostAliasesConfigTrait};
use ymir_core::config::address::{AddressConfigTrait, ApiAddress, HostConfig, HostSetConfig};
use ymir_core::config::loader::ConfigLoader;
use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_data::config::{DatabaseConfig, DatabaseConfigTrait};
use ymir_events::config::{EventsConfig, EventsConfigTrait};
use ymir_module_loader::config::{ConnectionConfig, ConnectionConfigTrait};
use ymir_oauth::config::{OauthConfig, OauthConfigTrait};
use ymir_oid4vc::verification::RequestPassing;
use ymir_trust::TrustListConfig;
use ymir_vault::config::{VaultConfig, VaultConfigTrait};
use ymir_verifier::RequestedVcs;
use ymir_wallet_client::config::{DidConfig, DidConfigTrait, WalletConfig, WalletConfigTrait};

use super::{AuthorityRole, CertConfig, ClearingHouseConfig, GaiaCompliance};

/// Heimdall's config: defaults, then its YAML file, then the `EUNOMIA_HEIMDALL__…` variables. The
/// `Live` sections can also change while it runs (`{api}/keystore/live`).
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct CoreConfig {
    address: ApiAddress,
    connection: ConnectionConfig,
    db: DatabaseConfig,
    vault: VaultConfig,
    oauth: OauthConfig,
    events: EventsConfig,
    /// Hosts heimdall reaches by another name; only in development, empty by default.
    host_aliases: HostAliases,
    wallet: WalletConfig,
    did: DidConfig,
    role: AuthorityRole,
    gaia_compliance: GaiaCompliance,
    /// The OpenAPI document of the API.
    openapi_path: String,
    /// How the presentation requests reach the holder's wallet.
    request_passing: RequestPassing,
    cert: Live<CertConfig>,
    requested_vcs: Live<RequestedVcs>,
    clearing_house: Live<ClearingHouseConfig>,
    trust_list: Live<TrustListConfig>,
}

impl Default for CoreConfig {
    fn default() -> Self {
        let hosts = HostSetConfig {
            http: HostConfig::local(1500),
            grpc: None,
        };
        Self {
            address: ApiAddress::new(hosts, "v1"),
            connection: ConnectionConfig::default(),
            db: DatabaseConfig::default(),
            vault: VaultConfig::default(),
            oauth: OauthConfig::default(),
            events: EventsConfig::default(),
            host_aliases: HostAliases::default(),
            wallet: WalletConfig::default(),
            did: DidConfig::default(),
            role: AuthorityRole::default(),
            gaia_compliance: GaiaCompliance::default(),
            openapi_path: "./static/specs/openapi/openapi.json".to_string(),
            request_passing: RequestPassing::default(),
            cert: Live::default(),
            requested_vcs: Live::default(),
            clearing_house: Live::default(),
            trust_list: Live::default(),
        }
    }
}

impl CoreConfig {
    pub fn role(&self) -> &AuthorityRole {
        &self.role
    }
    /// Who the compliance by plain POST is for: nobody, unless the role issues those credentials.
    pub fn gaia_compliance(&self) -> GaiaCompliance {
        match self.role.is_gaia() {
            true => self.gaia_compliance,
            false => GaiaCompliance::Off,
        }
    }
    pub fn openapi_path(&self) -> &str {
        &self.openapi_path
    }
    pub fn request_passing(&self) -> RequestPassing {
        self.request_passing
    }
    pub fn cert(&self) -> &Live<CertConfig> {
        &self.cert
    }
    /// The credentials asked to participants.
    pub fn requested_vcs(&self) -> &Live<RequestedVcs> {
        &self.requested_vcs
    }
    pub fn clearing_house(&self) -> &Live<ClearingHouseConfig> {
        &self.clearing_house
    }
    /// Which services of the EU trusted lists are trust anchors.
    pub fn trust_list(&self) -> &Live<TrustListConfig> {
        &self.trust_list
    }
}

impl ConfigLoader for CoreConfig {
    const ENV_PREFIX: &'static str = "EUNOMIA_HEIMDALL";

    /// Without `requested_vcs`, those of the role, which is only known once every layer is read.
    fn load(file: Option<&str>) -> Outcome<Self> {
        let mut config = Self::layered(file)?;
        if config.requested_vcs.get().vcs_requested.is_empty() {
            let vcs_requested = config.role.requested_credentials();
            config.requested_vcs = Live::new(RequestedVcs { vcs_requested });
        }
        Ok(config)
    }
}

impl AddressConfigTrait for CoreConfig {
    fn address(&self) -> &ApiAddress {
        &self.address
    }
}

impl ConnectionConfigTrait for CoreConfig {
    fn connection(&self) -> &ConnectionConfig {
        &self.connection
    }
}

impl DatabaseConfigTrait for CoreConfig {
    fn db(&self) -> &DatabaseConfig {
        &self.db
    }
}

impl VaultConfigTrait for CoreConfig {
    fn vault(&self) -> &VaultConfig {
        &self.vault
    }
}

impl OauthConfigTrait for CoreConfig {
    fn oauth(&self) -> &OauthConfig {
        &self.oauth
    }
}

impl EventsConfigTrait for CoreConfig {
    fn events(&self) -> &EventsConfig {
        &self.events
    }
}

impl HostAliasesConfigTrait for CoreConfig {
    fn host_aliases(&self) -> &HostAliases {
        &self.host_aliases
    }
}

impl WalletConfigTrait for CoreConfig {
    fn wallet_config(&self) -> &WalletConfig {
        &self.wallet
    }
}

impl DidConfigTrait for CoreConfig {
    fn did_config(&self) -> &DidConfig {
        &self.did
    }
}

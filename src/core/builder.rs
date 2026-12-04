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

use crate::config::live::HeimdallLive;
use ymir_config::live::LiveView;
use crate::config::traits::{Oid4VpServiceTrait, RoleConfigTrait};
use crate::config::types::{AuthorityRole, Oid4VpService};
use crate::config::{CoreConfig, CoreConfigTrait};
use crate::core::Core;
use crate::http::routes::{fed_catalog, gaia, gate, status_lists};
use crate::services::events::EventsService;
use crate::services::gatekeeper::gnap::{GnapConfig, GnapGateKeeperService};
use crate::services::repo::RepoForSql;
use crate::services::repo::RepoTrait;
use crate::services::vcs_builder::clearing_house::{
    ClearingHouseAuthorityConfig, ClearingHouseAuthorityVcBuilder,
};
use crate::services::vcs_builder::dataspace_authority::{
    DataSpaceAuthorityConfig, DataSpaceAuthorityVcBuilder,
};
use crate::services::vcs_builder::legal_authority::{
    LegalAuthorityConfig, LegalAuthorityVcBuilder,
};
use crate::services::vcs_builder::{EcoAuthorityBuilder, VcBuilderTrait};
use ::events::EventSinkTrait;
use std::sync::Arc;
use ymir_config::traits::{ApiConfigTrait, HostsConfigTrait, VerifyReqConfigTrait, WalletConfigTrait};
use ymir_config::types::HostType;
use ymir_core::errors::{Errors, Outcome};
use ymir_issuer::oid4vci_1_0;
use ymir_vault::{VaultService, VaultTrait};
use ymir_verifier::oid4vp_1_0;
use ymir_verifier::{VerifierTrait, oid4vp_draft20};
use ymir_wallet_client::fafnir::{FafnirConfig, FafnirService};
use ymir_wallet_client::WalletTrait;
use ymir_crypto::dids::{DidService, DidServiceType};
use ymir_wallet_client::types::WalletInstance;
use ymir_trust::CertTrust;

pub struct CoreBuilder {
    core: Core,
}

impl CoreBuilder {
    pub async fn from_config(
        config: CoreConfig,
        vault: Arc<VaultService>,
        sink: Arc<dyn EventSinkTrait>,
        trust: Arc<dyn CertTrust>,
    ) -> Outcome<Self> {
        // ===== CONFIG DERIVATIONS =====

        // The runtime config, when the process installed one (heimdall's composition does).
        let live = HeimdallLive::installed();
        let mut gnap_config = GnapConfig::from(&config);
        if let Some(live) = live {
            gnap_config = gnap_config.with_live_cert(live.view(|l| l.cert.clone()));
        }
        let requested_vcs = match live {
            Some(live) => live.view(|l| l.vcs_requested.clone()),
            None => LiveView::fixed(config.get_requested_vcs().to_vec()),
        };
        let issuer_config = oid4vci_1_0::IssuerConfig::from(&config);

        // ===== SERVICES =====
        let db_connection = vault.get_db_connection(&config).await?;
        let repo: Arc<dyn RepoTrait> = Arc::new(RepoForSql::new(db_connection));

        let vc_builder = Self::vc_builder(&config);
        let wallet = Self::wallet(&config, vault.clone()).await?;
        let arc_identity = wallet.get_identity();

        let gatekeeper = Arc::new(GnapGateKeeperService::new(gnap_config).with_trust(trust));
        let issuer = Arc::new(oid4vci_1_0::IssuerService::new(
            issuer_config,
            vault.clone(),
            arc_identity.clone(),
        ));
        let verifier: Arc<dyn VerifierTrait> = match config.oid4vp_service() {
            Oid4VpService::Draft20 => {
                let config = oid4vp_draft20::VerifierConfig::from(&config);
                Arc::new(oid4vp_draft20::VerifierService::new(config))
            }
            Oid4VpService::V1_0 => {
                let config = oid4vp_1_0::VerifierConfig::from(&config);
                Arc::new(oid4vp_1_0::VerifierService::new(
                    config,
                    vault.clone(),
                    arc_identity.clone(),
                ))
            }
        };

        let events = Arc::new(EventsService::new(sink));

        let core_config: Arc<dyn CoreConfigTrait> = Arc::new(config);

        let core = Core::new(
            wallet,
            gatekeeper,
            issuer,
            verifier,
            vc_builder,
            repo,
            core_config,
            events,
            requested_vcs,
        );

        Ok(Self { core })
    }

    pub fn build(self) -> Core {
        self.core
    }
}

impl CoreBuilder {
    /// The file's label settings, read from the runtime config when there is one.
    fn clh_config(config: &CoreConfig) -> ClearingHouseAuthorityConfig {
        let clh = ClearingHouseAuthorityConfig::from(config.clone());
        match HeimdallLive::installed() {
            Some(live) => clh.with_live_clh(live.view(|l| l.clh_config.clone())),
            None => clh,
        }
    }

    fn vc_builder(config: &CoreConfig) -> Arc<dyn VcBuilderTrait> {
        let role = config.get_role();
        match role {
            AuthorityRole::LegalAuthority => {
                let config = LegalAuthorityConfig::from(config.clone());
                Arc::new(LegalAuthorityVcBuilder::new(config))
            }
            AuthorityRole::ClearingHouse => {
                let config = Self::clh_config(config);
                Arc::new(ClearingHouseAuthorityVcBuilder::new(config))
            }
            AuthorityRole::DataSpaceAuthority => {
                let config = DataSpaceAuthorityConfig::from(config.clone());
                Arc::new(DataSpaceAuthorityVcBuilder::new(config))
            }
            AuthorityRole::EcoAuthority => {
                let legal_config = LegalAuthorityConfig::from(config.clone());
                let legal = Arc::new(LegalAuthorityVcBuilder::new(legal_config));

                let dp_config = DataSpaceAuthorityConfig::from(config.clone());
                let dp = Arc::new(DataSpaceAuthorityVcBuilder::new(dp_config));

                let config = Self::clh_config(config);
                let clh = Arc::new(ClearingHouseAuthorityVcBuilder::new(config));

                Arc::new(EcoAuthorityBuilder::new(legal, dp, clh))
            }
        }
    }

    async fn wallet(
        config: &CoreConfig,
        vault: Arc<VaultService>,
    ) -> Outcome<Arc<dyn WalletTrait>> {
        let services = Self::authority_services(config);
        match config.get_wallet() {
            WalletInstance::WaltId => Err(Errors::not_impl("Waltid is a legacy option", None)),
            WalletInstance::Fafnir => {
                let fafnir_config = FafnirConfig::from(config);
                let fafnir = FafnirService::new(fafnir_config, vault.clone(), services).await?;
                Ok(Arc::new(fafnir))
            }
        }
    }

    fn authority_services(config: &CoreConfig) -> Vec<DidService> {
        let mut services = vec![
            DidService::basic(
                DidServiceType::CredentialIssuer,
                format!(
                    "{}{}{}{}",
                    config.get_host(HostType::Http),
                    config.get_api_version(),
                    gate::PREFIX,
                    gate::ACCESS
                ),
            ),
            DidService::basic(
                DidServiceType::FederatedCatalog,
                format!(
                    "{}{}",
                    config.get_host(HostType::Http),
                    fed_catalog::CATALOG
                ),
            ),
            DidService::basic(
                DidServiceType::BitstringStatusList,
                format!(
                    "{}{}{}",
                    config.get_host(HostType::Http),
                    config.get_api_version(),
                    status_lists::PREFIX
                ),
            ),
        ];
        if config.get_role().is_gaia() {
            services.push(DidService::basic(
                DidServiceType::Other("GaiaXCompliance".to_string()),
                format!(
                    "{}{}{}{}",
                    config.get_host(HostType::Http),
                    config.get_api_version(),
                    gaia::PREFIX,
                    gaia::COMPLIANCE
                ),
            ));
        }
        services
    }
}

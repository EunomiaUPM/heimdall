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
use ymir_core::config::address::{AddressConfigTrait, HostSetConfigTrait, Transport};
use ymir_core::errors::Outcome;
use ymir_core::utils::read;
use ymir_crypto::dids::{DidService, DidServiceType};
use ymir_dataspace::PARTICIPANT_LIST_PATH;
use ymir_events::EventSinkTrait;
use ymir_issuer::services::oid4vci::IssuerService;
use ymir_module_loader::{AgentModuleTrait, BackgroundWorker, RootContext};
use ymir_oauth::token_validator::OauthTokenValidatorTrait;
use ymir_trust::CertTrustTrait;
use ymir_verifier::services::oid4vp::{VerifierConfig, VerifierService};
use ymir_wallet_client::config::{DidConfigTrait, WalletConfigTrait};
use ymir_wallet_client::services::fafnir::{FafnirConfig, FafnirService};
use ymir_wallet_client::{HasWallet, WalletTrait};

use crate::config::{CoreConfig, GaiaCompliance};
use crate::core::Core;
use crate::http::HeimdallRouter;
use crate::http::routes::{gaia, gate, status_lists};
use crate::services::events::EventsService;
use crate::services::gatekeeper::GnapGateKeeperService;
use crate::services::repo::CoreRepo;
use crate::services::vc_builder::VcBuilderService;
use crate::services::{DspCrawler, HasRepo};

/// The whole authority: protocols, console API and the console itself.
pub struct HeimdallModule {
    core: Arc<Core>,
    validator: Arc<dyn OauthTokenValidatorTrait>,
    openapi: String,
}

impl HeimdallModule {
    /// Builds the authority over its wallet, which has to be up.
    pub async fn compose(
        config: &CoreConfig,
        root: &RootContext,
        events: Arc<dyn EventSinkTrait>,
        trust: Arc<dyn CertTrustTrait>,
    ) -> Outcome<Self> {
        let address = config.address().clone();
        let fafnir = FafnirConfig::new(config.wallet_config().clone(), config.did_config().clone());
        let services = Self::did_services(config);
        let wallet = FafnirService::new(fafnir, root.vault.clone(), services).await?;
        let identity = wallet.get_identity();

        let verifier = VerifierConfig::new(address.clone(), config.request_passing());
        let core = Core {
            wallet: Arc::new(wallet),
            gatekeeper: Arc::new(GnapGateKeeperService::new(
                address.clone(),
                config.cert().clone(),
                trust,
            )),
            issuer: Arc::new(IssuerService::new(
                address,
                root.vault.clone(),
                identity.clone(),
            )),
            verifier: Arc::new(VerifierService::new(verifier, root.vault.clone(), identity)),
            vc_builder: Arc::new(VcBuilderService::new(
                config.role().clone(),
                config.clearing_house().clone(),
            )),
            repo: Arc::new(CoreRepo::new(root.db.clone())),
            events: EventsService::new(events),
            config: config.clone(),
        };
        Ok(Self {
            core: Arc::new(core),
            validator: root.validator.clone(),
            openapi: read(config.openapi_path())?,
        })
    }

    pub fn wallet(&self) -> Arc<dyn WalletTrait> {
        self.core.wallet()
    }

    /// What its DID document says it offers.
    fn did_services(config: &CoreConfig) -> Vec<DidService> {
        let host = config.hosts().url(Transport::Http);
        let api = config.base_url(Transport::Http);
        let mut services = vec![
            DidService::basic(
                DidServiceType::CredentialIssuer,
                format!("{api}{}{}", gate::PREFIX, gate::ACCESS),
            ),
            DidService::basic(
                DidServiceType::BitstringStatusList,
                format!("{api}{}", status_lists::PREFIX),
            ),
        ];
        if config.role().admits_participants() {
            services.push(DidService::basic(
                DidServiceType::ParticipantList,
                format!("{host}{PARTICIPANT_LIST_PATH}"),
            ));
        }
        if config.gaia_compliance() != GaiaCompliance::Off {
            services.push(DidService::basic(
                DidServiceType::Other("GaiaXCompliance".to_string()),
                format!("{api}{}{}", gaia::PREFIX, gaia::COMPLIANCE),
            ));
        }
        services
    }
}

impl AgentModuleTrait for HeimdallModule {
    fn name(&self) -> &'static str {
        "heimdall"
    }

    fn http(&self) -> Option<(String, Router)> {
        let router = HeimdallRouter::new(
            self.core.clone(),
            self.validator.clone(),
            self.openapi.clone(),
        );
        Some((String::new(), router.router()))
    }

    fn workers(&self) -> Vec<Box<dyn BackgroundWorker>> {
        vec![Box::new(DspCrawler::new(self.core.repo()))]
    }
}

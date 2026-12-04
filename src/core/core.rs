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

use crate::config::CoreConfigTrait;
use ymir_config::live::LiveView;
use ymir_vc::VcRequirement;
use crate::modules::{
    ApproverModule, FedCatalogModule, GaiaModule, GatekeeperModule, IssuerModule, OrchestratorTrait,
    ParticipantModule, StatusListModule, VerifierModule,
};
use crate::services::events::EventsTrait;
use crate::services::gatekeeper::GateKeeperTrait;
use crate::services::repo::RepoTrait;
use crate::services::vcs_builder::VcBuilderTrait;
use crate::services::{HasConfig, HasEvents, HasGateKeeper, HasRepo, HasVcBuilder};
use std::sync::Arc;
use ymir_wallet_client::WalletModuleTrait;
use ymir_issuer::IssuerTrait;
use ymir_verifier::VerifierTrait;
use ymir_wallet_client::WalletTrait;
use ymir_issuer::HasIssuer;
use ymir_verifier::HasVerifier;
use ymir_wallet_client::HasWallet;

pub struct Core {
    wallet: Arc<dyn WalletTrait>,
    gatekeeper: Arc<dyn GateKeeperTrait>,
    issuer: Arc<dyn IssuerTrait>,
    verifier: Arc<dyn VerifierTrait>,
    vc_builder: Arc<dyn VcBuilderTrait>,
    repo: Arc<dyn RepoTrait>,
    config: Arc<dyn CoreConfigTrait>,
    events: Arc<dyn EventsTrait>,
    requested_vcs: LiveView<Vec<VcRequirement>>,
}

impl Core {
    pub fn new(
        wallet: Arc<dyn WalletTrait>,
        gatekeeper: Arc<dyn GateKeeperTrait>,
        issuer: Arc<dyn IssuerTrait>,
        verifier: Arc<dyn VerifierTrait>,
        vc_builder: Arc<dyn VcBuilderTrait>,
        repo: Arc<dyn RepoTrait>,
        config: Arc<dyn CoreConfigTrait>,
        events: Arc<dyn EventsTrait>,
        requested_vcs: LiveView<Vec<VcRequirement>>,
    ) -> Self {
        Self {
            wallet,
            gatekeeper,
            issuer,
            verifier,
            vc_builder,
            repo,
            config,
            events,
            requested_vcs,
        }
    }
}

impl HasVerifier for Core {
    fn verifier(&self) -> Arc<dyn VerifierTrait> {
        self.verifier.clone()
    }
}

impl HasRepo for Core {
    fn repo(&self) -> Arc<dyn RepoTrait> {
        self.repo.clone()
    }
}

impl HasIssuer for Core {
    fn issuer(&self) -> Arc<dyn IssuerTrait> {
        self.issuer.clone()
    }
}

impl HasVcBuilder for Core {
    fn vc_builder(&self) -> Arc<dyn VcBuilderTrait> {
        self.vc_builder.clone()
    }
}

impl HasWallet for Core {
    fn wallet(&self) -> Arc<dyn WalletTrait> {
        self.wallet.clone()
    }
}

impl HasGateKeeper for Core {
    fn gatekeeper(&self) -> Arc<dyn GateKeeperTrait> {
        self.gatekeeper.clone()
    }
}

impl HasEvents for Core {
    fn events(&self) -> Arc<dyn EventsTrait> {
        self.events.clone()
    }
}

impl HasConfig for Core {
    fn config(&self) -> Arc<dyn CoreConfigTrait> {
        self.config.clone()
    }
    fn requested_vcs(&self) -> Vec<VcRequirement> {
        self.requested_vcs.get()
    }
}

impl WalletModuleTrait for Core {}

impl VerifierModule for Core {}
impl IssuerModule for Core {}
impl ApproverModule for Core {}
impl GatekeeperModule for Core {}
impl FedCatalogModule for Core {}
impl ParticipantModule for Core {}
impl StatusListModule for Core {}
impl GaiaModule for Core {}

impl OrchestratorTrait for Core {}

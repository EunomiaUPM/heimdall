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

use ymir_issuer::{HasIssuer, IssuerTrait};
use ymir_verifier::{HasVerifier, VerifierTrait};
use ymir_wallet_client::{HasWallet, WalletModuleTrait, WalletTrait};

use crate::config::CoreConfig;
use crate::modules::shared::{CredentialModule, GrantModule};
use crate::modules::{
    ApproverModule, FedCatalogModule, GaiaModule, GatekeeperModule, IssuedVcsModule, IssuerModule,
    ParticipantModule, StatusListModule, VerifierModule,
};
use crate::services::events::EventsService;
use crate::services::gatekeeper::GateKeeperTrait;
use crate::services::repo::RepoTrait;
use crate::services::vc_builder::VcBuilderTrait;
use crate::services::{HasConfig, HasEvents, HasGateKeeper, HasRepo, HasVcBuilder};

/// The authority: its services, and every module over them.
pub struct Core {
    pub config: CoreConfig,
    pub wallet: Arc<dyn WalletTrait>,
    pub gatekeeper: Arc<dyn GateKeeperTrait>,
    pub issuer: Arc<dyn IssuerTrait>,
    pub verifier: Arc<dyn VerifierTrait>,
    pub vc_builder: Arc<dyn VcBuilderTrait>,
    pub repo: Arc<dyn RepoTrait>,
    pub events: EventsService,
}

impl HasConfig for Core {
    fn config(&self) -> &CoreConfig {
        &self.config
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

impl HasIssuer for Core {
    fn issuer(&self) -> Arc<dyn IssuerTrait> {
        self.issuer.clone()
    }
}

impl HasVerifier for Core {
    fn verifier(&self) -> Arc<dyn VerifierTrait> {
        self.verifier.clone()
    }
}

impl HasVcBuilder for Core {
    fn vc_builder(&self) -> Arc<dyn VcBuilderTrait> {
        self.vc_builder.clone()
    }
}

impl HasRepo for Core {
    fn repo(&self) -> Arc<dyn RepoTrait> {
        self.repo.clone()
    }
}

impl HasEvents for Core {
    fn events(&self) -> &EventsService {
        &self.events
    }
}

impl WalletModuleTrait for Core {}
impl VerifierModule for Core {}
impl CredentialModule for Core {}
impl GrantModule for Core {}
impl IssuedVcsModule for Core {}
impl IssuerModule for Core {}
impl ApproverModule for Core {}
impl GatekeeperModule for Core {}
impl FedCatalogModule for Core {}
impl ParticipantModule for Core {}
impl StatusListModule for Core {}
impl GaiaModule for Core {}

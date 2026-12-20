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

use async_trait::async_trait;
use sea_orm_migration::MigrationTrait;
use ymir_boot::BootstrapServiceTrait;
use ymir_core::errors::Outcome;
use ymir_core::types::Live;
use ymir_events::{EventBus, EventsModule};
use ymir_keystore::{
    ConfigSections, IDENTITY_KEY, KeystoreListener, KeystoreModule, KeystoreStores,
    TRUST_LIST_SECTION, TrustListWorker, anchors_listeners, load_anchors,
};
use ymir_module_loader::{AgentComposer, RootContext};
use ymir_trust::{CertTrustTrait, ChainValidator, RevocationChecker, TrustAnchor};
use ymir_wallet_client::WalletTrait;

use super::HeimdallModule;
use crate::config::CoreConfig;
use crate::data;
use crate::http::{ConfigRouter, routes};

const LOGO: &str = r"
----------
 _   _  _____ ________  ________  ___   _      _
| | | ||  ___|_   _|  \/  |  _  \/ _ \ | |    | |
| |_| || |__   | | | .  . | | | / /_\ \| |    | |
|  _  ||  __|  | | | |\/| | | | |  _  || |    | |
| | | || |___ _| |_| |  | | |/ /| | | || |____| |____
\_| |_/\____/ \___/\_|  |_/___/ \_| |_/\_____/\_____/
";

/// Heimdall as a ymir agent: its config, tables and modules.
pub struct HeimdallBoot;

#[async_trait]
impl BootstrapServiceTrait for HeimdallBoot {
    type Config = CoreConfig;

    const MIGRATION_TABLE: &'static str = "seaql_heimdall_migrations";

    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        [
            data::migrations(),
            EventsModule::migrations(),
            KeystoreModule::migrations(),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    /// The saved config sections and trust anchors first: the authority is built over them.
    async fn compose(config: &CoreConfig, root: &RootContext) -> Outcome<AgentComposer> {
        let events = EventsModule::compose(root, config)?;
        let stores = KeystoreStores::build(root, events.event_sink());

        let sections = Self::sections(config, &stores);
        sections.load_saved(root.overwrite_config).await?;

        let anchors = Live::<Vec<TrustAnchor>>::default();
        load_anchors(&*stores.parameters, &anchors).await?;
        let revocation = Arc::new(RevocationChecker::default());
        let trust: Arc<dyn CertTrustTrait> =
            Arc::new(ChainValidator::new(anchors.clone()).with_revocation(revocation));

        let heimdall =
            HeimdallModule::compose(config, root, events.event_sink(), trust.clone()).await?;

        let bus = events.event_bus();
        let keystore = KeystoreModule::compose_with_stores(config, root, stores.clone())
            .system_only()
            .with_identity_trust(trust)
            .with_sections(sections)
            .with_routes(
                routes::config::PREFIX,
                ConfigRouter::new(config.clone()).router(),
            )
            .with_listener(Self::identity_rebind(bus.clone(), heimdall.wallet()))
            .with_trust_list(TrustListWorker::new(
                bus.clone(),
                stores.parameters.clone(),
                config.trust_list().clone(),
            )?);
        let keystore = anchors_listeners(bus, stores.parameters, anchors)
            .into_iter()
            .fold(keystore, KeystoreModule::with_listener);

        Ok(AgentComposer::new()
            .register(events)
            .register(keystore)
            .register(heimdall))
    }

    fn banner(big_name: &str) -> String {
        format!("{LOGO}\nStarting {big_name}\nUPM Dataspace multistack agent")
    }
}

impl HeimdallBoot {
    /// What can change at runtime; the label only matters to whoever issues it.
    fn sections(config: &CoreConfig, stores: &KeystoreStores) -> ConfigSections {
        let sections = ConfigSections::new(stores.parameters.clone())
            .with("cert", config.cert().clone())
            .with("requested_vcs", config.requested_vcs().clone())
            .with(TRUST_LIST_SECTION, config.trust_list().clone());
        match config.role().is_gaia() {
            true => sections.with("clearing_house", config.clearing_house().clone()),
            false => sections,
        }
    }

    /// When the certificate changes (`{api}/keystore/identity`), the wallet takes the new key.
    fn identity_rebind(bus: EventBus, wallet: Arc<dyn WalletTrait>) -> KeystoreListener {
        KeystoreListener::new("identity-rebind", bus, IDENTITY_KEY, move || {
            let wallet = wallet.clone();
            async move { wallet.rebind_identity().await }
        })
    }
}

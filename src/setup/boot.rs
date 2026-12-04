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

//! Heimdall as a ymir agent: config, migrations, composition and banner.

use std::sync::Arc;

use events::setup::EventsModule;
use events::NoopEventSink;
use sea_orm_migration::{MigrationTrait, MigratorTrait};
use ymir_boot::BootstrapServiceTrait;
use ymir_config::traits::ApiConfigTrait;
use ymir_core::errors::Outcome;
use ymir_keystore::{IDENTITY_KEY, KeystoreListener, KeystoreModule, LiveConfig, TrustListWorker, anchors_listeners, load_anchors};
use ymir_trust::{CertTrust, ChainValidator, LiveAnchors, RevocationChecker};
use ymir_wallet_client::HasWallet;
use ymir_module_loader::root_context::RootContext;
use ymir_module_loader::service_composer::ServiceComposer;

use crate::config::CoreConfig;
use crate::config::live::HeimdallLive;
use crate::core::CoreBuilder;
use crate::data::Migrator;
use crate::http::{config_router, ConfigRouter};
use crate::setup::composition::{
    ApproverPlane, ConsolePlane, FedCatalogPlane, GatekeeperPlane, IssuerPlane, ParticipantsPlane,
    GaiaPlane, PlaneContext, StatusListPlane, VerifierPlane, WalletPlane,
};

pub const SERVICE_NAME: &str = "heimdall";
pub const SERVICE_BIG_NAME: &str = "Heimdall Authority";

const BANNER: &str = r"
----------
 _   _  _____ ________  ________  ___   _      _     
| | | ||  ___|_   _|  \/  |  _  \/ _ \ | |    | |    
| |_| || |__   | | | .  . | | | / /_\ \| |    | |    
|  _  ||  __|  | | | |\/| | | | |  _  || |    | |    
| | | || |___ _| |_| |  | | |/ /| | | || |____| |____
\_| |_/\____/ \___/\_|  |_/___/ \_| |_/\_____/\_____/

Starting Heimdall Authority ⚡🛡️
UPM Dataspace multistack agent
Show some love on https://github.com/EunomiaUPM/heimdall

----------

";

pub struct HeimdallBoot;

#[async_trait::async_trait]
impl BootstrapServiceTrait for HeimdallBoot {
    type Config = CoreConfig;

    const MIGRATION_TABLE: &'static str = "seaql_heimdall_migrations";

    fn banner(_big_name: &str) -> String {
        BANNER.to_string()
    }

    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        [Migrator::migrations(), EventsModule::migrations(), KeystoreModule::migrations()]
            .into_iter()
            .flatten()
            .collect()
    }

    /// One `Core` shared by every plane, publishing to the bus heimdall hosts.
    async fn compose(config: &CoreConfig, root: &RootContext) -> Outcome<ServiceComposer> {
        let events = EventsModule::compose(root);
        let sink = NoopEventSink::or_bus(Some(events.event_bus()));
        // The runtime config first: the saved one, else the file's; the core reads it from here.
        let (parameters, _) = KeystoreModule::build_stores(root, sink.clone());
        let from_file = HeimdallLive::from_config(config);
        let live = HeimdallLive::install(
            LiveConfig::saved_or(&*parameters, HeimdallLive::validate, from_file).await,
        );
        // Trust anchors: `/trust/anchors` (by hand) and `/trust/eu-list` (the EU lists), reloaded on change.
        let anchors = Arc::new(LiveAnchors::default());
        if let Err(e) = load_anchors(&*parameters, &anchors).await {
            tracing::warn!(error = %e, "Trust anchors not read; none for now");
        }
        let trust: Arc<dyn CertTrust> = Arc::new(
            ChainValidator::new(anchors.clone()).with_revocation(Arc::new(RevocationChecker::default())),
        );
        let core = Arc::new(
            CoreBuilder::from_config(config.clone(), root.vault.clone(), sink.clone(), trust.clone())
                .await?
                .build(),
        );
        // When the certificate changes (`{api}/keystore/identity`), the wallet takes the new key.
        let wallet = core.wallet();
        let rebind = KeystoreListener::new("identity-rebind", events.event_bus(), IDENTITY_KEY, move || {
            let wallet = wallet.clone();
            async move { wallet.rebind_identity().await }
        });
        let ctx = PlaneContext::new(core, config.get_api_version(), root.validator.clone());
        // The agent's own parameters and secrets (heimdall has no per-user ones) and, under
        // `{api}/keystore/live`, the runtime config.
        let keystore = KeystoreModule::compose(config, root, sink)
            .system_only()
            // .with_identity()
            .with_identity_trust(trust)
            .with_listener(rebind)
            .with_trust_list(TrustListWorker::new(
                events.event_bus(),
                parameters.clone(),
                live.view(|l| l.trust_list.clone()),
            ));
        let keystore = anchors_listeners(events.event_bus(), parameters, anchors)
            .into_iter()
            .fold(keystore, KeystoreModule::with_listener);
        let live = LiveConfig::new(live, keystore.parameter_store(), HeimdallLive::validate);
        let keystore = keystore
            .with_routes(ymir_keystore::routes::live::PREFIX, live.router())
            // `{api}/keystore/config`: the config it booted with, read-only.
            .with_routes(config_router::PREFIX, ConfigRouter::new(config.clone()).router());
        Ok(ServiceComposer::new()
            .register(events)
            // .register(KeystoreModule::compose(config, root, sink).system_only())
            .register(keystore)
            .register(WalletPlane::new(ctx.clone()))
            .register(IssuerPlane::new(ctx.clone()))
            .register(VerifierPlane::new(ctx.clone()))
            .register(GatekeeperPlane::new(ctx.clone()))
            .register(ApproverPlane::new(ctx.clone()))
            .register(StatusListPlane::new(ctx.clone()))
            .register(GaiaPlane::new(ctx.clone()))
            .register(ParticipantsPlane::new(ctx.clone()))
            .register(FedCatalogPlane::new(ctx.clone()))
            .register(ConsolePlane::new(ctx, config.get_openapi()?)))
    }
}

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

use std::env::consts::EXE_SUFFIX;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ymir_core::config::address::{ApiAddress, HostConfig, HostSetConfig};
use ymir_core::types::TextSecret;
use ymir_crypto::dids::{IDENTITY_CERT, IDENTITY_PRIVATE_KEY};
use ymir_crypto::keys::KeyPem;
use ymir_vault::{FileVault, VaultTrait};
use ymir_wallet_client::config::{DidConfig, WalletConfig};
use ymir_wallet_client::services::fafnir::{FafnirConfig, FafnirService};

use super::service::{Service, free_port};

/// A fafnir in `dir`, on SQLite, answering.
pub async fn start_wallet(dir: PathBuf) -> Service {
    std::fs::create_dir_all(&dir).unwrap();
    let mut wallet = Service::new(fafnir(), dir, free_port());
    let dir = wallet.dir.display();
    wallet.configure(&format!(
        "address: {{ http: {{ port: {} }} }}\n\
         db: {{ engine: sqlite, path: '{dir}/wallet.db' }}\n\
         vault: {{ backend: file, dir: '{dir}/store', seed_dir: '{dir}' }}\n",
        wallet.port
    ));
    wallet.setup();
    wallet.start(&[]).await;
    wallet
}

/// The client of `wallet` for an agent with this key and certificate.
pub async fn connect(wallet: &Service, key: &str, cert: &str) -> FafnirService {
    let vault: Arc<dyn VaultTrait> = Arc::new(FileVault::new(wallet.dir.join("agent")));
    let key = KeyPem::priv_from_pem(key.trim()).unwrap();
    vault.write(&IDENTITY_PRIVATE_KEY, &key).await.unwrap();
    let cert = TextSecret::new(cert.to_string());
    vault.write(&IDENTITY_CERT, &cert).await.unwrap();

    let http = HostConfig {
        protocol: "http".to_string(),
        host: "127.0.0.1".to_string(),
        port: Some(wallet.port),
        internal_port: None,
    };
    let config = WalletConfig {
        api: ApiAddress::new(HostSetConfig { http, grpc: None }, "v1"),
        ..Default::default()
    };
    let config = FafnirConfig::new(config, DidConfig::Jwk);
    FafnirService::new(config, vault, vec![]).await.unwrap()
}

fn fafnir() -> PathBuf {
    let sibling = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../fafnir-wallet/target/debug")
        .join(format!("fafnir-wallet{EXE_SUFFIX}"));
    let binary = std::env::var("FAFNIR_BIN").map_or(sibling, PathBuf::from);
    assert!(
        binary.exists(),
        "no fafnir at {}: build it there, or give another in FAFNIR_BIN",
        binary.display()
    );
    binary
}

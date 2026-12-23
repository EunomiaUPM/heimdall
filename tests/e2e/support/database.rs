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

use std::path::Path;

use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use serde_json::json;
use url::Url;

/// An empty database for heimdall: a new SQLite file or, with
/// `E2E_POSTGRES=postgres://user:password@host:port`, a new database there.
pub struct TestDatabase {
    /// The `db` section of the config.
    pub config: String,
    url: String,
}

impl TestDatabase {
    /// Called `name`, for the heimdall in `dir`, where its credentials go.
    pub async fn empty(name: &str, dir: &Path) -> Self {
        match std::env::var("E2E_POSTGRES") {
            Ok(server) => Self::postgres(&server, name, dir).await,
            Err(_) => Self::sqlite(dir),
        }
    }

    pub async fn connect(&self) -> DatabaseConnection {
        Database::connect(&self.url).await.unwrap()
    }

    fn sqlite(dir: &Path) -> Self {
        let file = dir.join("heimdall.db");
        Self {
            config: format!("{{ engine: sqlite, path: '{}' }}", file.display()),
            url: format!("sqlite://{}", file.display()),
        }
    }

    async fn postgres(server: &str, name: &str, dir: &Path) -> Self {
        let admin = Database::connect(format!("{server}/postgres"))
            .await
            .unwrap();
        for sql in [
            format!("DROP DATABASE IF EXISTS {name}"),
            format!("CREATE DATABASE {name}"),
        ] {
            admin.execute_unprepared(&sql).await.unwrap();
        }

        let url = Url::parse(server).unwrap();
        let credentials = json!({
            "user": url.username(),
            "password": url.password().unwrap_or_default(),
        });
        std::fs::write(dir.join("secrets/db.json"), credentials.to_string()).unwrap();

        let host = url.host_str().unwrap();
        let port = url.port().unwrap_or(5432);
        Self {
            config: format!("{{ engine: postgres, host: '{host}', port: {port}, name: {name} }}"),
            url: format!("{server}/{name}"),
        }
    }
}

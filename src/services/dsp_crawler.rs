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
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;
use tracing::warn;
use ymir_client::{ClientExt, http_client};
use ymir_core::errors::Outcome;
use ymir_dataspace::entities::participant::Model;
use ymir_dataspace::{DspEndpoint, ParticipantType};
use ymir_module_loader::BackgroundWorker;

use super::repo::RepoTrait;

/// Seconds between rounds, unless `DSP_CRAWL_INTERVAL_SECS` says otherwise.
const DSP_CRAWL_SECS: u64 = 300;

/// Keeps the DSP versions of every agent in `extra_fields.dsp`, for the list of participants.
pub struct DspCrawler {
    repo: Arc<dyn RepoTrait>,
}

impl DspCrawler {
    pub fn new(repo: Arc<dyn RepoTrait>) -> Self {
        Self { repo }
    }

    /// Asks one agent; if it does not answer, its last versions stay.
    pub async fn crawl(&self, participant: Model) {
        if participant.participant_type != ParticipantType::Agent {
            return;
        }
        let base_url = participant.base_url.trim_end_matches('/').to_string();
        let url = format!("{base_url}/.well-known/dspace-version");
        let versions: Value = match http_client().get_json(&url, None).await {
            Ok(versions) => versions,
            Err(e) => {
                warn!("No DSP versions from {url}: {e}");
                return;
            }
        };
        let Some(path) = versions["protocolVersions"][0]["path"].as_str() else {
            warn!("No DSP path in {url}");
            return;
        };
        let path = path.trim_end_matches('/');
        let base = match path.starts_with("http") {
            true => path.to_string(),
            false => format!("{base_url}{path}"),
        };
        let endpoint = DspEndpoint {
            base,
            versions: versions["protocolVersions"].clone(),
        };
        if let Err(e) = self.save(&participant.participant_id, endpoint).await {
            e.log();
        }
    }

    /// Over the participant as it is now: it may have changed while the agent answered.
    async fn save(&self, participant_id: &str, endpoint: DspEndpoint) -> Outcome<()> {
        let repo = self.repo.participant();
        let mut participant = repo.get_by_id(participant_id).await?;
        if !participant.extra_fields.is_object() {
            participant.extra_fields = json!({});
        }
        participant.extra_fields["dsp"] = json!({
            "base": endpoint.base,
            "versions": endpoint.versions,
            "checked_at": Utc::now(),
        });
        repo.touch(participant).await?;
        Ok(())
    }

    async fn crawl_all(&self) {
        match self.repo.participant().get_all(None, None).await {
            Ok(participants) => {
                for participant in participants {
                    self.crawl(participant).await;
                }
            }
            Err(e) => e.log(),
        }
    }

    /// Now, and then every round.
    async fn keep_crawling(&self) {
        let secs = std::env::var("DSP_CRAWL_INTERVAL_SECS")
            .ok()
            .and_then(|secs| secs.parse().ok())
            .unwrap_or(DSP_CRAWL_SECS);
        let mut ticks = tokio::time::interval(Duration::from_secs(secs));
        loop {
            ticks.tick().await;
            self.crawl_all().await;
        }
    }
}

#[async_trait]
impl BackgroundWorker for DspCrawler {
    fn name(&self) -> &'static str {
        "dsp-crawler"
    }

    async fn run(self: Box<Self>, token: CancellationToken) -> Outcome<()> {
        tokio::select! {
            _ = token.cancelled() => {}
            _ = self.keep_crawling() => {}
        }
        Ok(())
    }
}

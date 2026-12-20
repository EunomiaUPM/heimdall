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

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ymir_core::errors::{Errors, OrNoneExt, Outcome};
use ymir_core::types::access::{RoleTrait, UserInfo};
use ymir_gnap::GrantStatus;
use ymir_gnap::entities::received_grant::Model;
use ymir_gnap::finish::InteractionFinishResponse;
use ymir_gnap::grant_request::GrantKind;

use super::shared::GrantModule;
use crate::errors::RequestErrors;
use crate::services::HasGateKeeper;

#[async_trait]
pub trait ApproverModule: GrantModule + HasGateKeeper + Send + Sync + 'static {
    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn manage_req(
        &self,
        user: &UserInfo,
        id: String,
        payload: VcDecisionApproval,
    ) -> Outcome<InteractionFinishResponse> {
        let grant = self.repo().recv_grant().get_by_id(&id).await?;
        user.ensure_handles(&grant.role, &id)?;
        if grant.status != GrantStatus::Processing {
            return Err(Errors::not_awaiting_decision(id));
        }
        let interaction = self
            .repo()
            .recv_interaction()
            .get_latest_by_grant(&id)
            .await?;

        let result = if payload.approve {
            self.set_status(grant, GrantStatus::Approved).await?;
            Ok(())
        } else {
            self.set_status(grant, GrantStatus::Finalized).await?;
            Err(Errors::crazy("Petition rejected due to internal decisions"))
        };

        let told = self
            .gatekeeper()
            .finish_interaction(&interaction, result)
            .await;
        if payload.approve && told.is_err() {
            self.await_decision_again(&id).await?;
        }
        told
    }

    /// An approval its client did not hear of: the operator can repeat it.
    async fn await_decision_again(&self, id: &str) -> Outcome<()> {
        let grant = self.repo().recv_grant().get_by_id(id).await?;
        if grant.status == GrantStatus::Approved {
            self.set_status(grant, GrantStatus::Processing).await?;
        }
        Ok(())
    }
    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn get_all(&self, user: &UserInfo) -> Outcome<Vec<Model>> {
        let grants = self.repo().recv_grant().get_all(None, None).await?;
        Ok(grants
            .into_iter()
            .filter(|grant| grant.kind == GrantKind::CredentialRequest)
            .filter(|grant| user.sees_team(&grant.role, &grant.visibility))
            .collect())
    }
    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn get_by_id(&self, user: &UserInfo, id: String) -> Outcome<Model> {
        let grant = self.repo().recv_grant().get_by_id(&id).await?;
        user.ensure_sees_team(&grant.role, &grant.visibility, &id)?;
        Ok(grant)
    }

    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn get_by_id_with_details(&self, user: &UserInfo, id: String) -> Outcome<Value> {
        let grant = self.repo().recv_grant().get_by_id(&id).await?;
        user.ensure_sees_team(&grant.role, &grant.visibility, &id)?;
        let issuance = self.repo().issuance().get_by_id(&id).await?;
        let interaction = self
            .repo()
            .recv_interaction()
            .get_latest_by_grant(&id)
            .await
            .or_none()?;
        let verification = self
            .repo()
            .recv_verification()
            .get_latest_by_grant(&id)
            .await
            .or_none()?;
        Ok(json!({
            "grant": grant,
            "issuance": issuance,
            "interaction": interaction,
            "verification": verification,
        }))
    }
}

/// What an operator decides about a request.
#[derive(Debug, Deserialize, Serialize)]
pub struct VcDecisionApproval {
    pub approve: bool,
}

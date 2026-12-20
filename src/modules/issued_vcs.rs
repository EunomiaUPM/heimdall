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

use std::cmp::Reverse;
use std::collections::HashMap;

use async_trait::async_trait;
use chrono::Utc;
use serde::Serialize;
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::access::{RoleTrait, UserInfo};

use crate::data::vc_status::Model;
use crate::services::events::EventAction;
use crate::services::events::payloads::VcStatusEvent;
use crate::services::{HasEvents, HasRepo};

/// The credentials issued, for an operator to see them and change their status.
#[async_trait]
pub trait IssuedVcsModule: HasRepo + HasEvents + Send + Sync + 'static {
    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn get_all(&self, user: &UserInfo) -> Outcome<Vec<Model>> {
        let grants: HashMap<String, _> = self
            .repo()
            .recv_grant()
            .get_all(None, None)
            .await?
            .into_iter()
            .map(|grant| (grant.id.clone(), grant))
            .collect();
        let mut issued = self.repo().vc_status().get_all(None, None).await?;
        issued.sort_by_key(|vc| Reverse(vc.issued_at));
        Ok(issued
            .into_iter()
            .filter(|vc| {
                grants
                    .get(&vc.issuance_id)
                    .is_some_and(|grant| user.sees_team(&grant.role, &grant.visibility))
            })
            .collect())
    }

    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id()))]
    async fn get_by_id(&self, user: &UserInfo, id: String) -> Outcome<IssuedVcDetails> {
        let grant = self.repo().recv_grant().get_by_id(&id).await?;
        user.ensure_sees_team(&grant.role, &grant.visibility, &id)?;
        let status = self.repo().vc_status().get_by_issuance(&id).await?;
        let issuance = self.repo().issuance().get_by_id(&id).await?;
        Ok(IssuedVcDetails {
            status,
            credential: issuance.credential,
        })
    }

    #[tracing::instrument(level = "info", skip_all, err, fields(user = %user.id(), action = change.action().as_str()))]
    async fn change_status(
        &self,
        user: &UserInfo,
        id: String,
        change: StatusChange,
    ) -> Outcome<Model> {
        let grant = self.repo().recv_grant().get_by_id(&id).await?;
        user.ensure_handles(&grant.role, &id)?;
        let mut status = self.repo().vc_status().get_by_issuance(&id).await?;
        if status.revoked_at.is_some() {
            return Err(Errors::forbidden("The credential is revoked"));
        }

        match change {
            StatusChange::Revoke => status.revoked_at = Some(Utc::now()),
            StatusChange::Suspend => status.suspended_at = status.suspended_at.or(Some(Utc::now())),
            StatusChange::Reinstate => status.suspended_at = None,
        }
        let status = self.repo().vc_status().update(status).await?;
        self.events()
            .emit(&grant, &VcStatusEvent::new(&status, change.action()))
            .await;
        Ok(status)
    }
}

/// An issued credential with its status and, if signed, its JWT.
#[derive(Serialize)]
pub struct IssuedVcDetails {
    #[serde(flatten)]
    pub status: Model,
    pub credential: Option<String>,
}

#[derive(Clone, Copy)]
pub enum StatusChange {
    Revoke,
    Suspend,
    Reinstate,
}

impl StatusChange {
    pub fn action(&self) -> EventAction {
        match self {
            StatusChange::Revoke => EventAction::Revoke,
            StatusChange::Suspend => EventAction::Suspend,
            StatusChange::Reinstate => EventAction::Reinstate,
        }
    }
}

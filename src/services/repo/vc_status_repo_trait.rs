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

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use ymir_core::errors::Outcome;
use ymir_data::repo::traits::CrudRepoTrait;
use ymir_vc::status::StatusPurpose;
use ymir_vc::types::VcType;

use crate::data::vc_status::{Model, Plan};

/// The status of the credentials issued, by credential id.
///
/// `create` and `delete` come with the CRUD, but nothing here uses them: new rows go through
/// `allocate`, and without its row a credential could not be revoked.
#[async_trait]
pub trait VcStatusRepoTrait: CrudRepoTrait<Model, Model> {
    /// Stores it at a free place, at random, in the last status list; a credential that already
    /// has one keeps it.
    async fn allocate(&self, plan: Plan) -> Outcome<Model>;
    async fn get_by_issuance(&self, issuance_id: &str) -> Outcome<Model>;
    async fn last_list_no(&self) -> Outcome<i32>;
    /// Who holds a credential of `vc_type` issued after `since`, neither revoked nor suspended.
    async fn holders_in_force(
        &self,
        vc_type: &VcType,
        since: DateTime<Utc>,
    ) -> Outcome<Vec<String>>;
    /// The places of the list marked for `purpose`.
    async fn marked_indices(&self, list_no: i32, purpose: StatusPurpose) -> Outcome<Vec<i32>>;
}

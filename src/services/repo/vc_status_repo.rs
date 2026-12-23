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
use rand::Rng;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DbErr, EntityTrait, IntoActiveModel, PaginatorTrait,
    QueryFilter, QuerySelect, SqlErr,
};
use ymir_core::errors::{Errors, OrNoneExt, Outcome};
use ymir_data::repo::sea_orm::SeaOrmRepo;
use ymir_vc::status::{MIN_STATUS_LIST_BITS, StatusPurpose};
use ymir_vc::types::VcType;

use super::VcStatusRepoTrait;
use crate::data::vc_status::{Column, Entity, Model, Plan};

pub const STATUS_LIST_CAPACITY: i32 = MIN_STATUS_LIST_BITS as i32;
const MAX_FILL: u64 = (STATUS_LIST_CAPACITY / 2) as u64;
const MAX_TRIES: usize = 32;

#[async_trait]
impl VcStatusRepoTrait for SeaOrmRepo<Entity> {
    async fn allocate(&self, plan: Plan) -> Outcome<Model> {
        let id = plan.credential_id.clone();
        let same = || self.find_one(Entity::find_by_id(id.as_str()), "credential_id", &id);
        if let Some(model) = same().await.or_none()? {
            return Ok(model);
        }

        let mut list_no = self.last_list_no().await?;
        let used = Entity::find()
            .filter(Column::ListNo.eq(list_no))
            .count(self.db())
            .await
            .map_err(db_err)?;
        if used >= MAX_FILL {
            list_no += 1;
        }

        for _ in 0..MAX_TRIES {
            let idx = rand::thread_rng().gen_range(0..STATUS_LIST_CAPACITY);
            let model = plan.clone().at(list_no, idx).into_active_model();
            match model.reset_all().insert(self.db()).await {
                Ok(model) => return Ok(model),
                // The place was taken, or the credential itself stored meanwhile.
                Err(e) if matches!(e.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                    if let Some(model) = same().await.or_none()? {
                        return Ok(model);
                    }
                }
                Err(e) => return Err(db_err(e)),
            }
        }
        Err(Errors::db("Unable to allocate a status list index"))
    }

    async fn get_by_issuance(&self, issuance_id: &str) -> Outcome<Model> {
        let query = Entity::find().filter(Column::IssuanceId.eq(issuance_id));
        self.find_one(query, "issuance_id", issuance_id).await
    }

    async fn last_list_no(&self) -> Outcome<i32> {
        let last: Option<Option<i32>> = Entity::find()
            .select_only()
            .column_as(Column::ListNo.max(), "list_no")
            .into_tuple()
            .one(self.db())
            .await
            .map_err(db_err)?;
        Ok(last.flatten().unwrap_or(0))
    }

    async fn holders_in_force(
        &self,
        vc_type: &VcType,
        since: DateTime<Utc>,
    ) -> Outcome<Vec<String>> {
        Entity::find()
            .select_only()
            .column(Column::HolderDid)
            .distinct()
            .filter(Column::VcType.eq(vc_type.to_string()))
            .filter(Column::IssuedAt.gt(since))
            .filter(Column::RevokedAt.is_null())
            .filter(Column::SuspendedAt.is_null())
            .into_tuple()
            .all(self.db())
            .await
            .map_err(db_err)
    }

    async fn marked_indices(&self, list_no: i32, purpose: StatusPurpose) -> Outcome<Vec<i32>> {
        let marked = match purpose {
            StatusPurpose::Revocation => Column::RevokedAt.is_not_null(),
            StatusPurpose::Suspension => Column::SuspendedAt.is_not_null(),
            _ => return Ok(vec![]),
        };
        Entity::find()
            .select_only()
            .column(Column::Idx)
            .filter(Column::ListNo.eq(list_no))
            .filter(marked)
            .into_tuple()
            .all(self.db())
            .await
            .map_err(db_err)
    }
}

fn db_err(e: DbErr) -> Errors {
    Errors::db("Error accessing vc_status").with_source(e)
}

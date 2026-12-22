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

use sea_orm::DatabaseConnection;
use ymir_data::repo::sea_orm::SeaOrmRepo;
use ymir_data::repo::traits::received::{
    RecvGrantRepoTrait, RecvInteractionRepoTrait, RecvVerificationRepoTrait,
};
use ymir_data::repo::traits::shared::{IssuanceRepoTrait, ParticipantRepoTrait};
use ymir_dataspace::entities::participant;
use ymir_gnap::entities::{received_grant, received_interaction};
use ymir_oid4vc::entities::{issuance, received_verification};

use super::{RepoTrait, VcStatusRepoTrait};
use crate::data::vc_status;

pub struct CoreRepo {
    recv_grant: Arc<dyn RecvGrantRepoTrait>,
    recv_interaction: Arc<dyn RecvInteractionRepoTrait>,
    recv_verification: Arc<dyn RecvVerificationRepoTrait>,
    issuance: Arc<dyn IssuanceRepoTrait>,
    participant: Arc<dyn ParticipantRepoTrait>,
    vc_status: Arc<dyn VcStatusRepoTrait>,
}

impl CoreRepo {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            recv_grant: Arc::new(SeaOrmRepo::<received_grant::Entity>::new(db.clone())),
            recv_interaction: Arc::new(SeaOrmRepo::<received_interaction::Entity>::new(db.clone())),
            recv_verification: Arc::new(SeaOrmRepo::<received_verification::Entity>::new(
                db.clone(),
            )),
            issuance: Arc::new(SeaOrmRepo::<issuance::Entity>::new(db.clone())),
            participant: Arc::new(SeaOrmRepo::<participant::Entity>::new(db.clone())),
            vc_status: Arc::new(SeaOrmRepo::<vc_status::Entity>::new(db)),
        }
    }
}

impl RepoTrait for CoreRepo {
    fn recv_grant(&self) -> Arc<dyn RecvGrantRepoTrait> {
        self.recv_grant.clone()
    }
    fn recv_interaction(&self) -> Arc<dyn RecvInteractionRepoTrait> {
        self.recv_interaction.clone()
    }
    fn recv_verification(&self) -> Arc<dyn RecvVerificationRepoTrait> {
        self.recv_verification.clone()
    }
    fn participant(&self) -> Arc<dyn ParticipantRepoTrait> {
        self.participant.clone()
    }
    fn issuance(&self) -> Arc<dyn IssuanceRepoTrait> {
        self.issuance.clone()
    }
    fn vc_status(&self) -> Arc<dyn VcStatusRepoTrait> {
        self.vc_status.clone()
    }
}

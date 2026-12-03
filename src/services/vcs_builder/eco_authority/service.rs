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

use std::sync::Arc;

use ymir_data::entities::shared::issuance;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::jwt::JwtClaims;
use ymir_vc::VcPayload;
use ymir_vc::VcTypeConfig;

use crate::config::traits::RoleConfigTrait;
use crate::config::types::AuthorityRole;
use crate::services::vcs_builder::clearing_house::ClearingHouseAuthorityVcBuilder;
use crate::services::vcs_builder::dataspace_authority::DataSpaceAuthorityVcBuilder;
use crate::services::vcs_builder::legal_authority::LegalAuthorityVcBuilder;
use crate::services::vcs_builder::VcBuilderTrait;
use ymir_gaiax::vc_types as gx;
use ymir_vc::vc_specs::dataspace as ds;

pub struct EcoAuthorityBuilder {
    legal: Arc<LegalAuthorityVcBuilder>,
    dataspace: Arc<DataSpaceAuthorityVcBuilder>,
    clearing_house: Arc<ClearingHouseAuthorityVcBuilder>,
}

impl EcoAuthorityBuilder {
    pub fn new(
        legal: Arc<LegalAuthorityVcBuilder>,
        dataspace: Arc<DataSpaceAuthorityVcBuilder>,
        clearing_house: Arc<ClearingHouseAuthorityVcBuilder>,
    ) -> Self {
        Self {
            legal,
            dataspace,
            clearing_house,
        }
    }
}

impl RoleConfigTrait for EcoAuthorityBuilder {
    fn get_role(&self) -> &AuthorityRole {
        &AuthorityRole::EcoAuthority
    }
}

impl VcBuilderTrait for EcoAuthorityBuilder {
    fn build_vc(&self, model: &issuance::Model, vc_config: VcTypeConfig) -> Outcome<JwtClaims<VcPayload>> {
        // VcType is open: no `match` on its consts.
        let t = vc_config.vc_type().clone();
        if gx::is_registration_number(&t) {
            self.legal.build_vc(&model, vc_config)
        } else if [ds::PARTICIPANT, ds::PREMIUM].contains(&t) {
            self.dataspace.build_vc(model, vc_config)
        } else if [gx::LABEL, gx::PARTICIPANT_COMPLIANCE].contains(&t) {
            self.clearing_house.build_vc(model, vc_config)
        } else {
            Err(Errors::unauthorized(
                format!("Cannot issue vc type: {}", vc_config.vc_type()),
                None,
            ))
        }
    }
}

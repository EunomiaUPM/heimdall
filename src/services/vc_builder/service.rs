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

use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::Live;
use ymir_crypto::jwt::JwtClaims;
use ymir_dataspace::vc_types as ds;
use ymir_gaiax::vc_types as gx;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::VcTypeConfig;
use ymir_vc::vcs::VcPayload;

use super::subjects::{label, participant, registration_number};
use super::{VcBuilderTrait, claims};
use crate::config::{AuthorityRole, ClearingHouseConfig};

/// [`VcBuilderTrait`] for every role: the type says whose credential it is.
pub struct VcBuilderService {
    role: AuthorityRole,
    clearing_house: Live<ClearingHouseConfig>,
}

impl VcBuilderService {
    pub fn new(role: AuthorityRole, clearing_house: Live<ClearingHouseConfig>) -> Self {
        Self {
            role,
            clearing_house,
        }
    }
}

impl VcBuilderTrait for VcBuilderService {
    fn build_vc(
        &self,
        issuance: &issuance::Model,
        vc_config: &VcTypeConfig,
    ) -> Outcome<JwtClaims<VcPayload>> {
        self.role.ensure_issues(vc_config)?;
        let vc_type = vc_config.vc_type();

        let subject = if gx::is_registration_number(vc_type) {
            registration_number::subject(issuance, vc_type)?
        } else if [gx::LABEL, gx::PARTICIPANT_COMPLIANCE].contains(vc_type) {
            label::subject(issuance, vc_type, &self.clearing_house.get())?
        } else if [ds::PARTICIPANT, ds::PREMIUM, ds::CATALOG].contains(vc_type) {
            participant::subject(issuance)?
        } else {
            return Err(Errors::not_impl(format!("Cannot issue {vc_type}")));
        };
        claims::of(issuance, vc_type, subject)
    }
}

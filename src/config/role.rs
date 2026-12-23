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

use std::fmt;

use serde::{Deserialize, Serialize};
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::OneOrMany;
use ymir_dataspace::vc_types as ds;
use ymir_gaiax::vc_types as gx;
use ymir_vc::types::{VcRequirement, VcType, VcTypeConfig};

/// What heimdall is in its data space, and so which credentials it issues.
#[derive(Deserialize, Serialize, Debug, Clone, Default)]
pub enum AuthorityRole {
    /// Registration numbers, from the participant's certificate.
    LegalAuthority,
    /// Gaia-X labels, over the participant's credentials.
    ClearingHouse,
    /// Membership of the data space.
    DataSpaceAuthority,
    /// The three of them.
    #[default]
    EcoAuthority,
}

impl fmt::Display for AuthorityRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl AuthorityRole {
    const LEGAL: [VcType; 7] = [
        gx::COUNTRY_COMPANY_NUMBER,
        gx::EORI,
        gx::EUID,
        gx::LOCAL_REGISTRATION_NUMBER,
        gx::LEI_CODE,
        gx::VAT_ID,
        gx::TAX_ID,
    ];
    const GAIA: [VcType; 2] = [gx::LABEL, gx::PARTICIPANT_COMPLIANCE];
    const DATASPACE: [VcType; 3] = [ds::PARTICIPANT, ds::PREMIUM, ds::CATALOG];

    pub fn available_credentials(&self) -> Vec<VcType> {
        match self {
            Self::LegalAuthority => Self::LEGAL.to_vec(),
            Self::ClearingHouse => Self::GAIA.to_vec(),
            Self::DataSpaceAuthority => Self::DATASPACE.to_vec(),
            Self::EcoAuthority => [
                Self::LEGAL.as_slice(),
                Self::DATASPACE.as_slice(),
                Self::GAIA.as_slice(),
            ]
            .concat(),
        }
    }

    /// What it asks a participant to present, unless the config says: a Gaia-X label needs its
    /// legal person, the terms it signed and a registration number.
    pub fn requested_credentials(&self) -> Vec<VcRequirement> {
        match self.is_gaia() {
            true => vec![
                gx::LEGAL_PERSON.into(),
                gx::ISSUER.into(),
                VcRequirement::AnyOf(OneOrMany::Many(Self::LEGAL.to_vec())),
            ],
            false => Vec::new(),
        }
    }

    /// Whether the role issues the membership of a data space, and so knows its participants.
    pub fn admits_participants(&self) -> bool {
        self.available_credentials().contains(&ds::PARTICIPANT)
    }

    /// Whether the role issues Gaia-X compliance credentials (clearing house).
    pub fn is_gaia(&self) -> bool {
        matches!(self, Self::ClearingHouse | Self::EcoAuthority)
    }

    pub fn ensure_issues(&self, vc: &VcTypeConfig) -> Outcome<()> {
        match self.available_credentials().contains(vc.vc_type()) {
            true => Ok(()),
            false => Err(Errors::forbidden(format!(
                "As a {self} we cannot issue {vc}"
            ))),
        }
    }
}

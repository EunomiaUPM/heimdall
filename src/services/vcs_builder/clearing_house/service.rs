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
use std::str::FromStr;
use ymir_data::entities::shared::issuance;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::jwt::{Jwt, JwtClaims};
use ymir_vc::VcPayload;
use ymir_gaiax::gx_label::{CompliantCredential, GxLabelCredSubject};
use ymir_vc::{VcType, VcTypeConfig};

use super::super::VcBuilderTrait;
use super::ClearingHouseAuthorityConfig;
// use crate::config::traits::{ClHConfigTrait, RoleConfigTrait};
use crate::config::traits::RoleConfigTrait;
use crate::config::types::AuthorityRole;
use crate::types::need_field_for_vc;
use ymir_gaiax::vc_types as gx;

pub struct ClearingHouseAuthorityVcBuilder {
    config: ClearingHouseAuthorityConfig,
}

impl ClearingHouseAuthorityVcBuilder {
    pub fn new(config: ClearingHouseAuthorityConfig) -> Self {
        Self { config }
    }
}

impl RoleConfigTrait for ClearingHouseAuthorityVcBuilder {
    fn get_role(&self) -> &AuthorityRole {
        &self.config.get_role()
    }
}

impl VcBuilderTrait for ClearingHouseAuthorityVcBuilder {
    fn build_vc(
        &self,
        issuance: &issuance::Model,
        vc_config: VcTypeConfig,
    ) -> Outcome<JwtClaims<VcPayload>> {
        need_field_for_vc(issuance.build_ctx.holder_did.as_deref())?;

        let role = self.config.get_role();
        if !role.available_credentials().contains(vc_config.vc_type()) {
            return Err(Errors::unauthorized(
                format!("As a {} we cannot issue {}", role, vc_config),
                None,
            ));
        }

        let vcs = &issuance.build_ctx.vcs;
        let mut compliant_credentials = Vec::with_capacity(vcs.len());

        let mut has_legal_person = false;
        let mut has_terms = false;
        let mut has_registration = false;

        for vc in vcs {
            let parsed = Self::parse_credential(vc)?;

            let Ok(t) = VcType::from_str(&parsed.credential_type);
            if t == gx::LEGAL_PERSON {
                has_legal_person = true;
            } else if t == gx::ISSUER {
                has_terms = true;
            } else if gx::is_registration_number(&t) {
                has_registration = true;
            }

            compliant_credentials.push(parsed);
        }

        if !has_legal_person {
            return Err(Errors::forbidden(
                "Missing required credential: LegalPerson",
                None,
            ));
        }
        if !has_terms {
            return Err(Errors::forbidden(
                "Missing required credential: Issuer (Gaia-X terms and conditions)",
                None,
            ));
        }
        if !has_registration {
            return Err(Errors::forbidden(
                "Missing required credential: any LegalRegistrationNumber (VatID, LeiCode, TaxID, ...)",
                None,
            ));
        }

        // One snapshot of the label settings (runtime or file) for the whole credential.
        let clh = self.config.clh();
        let cred_subj = GxLabelCredSubject {
            id: format!("{}#cs", issuance.credential_id),
            // label_level: (*vc_config.vc_type() == gx::LABEL)
            //     .then(|| self.config.get_label_level().to_string()),
            // engine_version: self.config.get_engine_version().to_string(),
            // rules_version: self.config.get_rules_version().to_string(),
            label_level: (*vc_config.vc_type() == gx::LABEL).then(|| clh.label_level.clone()),
            engine_version: clh.engine_version.clone(),
            rules_version: clh.rules_version.clone(),
            compliant_credentials,
            // validated_criteria: vec![self.config.get_validated_criteria().to_string()],
            validated_criteria: vec![clh.validated_criteria.clone()],
        };

        let credential_subject = serde_json::to_value(&cred_subj)?;
        self.just_build(&issuance, credential_subject, vc_config)
    }
}

impl ClearingHouseAuthorityVcBuilder {
    fn parse_credential(credential: &str) -> Outcome<CompliantCredential> {
        let jwt: Jwt<VcPayload> = Jwt::parse(credential)?;
        let claims = jwt.unverified_claims();
        let id = Some(claims.vc_doc().id.clone())
            .filter(|id| !id.is_empty())
            .or_else(|| claims.jti().map(str::to_string));
        let doc = &claims.vc_doc().r#type;

        let vc_type = doc
            .iter()
            .find(|t| t.as_str() != "VerifiableCredential")
            .ok_or_else(|| Errors::unauthorized("Credential type missing", None))?;

        Ok(CompliantCredential {
            id,
            credential_type: vc_type.clone(),
            digest_sri: CompliantCredential::digest_of(credential)?,
        })
    }
}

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

use super::super::VcBuilderTrait;
use crate::config::traits::RoleConfigTrait;
use crate::config::types::AuthorityRole;
use crate::services::vcs_builder::legal_authority::config::LegalAuthorityConfig;
use crate::types::need_field_for_vc;
// use base64::engine::general_purpose::STANDARD;
// use base64::Engine;
// use x509_parser::parse_x509_certificate;
// use x509_parser::prelude::{AttributeTypeAndValue, X509Certificate};
use ymir_data::entities::shared::issuance;
use ymir_core::errors::{Errors, Outcome};
use ymir_crypto::jwt::JwtClaims;
use ymir_vc::VcPayload;
use ymir_gaiax::legal_reg_number::{
    CountryCompanyNumber, LeiCode, LocalRegistrationNumber, TaxId, VatId,
};
use ymir_vc::{VcType, VcTypeConfig};
use ymir_gaiax::vc_types as gx;
use ymir_gaiax::cert_numbers;
use ymir_crypto::keys::Certificate;

// const COUNTRY_OID: &str = "2.5.4.6";
// const ORG_ID_OID: &str = "2.5.4.97";

pub struct LegalAuthorityVcBuilder {
    config: LegalAuthorityConfig,
}

impl LegalAuthorityVcBuilder {
    pub fn new(config: LegalAuthorityConfig) -> Self {
        Self { config }
    }
}

impl RoleConfigTrait for LegalAuthorityVcBuilder {
    fn get_role(&self) -> &AuthorityRole {
        &self.config.get_role()
    }
}

impl VcBuilderTrait for LegalAuthorityVcBuilder {
    fn build_vc(
        &self,
        issuance: &issuance::Model,
        vc_config: VcTypeConfig,
    ) -> Outcome<JwtClaims<VcPayload>> {
        need_field_for_vc(issuance.build_ctx.holder_did.as_deref())?;
        // The number is its own node, as in Gaia-X: the legal person links to it.
        let subject_id = format!("{}#cs", issuance.credential_id);

        let role = self.config.get_role();
        if !role.available_credentials().contains(vc_config.vc_type()) {
            return Err(Errors::forbidden(
                format!("As a {} we cannot issue {}", role, vc_config),
                None,
            ));
        }

        let (code, country) = self.get_gaia_x_code(issuance, vc_config.vc_type())?;
        let t = vc_config.vc_type();
        let credential_subject = if *t == gx::LEI_CODE {
            let v = LeiCode {
                id: subject_id.clone(),
                lei_code: code,
                subdivision_country_code: None,
                country_code: country,
            };
            serde_json::to_value(&v)?
        } else if *t == gx::LOCAL_REGISTRATION_NUMBER {
            let v = LocalRegistrationNumber {
                id: subject_id.clone(),
                local: code,
            };
            serde_json::to_value(&v)?
        } else if *t == gx::COUNTRY_COMPANY_NUMBER {
            // The register (NTR) is the scheme; ETSI's prefix names no qualifier.
            let v = CountryCompanyNumber {
                id: subject_id.clone(),
                country_company_number: code,
                company_number_qualifier: None,
                country_code: country,
            };
            serde_json::to_value(&v)?
        } else if *t == gx::TAX_ID {
            let v = TaxId {
                id: subject_id.clone(),
                tax_id: code,
            };
            serde_json::to_value(&v)?
        } else if *t == gx::VAT_ID {
            let v = VatId {
                id: subject_id.clone(),
                vat_id: code,
                country_code: Some(country),
            };
            serde_json::to_value(&v)?
        } else if *t == gx::EORI {
            return Err(Errors::not_impl("EORI is not impl yet", None));
        } else if *t == gx::EUID {
            return Err(Errors::not_impl("EUID is not impl yet", None));
        } else {
            return Err(Errors::forbidden(
                format!("As a {} we cannot issue {}", role, vc_config),
                None,
            ));
        };

        self.just_build(issuance, credential_subject, vc_config)
    }
}

impl LegalAuthorityVcBuilder {
    /// The Gaia-X number of `vc_type` and the country, from the certificate in the issuance context.
    fn get_gaia_x_code(
        &self,
        issuance: &issuance::Model,
        vc_type: &VcType,
    ) -> Outcome<(String, String)> {
        let cert_b64 = need_field_for_vc(issuance.build_ctx.cert.as_ref())?;
        let cert = Certificate::try_from_x5c(cert_b64)?;
        cert_numbers::registration_number(&cert, vc_type)
    }

    // Moved to ymir (`ymir_gaiax::cert_numbers`, `Certificate::subject_attr`).
    // /// Returns the Gaia-X-formatted identifier for the requested VC type, extracted
    // /// from the X.509 certificate stored in the issuance context.
    // ///
    // /// Output format per VC type:
    // /// - `LeiCode`: the 20-char ISO 17442 LEI (no prefix, no country).
    // /// - `VatId`:   `<country><number>` e.g. `FR12345678901`.
    // /// - `TaxId`:   `<country><number>` (accepts TIN or VAT in the cert).
    // /// - `LocalRegistrationNumber`: `<country><number>`.
    // /// - `CountryCompanyNumber`: `<number>` (NTR, the country apart).
    // fn get_gaia_x_code(
    //     &self,
    //     issuance: &issuance::Model,
    //     vc_type: &VcType,
    // ) -> Outcome<(String, String)> {
    //     let cert_b64 = need_field_for_vc(issuance.build_ctx.cert.as_ref())?;
    //     let cert_bytes = STANDARD.decode(cert_b64).map_err(|e| {
    //         Errors::format(
    //             BadFormat::Received,
    //             "Unable to decode certificate (expected base64)",
    //             Some(Box::new(e)),
    //         )
    //     })?;
    //     let (_, cert) = parse_x509_certificate(&cert_bytes)
    //         .map_err(|e| Errors::parse("Unable to parse X.509 cert", Some(Box::new(e))))?;
    //
    //     let cert_country = Self::find_subject_attr(&cert, COUNTRY_OID)?;
    //     let org_id_raw = Self::find_subject_attr(&cert, ORG_ID_OID)?;
    //
    //     let allowed_prefixes: &[&str] = if *vc_type == gx::LEI_CODE {
    //         &["LEI"]
    //     } else if *vc_type == gx::VAT_ID {
    //         &["VAT"]
    //     } else if *vc_type == gx::TAX_ID {
    //         &["TIN", "VAT"]
    //     } else if [gx::LOCAL_REGISTRATION_NUMBER, gx::COUNTRY_COMPANY_NUMBER].contains(vc_type) {
    //         &["NTR"]
    //     } else {
    //         return Err(Errors::not_impl(
    //             format!("VC type {vc_type} cannot be derived from certificate"),
    //             None,
    //         ));
    //     };
    //
    //     let etsi_part = org_id_raw
    //         .split('+')
    //         .find(|part| {
    //             allowed_prefixes.iter().any(|p| {
    //                 part.len() >= 6 && part.starts_with(p) && part.chars().nth(5) == Some('-')
    //             })
    //         })
    //         .ok_or_else(|| {
    //             Errors::format(
    //                 BadFormat::Received,
    //                 format!(
    //                     "Certificate organizationIdentifier does not contain a {vc_type} \
    //                  value (expected one of prefixes {allowed_prefixes:?})"
    //                 ),
    //                 None,
    //             )
    //         })?;
    //
    //     let prefix_country = &etsi_part[3..5];
    //     if prefix_country != cert_country {
    //         return Err(Errors::format(
    //             BadFormat::Received,
    //             format!(
    //                 "Country mismatch: cert country '{cert_country}' vs prefix country '{prefix_country}'"
    //             ),
    //             None,
    //         ));
    //     }
    //
    //     let identifier = etsi_part.split_once('-').map(|(_, id)| id).unwrap_or("");
    //
    //     // The country goes apart, in `gx:countryCode`.
    //     let code = if [gx::LEI_CODE, gx::COUNTRY_COMPANY_NUMBER].contains(vc_type) {
    //         identifier.to_string()
    //     } else {
    //         format!("{prefix_country}{identifier}")
    //     };
    //
    //     Ok((code, cert_country))
    // }
    //
    // fn find_subject_attr(cert: &X509Certificate, oid: &str) -> Outcome<String> {
    //     cert.subject
    //         .iter_attributes()
    //         .find(|attr| attr.attr_type().to_id_string() == oid)
    //         .and_then(Self::attr_value_as_string)
    //         .ok_or_else(|| {
    //             Errors::format(
    //                 BadFormat::Received,
    //                 format!("Certificate missing required subject attribute {oid}"),
    //                 None,
    //             )
    //         })
    // }
    //
    // fn attr_value_as_string(av: &AttributeTypeAndValue) -> Option<String> {
    //     let any = av.attr_value();
    //     if let Ok(s) = any.as_str() {
    //         return Some(s.to_string());
    //     }
    //     Some(String::from_utf8_lossy(any.data).to_string())
    // }
}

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
use chrono::Utc;
use ymir_core::config::address::{AddressConfigTrait, Transport};
use ymir_core::errors::{Errors, Outcome};
use ymir_core::types::OneOrMany;
use ymir_crypto::jwt::JwtClaims;
use ymir_issuer::HasIssuer;
use ymir_vc::status::{
    BITSTRING_STATUS_LIST_CREDENTIAL, Bitstring, BitstringStatusList, BitstringStatusListEntry,
    DEFAULT_STATUS_LIST_TTL_MS, StatusPurpose, VcStatus,
};
use ymir_vc::types::{VcType, W3cDataModelVersion};
use ymir_vc::vcs::{VcDocumentBuilder, VcIssuer, VcJwtClaimsBuilder, VcPayload};
use ymir_wallet_client::HasWallet;

use crate::config::CoreConfig;
use crate::http::routes::status_lists;
use crate::services::repo::STATUS_LIST_CAPACITY;
use crate::services::{HasConfig, HasRepo};

#[async_trait]
pub trait StatusListModule:
    HasRepo + HasIssuer + HasWallet + HasConfig + Send + Sync + 'static
{
    #[tracing::instrument(level = "info", skip_all, err)]
    async fn status_list_credential(&self, purpose: &str, list_no: i32) -> Outcome<String> {
        let purpose = match purpose.parse() {
            Ok(p @ (StatusPurpose::Revocation | StatusPurpose::Suspension)) => p,
            _ => {
                return Err(Errors::missing_resource(
                    purpose,
                    "Unknown status list purpose",
                ));
            }
        };
        if list_no < 0 || list_no > self.repo().vc_status().last_list_no().await? {
            return Err(Errors::missing_resource(
                list_no.to_string(),
                "Unknown status list",
            ));
        }

        let url = status_list_url(self.config(), purpose, list_no);
        let mut bits = Bitstring::new(STATUS_LIST_CAPACITY as usize);
        for idx in self
            .repo()
            .vc_status()
            .marked_indices(list_no, purpose)
            .await?
        {
            bits.set(idx as usize, true)?;
        }
        let subject = BitstringStatusList::new(
            &url,
            purpose,
            bits.encode()?,
            Some(DEFAULT_STATUS_LIST_TTL_MS),
        );

        let identity = self.wallet().get_identity().get();
        let claims = list_claims(&url, identity.did().id(), &subject)?;
        let jwt = self.issuer().sign_claims(&claims).await?;
        Ok(jwt.as_str().to_string())
    }
}

/// The claims of the list published at `url`, valid from now.
fn list_claims(
    url: &str,
    issuer: &str,
    list: &BitstringStatusList,
) -> Outcome<JwtClaims<VcPayload>> {
    let now = Utc::now();
    let doc = VcDocumentBuilder::new(
        &VcType::from_static(BITSTRING_STATUS_LIST_CREDENTIAL),
        W3cDataModelVersion::default(),
    )
    .id(url)
    .issuer(VcIssuer::named(issuer, "HeimdallAuthority"))
    .credential_subject(serde_json::to_value(list)?)
    .valid_from(now)
    .build();
    Ok(VcJwtClaimsBuilder::new(W3cDataModelVersion::default())
        .iss(issuer)
        .jti(url)
        .iat(now)
        .vc(doc)
        .build())
}

/// `<host><api>/status-lists/<purpose>/<list_no>`.
pub fn status_list_url(config: &CoreConfig, purpose: StatusPurpose, list_no: i32) -> String {
    format!(
        "{}{}/{purpose}/{list_no}",
        config.base_url(Transport::Http),
        status_lists::PREFIX,
    )
}

/// The revocation and suspension entries of the credential at `idx` of list `list_no`.
pub fn status_entries(config: &CoreConfig, list_no: i32, idx: i32) -> OneOrMany<VcStatus> {
    let entries = [StatusPurpose::Revocation, StatusPurpose::Suspension]
        .into_iter()
        .map(|purpose| {
            let url = status_list_url(config, purpose, list_no);
            BitstringStatusListEntry::new(&url, purpose, idx as u64).into()
        })
        .collect();
    OneOrMany::Many(entries)
}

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
use ymir_core::errors::Outcome;
use ymir_core::utils::require_field;
use ymir_issuer::HasIssuer;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::VcTypeConfig;
use ymir_vc::vcs::{VcClaimsExt, VcDocument};

use crate::data::vc_status;
use crate::modules::status_list::status_entries;
use crate::services::{HasConfig, HasRepo, HasVcBuilder};

/// How every credential is made, whatever protocol asked for it.
#[async_trait]
pub trait CredentialModule:
    HasIssuer + HasVcBuilder + HasRepo + HasConfig + Send + Sync + 'static
{
    /// Builds the credential `vc_config` of `issuance`, gives it a place in the status list, signs
    /// it and stores it in the issuance, which has to know its holder.
    async fn make_credential(
        &self,
        mut issuance: issuance::Model,
        vc_config: &VcTypeConfig,
    ) -> Outcome<issuance::Model> {
        let holder = require_field(issuance.build_ctx.holder_did.as_ref(), "holder did")?.clone();
        let mut claims = self.vc_builder().build_vc(&issuance, vc_config)?;

        let status = self
            .repo()
            .vc_status()
            .allocate(vc_status::Plan {
                credential_id: issuance.credential_id.clone(),
                issuance_id: issuance.id.clone(),
                vc_type: issued_types(claims.vc_doc()),
                holder_did: holder,
                subject_name: issuance.subject_name.clone(),
            })
            .await?;
        claims.vc_doc_mut().credential_status =
            Some(status_entries(self.config(), status.list_no, status.idx));

        let jwt = self.issuer().sign_claims(&claims).await?;
        issuance.credential = Some(jwt.as_str().to_string());
        self.repo().issuance().update(issuance).await
    }
}

/// Its types as the console shows them, without the one they all have.
fn issued_types(doc: &VcDocument) -> String {
    doc.r#type
        .iter()
        .filter(|t| t.as_str() != "VerifiableCredential")
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

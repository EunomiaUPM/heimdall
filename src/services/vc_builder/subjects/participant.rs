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

use serde_json::Value;
use ymir_core::errors::Outcome;
use ymir_oid4vc::entities::issuance;
use ymir_vc::types::dataspace::DataSpaceParticipant;

use super::evidence::evidence;

/// A member of the data space, by its DID.
pub fn subject(issuance: &issuance::Model) -> Outcome<Value> {
    let holder = evidence(issuance.build_ctx.holder_did.as_ref())?;
    Ok(serde_json::to_value(DataSpaceParticipant {
        id: holder.clone(),
        nickname: issuance.build_ctx.subject_name.clone(),
    })?)
}

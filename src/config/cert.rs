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

use serde::{Deserialize, Serialize};
use ymir_core::config::editable::{EditableTrait, InvalidSectionErrors};
use ymir_core::errors::{Errors, Outcome};
use ymir_trust::{RevocationUnknown, TrustMode};

/// GNAP clients that come with a certificate instead of credentials. Editable at runtime.
#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(default)]
pub struct CertConfig {
    pub is_cert_allowed: bool,
    /// Without it, an operator decides.
    pub auto_approve_cert: bool,
    pub mode: TrustMode,
    pub revocation_unknown: RevocationUnknown,
}

impl EditableTrait for CertConfig {
    fn validate(&self) -> Outcome<()> {
        if self.auto_approve_cert && !self.is_cert_allowed {
            return Err(Errors::invalid_section(
                "auto_approve_cert needs is_cert_allowed",
            ));
        }
        Ok(())
    }
}

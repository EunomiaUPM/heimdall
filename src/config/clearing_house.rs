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

/// What the Gaia-X labels heimdall issues say. Editable at runtime.
#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct ClearingHouseConfig {
    pub label_level: String,
    pub engine_version: String,
    pub rules_version: String,
    /// URL of the criterion in the Compliance Document.
    pub validated_criteria: String,
}

impl Default for ClearingHouseConfig {
    fn default() -> Self {
        Self {
            label_level: "SC".to_string(),
            engine_version: "2.16.0".to_string(),
            rules_version: "CD4.0.0".to_string(),
            validated_criteria: "https://docs.gaia-x.eu/policy-rules-committee/compliance-document/4.0.0/criteria_participant/#PA1.1".to_string(),
        }
    }
}

impl EditableTrait for ClearingHouseConfig {
    fn validate(&self) -> Outcome<()> {
        if self.engine_version.trim().is_empty() || self.rules_version.trim().is_empty() {
            return Err(Errors::invalid_section(
                "clearing_house needs engine_version and rules_version",
            ));
        }
        Ok(())
    }
}

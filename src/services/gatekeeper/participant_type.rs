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

use serde_json::Value;
use ymir_core::types::participants::ParticipantType;

/// The participant type a client claims in its GNAP `client.display`, as in
/// `"display": {"participant_type": "Catalog"}`. A client can only claim to be an agent or a
/// catalog; anything else (no claim, an unknown type, the authority) leaves it an agent.
pub fn claimed_participant_type(display: Option<&Value>) -> ParticipantType {
    display
        .and_then(|display| display.get("participant_type"))
        .and_then(|claim| claim.as_str())
        .and_then(|claim| claim.parse::<ParticipantType>().ok())
        .filter(|claimed| matches!(claimed, ParticipantType::Catalog))
        .unwrap_or(ParticipantType::Agent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn claimed(display: Option<Value>) -> ParticipantType {
        claimed_participant_type(display.as_ref())
    }

    #[test]
    fn a_client_that_claims_nothing_is_an_agent() {
        assert_eq!(claimed(None), ParticipantType::Agent);
        assert_eq!(
            claimed(Some(json!({ "name": "x" }))),
            ParticipantType::Agent
        );
    }

    #[test]
    fn a_client_can_claim_to_be_a_catalog() {
        for claim in ["Catalog", "catalog"] {
            let display = Some(json!({ "participant_type": claim }));
            assert_eq!(claimed(display), ParticipantType::Catalog);
        }
    }

    #[test]
    fn a_client_cannot_claim_to_be_the_authority() {
        for claim in [json!("Authority"), json!("nonsense"), json!(3)] {
            let display = Some(json!({ "participant_type": claim }));
            assert_eq!(claimed(display), ParticipantType::Agent);
        }
    }
}

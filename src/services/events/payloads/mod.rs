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

//! Event payloads: what subscribers may see of each record, never its tokens or codes.

mod certificate;
mod grant;
mod interaction;
mod issuance;
mod participant;
mod vc_status;
mod verification;

pub use certificate::CertificateEvent;
pub use grant::GrantEvent;
pub use interaction::InteractionEvent;
pub use issuance::IssuanceEvent;
pub use participant::ParticipantEvent;
pub use vc_status::VcStatusEvent;
pub use verification::VerificationEvent;

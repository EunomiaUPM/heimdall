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

use serde::Serialize;
use ymir_trust::TrustMode;

/// What came of the client certificate of a grant.
pub enum CertCheck {
    /// The client came without one, which is fine if it presents credentials.
    Absent,
    Trusted,
    /// Accepted though not trusted: light mode, or strict with its revocation not checked and
    /// that accepted.
    Accepted(CertNotice),
    Refused(CertNotice),
}

/// Why a client certificate is not trusted, as the event says it.
#[derive(Serialize, Clone, Debug)]
pub struct CertNotice {
    pub subject: String,
    pub organization_identifier: Option<String>,
    pub reason: String,
    pub mode: TrustMode,
}

/// What to do with a new grant.
pub enum GrantDecision {
    /// Its certificate is enough: the credentials are offered at once.
    Approve,
    /// It has to present credentials.
    AskPresentation,
    /// An operator decides.
    Wait,
}

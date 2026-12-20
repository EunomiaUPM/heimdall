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

use std::fmt::{Display, Formatter};

use ymir_core::errors::{DomainError, ErrorClass, Errors};

/// Something asked of a credential request that its state no longer allows.
#[derive(Debug)]
pub enum RequestConflict {
    NotAwaitingDecision { id: String },
    AlreadyAnswered { id: String },
}

impl Display for RequestConflict {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAwaitingDecision { id } => {
                write!(f, "Request {id} is not waiting for an operator")
            }
            Self::AlreadyAnswered { id } => {
                write!(f, "The presentation of request {id} was already answered")
            }
        }
    }
}

impl std::error::Error for RequestConflict {}

impl DomainError for RequestConflict {
    fn class(&self) -> ErrorClass {
        ErrorClass::Conflict
    }

    fn code(&self) -> u16 {
        match self {
            Self::NotAwaitingDecision { .. } => 4970,
            Self::AlreadyAnswered { .. } => 4980,
        }
    }

    fn message(&self) -> &'static str {
        match self {
            Self::NotAwaitingDecision { .. } => "Request not waiting for a decision",
            Self::AlreadyAnswered { .. } => "Presentation already answered",
        }
    }
}

/// `Errors::not_awaiting_decision(...)` and `Errors::already_answered(...)`, available with this
/// trait in scope.
pub trait RequestErrors {
    fn not_awaiting_decision(id: impl Into<String>) -> Errors;
    fn already_answered(id: impl Into<String>) -> Errors;
}

impl RequestErrors for Errors {
    fn not_awaiting_decision(id: impl Into<String>) -> Errors {
        Errors::domain(RequestConflict::NotAwaitingDecision { id: id.into() })
    }

    fn already_answered(id: impl Into<String>) -> Errors {
        Errors::domain(RequestConflict::AlreadyAnswered { id: id.into() })
    }
}

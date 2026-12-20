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

use ymir_events::Topic;

/// What happened to a record: the last segment of its topic.
#[derive(Clone, Copy, Debug)]
pub enum EventAction {
    Create,
    Edit,
    Revoke,
    Suspend,
    Reinstate,
    Accepted,
    Refused,
}

impl EventAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Create => "create",
            Self::Edit => "edit",
            Self::Revoke => "revoke",
            Self::Suspend => "suspend",
            Self::Reinstate => "reinstate",
            Self::Accepted => "accepted",
            Self::Refused => "refused",
        }
    }

    /// `heimdall:<entity>:<action>`.
    pub fn topic(&self, entity: &str) -> Topic {
        Topic::new(format!("{entity}:{}", self.as_str())).expect("valid static event topic")
    }
}

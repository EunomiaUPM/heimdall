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

use super::answer::{Answer, text};

/// A grant request sent: what came back, and what is needed to go on with it.
#[derive(Debug)]
pub struct Grant {
    /// The name with which the participant asked for it, one per request.
    pub nick: String,
    /// Where heimdall says that the interaction ended.
    pub callback: String,
    pub nonce: String,
    pub answer: Answer,
}

impl Grant {
    /// The credential offer, of one approved.
    pub fn offer(&self) -> String {
        offer_in(&self.answer)
    }

    /// The presentation request, of one that asks for it.
    pub fn presentation_request(&self) -> String {
        text(&self.answer.body["interact"]["oid4vp"])
    }

    pub fn continue_uri(&self) -> String {
        text(&self.answer.body["continue"]["uri"])
    }

    pub fn continue_token(&self) -> String {
        text(&self.answer.body["continue"]["access_token"]["value"])
    }

    /// The nonce of heimdall for the hash of the callback.
    pub fn finish_nonce(&self) -> String {
        text(&self.answer.body["interact"]["finish"])
    }
}

pub fn offer_in(answer: &Answer) -> String {
    text(&answer.body["credential_response"]["credential_uri"])
}

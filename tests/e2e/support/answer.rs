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

use reqwest::{RequestBuilder, StatusCode};
use serde_json::Value;

/// What came back from a call: its status and its body, as text if it is not JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub status: StatusCode,
    pub body: Value,
}

impl Answer {
    pub async fn to(request: RequestBuilder) -> Self {
        let res = request.send().await.unwrap();
        let status = res.status();
        let text = res.text().await.unwrap();
        let body = serde_json::from_str(&text).unwrap_or(Value::String(text));
        Self { status, body }
    }

    pub fn is_ok(&self) -> bool {
        self.status.is_success()
    }

    /// Refused as a mistake of the caller.
    pub fn is_refusal(&self) -> bool {
        self.status.is_client_error()
    }

    /// The body, of a call that had to go well.
    pub fn ok(self) -> Value {
        assert!(self.is_ok(), "{self:?}");
        self.body
    }
}

/// The string in `value`, empty if there is none.
pub fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

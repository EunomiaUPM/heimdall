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

use super::heimdall::Heimdall;
use super::participant::Participant;

/// heimdall, and a participant that asks it for credentials.
pub struct Scene {
    pub heimdall: Heimdall,
    pub participant: Participant,
}

impl Scene {
    pub async fn new(test: &str) -> Self {
        Self::of(Heimdall::start(test).await).await
    }

    pub async fn of(heimdall: Heimdall) -> Self {
        let dir = heimdall.service.dir.join("participant");
        let participant = Participant::new(dir, heimdall.api("/gate/access")).await;
        Self {
            heimdall,
            participant,
        }
    }
}

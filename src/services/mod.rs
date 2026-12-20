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

//! What the modules use: the repositories, GNAP, the credentials to issue, the events and the DSP crawler.

mod dsp_crawler;
pub mod events;
pub mod gatekeeper;
mod has_service_trait;
pub mod repo;
pub mod vc_builder;

pub use dsp_crawler::DspCrawler;
pub use has_service_trait::{HasConfig, HasEvents, HasGateKeeper, HasRepo, HasVcBuilder};

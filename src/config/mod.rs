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

//! Heimdall's config: what every ymir agent has, its role, and the sections that change at runtime.

mod cert;
mod clearing_house;
mod core_config;
mod gaia_compliance;
mod role;

pub use cert::CertConfig;
pub use clearing_house::ClearingHouseConfig;
pub use core_config::CoreConfig;
pub use gaia_compliance::GaiaCompliance;
pub use role::AuthorityRole;

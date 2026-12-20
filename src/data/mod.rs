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

//! Heimdall's only table of its own; the rest are ymir's.

mod m20261110_120000_vc_status;
pub mod vc_status;

use sea_orm_migration::MigrationTrait;
use ymir_data::migrations::{received, shared};

/// Every table heimdall uses besides those of the events and the keystore.
pub fn migrations() -> Vec<Box<dyn MigrationTrait>> {
    let own: Box<dyn MigrationTrait> = Box::new(m20261110_120000_vc_status::Migration);
    [
        shared::participant(),
        shared::issuance(),
        received::migrations(),
        vec![own],
    ]
    .into_iter()
    .flatten()
    .collect()
}

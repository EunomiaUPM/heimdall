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

//! The authority from the outside: the real binary with its wallet, and a participant with its own.
//! Each test starts everything, on new databases: SQLite, or Postgres with `E2E_POSTGRES`. The
//! wallets are the fafnir of `FAFNIR_BIN` or, without it, the debug build of `../fafnir-wallet`.

mod approval;
mod compliance;
mod grants;
mod issuance;
mod live_config;
mod members;
mod presentation;
mod startup;
mod status;
mod support;

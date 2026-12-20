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

//! The repositories: ymir's, and the status of what heimdall issued.

mod repo_trait;
mod service;
mod vc_status_repo;
mod vc_status_repo_trait;

pub use repo_trait::RepoTrait;
pub use service::CoreRepo;
pub use vc_status_repo::STATUS_LIST_CAPACITY;
pub use vc_status_repo_trait::VcStatusRepoTrait;

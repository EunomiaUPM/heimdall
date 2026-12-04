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

use crate::services::events::EventsTrait;
use crate::services::gatekeeper::GateKeeperTrait;
use crate::services::repo::RepoTrait;
use crate::services::vcs_builder::VcBuilderTrait;
use std::sync::Arc;
use crate::config::CoreConfigTrait;
use ymir_vc::VcRequirement;

pub trait HasRepo {
    fn repo(&self) -> Arc<dyn RepoTrait>;
}

pub trait HasGateKeeper {
    fn gatekeeper(&self) -> Arc<dyn GateKeeperTrait>;
}

pub trait HasVcBuilder {
    fn vc_builder(&self) -> Arc<dyn VcBuilderTrait>;
}

pub trait HasConfig {
    fn config(&self) -> Arc<dyn CoreConfigTrait>;
    /// The credentials asked to participants: the runtime ones, else the file's.
    fn requested_vcs(&self) -> Vec<VcRequirement>;
}

pub trait HasEvents {
    fn events(&self) -> Arc<dyn EventsTrait>;
}

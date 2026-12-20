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

use std::sync::Arc;

use super::events::EventsService;
use super::gatekeeper::GateKeeperTrait;
use super::repo::RepoTrait;
use super::vc_builder::VcBuilderTrait;
use crate::config::CoreConfig;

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
    fn config(&self) -> &CoreConfig;
}

pub trait HasEvents {
    fn events(&self) -> &EventsService;
}

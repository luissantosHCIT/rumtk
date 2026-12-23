/*
 *     rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 *     This toolkit aims to be reliable, simple, performant, and standards compliant.
 *     Copyright (C) 2026  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 *     Copyright (C) 2026  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 *     This program is free software: you can redistribute it and/or modify
 *     it under the terms of the GNU General Public License as published by
 *     the Free Software Foundation, either version 3 of the License, or
 *     (at your option) any later version.
 *
 *     This program is distributed in the hope that it will be useful,
 *     but WITHOUT ANY WARRANTY; without even the implied warranty of
 *     MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 *     GNU General Public License for more details.
 *
 *     You should have received a copy of the GNU General Public License
 *     along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use crate::session::user::{UserAccess, UserRoles};
use rumtk_core::dependencies::maplit::hashset;
use std::collections::HashSet;
use std::sync::LazyLock;

pub static DEFAULT_USER_NAME: &str = "Guest";

pub const DEFAULT_USER_PERMISSIONS: (UserRoles, UserAccess) = (UserRoles::Guest, UserAccess::None);
pub static DEFAULT_USER_PERMISSIONS_SET: LazyLock<HashSet<(UserRoles, UserAccess)>> = LazyLock::new(|| hashset! {DEFAULT_USER_PERMISSIONS});
pub static DEFAULT_USER_PERMISSION_SIZE: LazyLock<usize> = LazyLock::new(|| DEFAULT_USER_PERMISSIONS_SET.len());

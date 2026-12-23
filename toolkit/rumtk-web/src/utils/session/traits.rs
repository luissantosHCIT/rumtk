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
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use std::fmt::Debug;
use std::hash::Hash;

///
/// This trait is a copy of `axum` [Authorization]() type. We modify it here to use our own types and
/// remove superfluous dependencies to minimize our vulnerability exposure to supply side channel attacks.
///
pub trait RUMAuthentication<User, Type, Pool>
where
    User: Send,
    Pool: Clone + Send + Sync + Debug + 'static,
    Type: Eq + Default + Clone + Send + Sync + Hash + RUMSerJson + RUMDeJson + 'static,
{
    // Required methods
    fn load_user<'life0, 'async_life>(
        userid: Type,
        pool: Option<&'life0 Pool>,
    ) -> RUMAuthorizationResult<'async_life>
    where 'life0: 'async_trait;
    fn is_authenticated(&self) -> bool;
    fn is_active(&self) -> bool;
    fn is_anonymous(&self) -> bool;
}

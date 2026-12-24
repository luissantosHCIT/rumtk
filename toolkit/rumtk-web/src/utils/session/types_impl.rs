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
use crate::session::types::TokenKind;
use rumtk_core::dependencies::sqlx::encode::IsNull;
use rumtk_core::dependencies::sqlx::error::BoxDynError;
use rumtk_core::dependencies::sqlx::{Database, Encode, Type};

///
/// Necessary implementation for TokenKind to be used as a SQL parameter.
///
impl<DB: Database> Encode<DB> for TokenKind {
    fn encode_by_ref(&self, buf: &mut <DB as Database>::ArgumentBuffer) -> Result<IsNull, BoxDynError> {
        (*self as u8).encode(buf)
    }
}

impl<DB: Database> Type<DB> for TokenKind {
    fn type_info() -> DB::TypeInfo {
        <u8 as Type<DB>>::type_info()
    }
}

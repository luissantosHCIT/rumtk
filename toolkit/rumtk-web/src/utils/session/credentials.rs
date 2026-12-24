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
use crate::session::types::{Token, TokenKind};
use crate::RUMString;
use rumtk_core::base::RUMVec;
use rumtk_core::serde::{RUMDeJson, RUMSerJson};


#[derive(Debug, Clone, RUMDeJson, RUMSerJson, Default)]
pub struct UserCredentials {
    pub token: Token,
    pub token_kind: TokenKind,
}

///
/// Credentials extractor? struct containing the `username`, `token`, and `token_kind` where
/// the `token` is either a salted password hash or a token key value. We track which type of token
/// we received via `token_kind`.
///
#[derive(Debug, Clone, RUMDeJson, RUMSerJson)]
pub struct Credentials {
    pub username: RUMString,
    pub token: Token,
    pub token_kind: TokenKind,
}

impl Credentials {
    pub fn new(username: RUMString, token: RUMVec<u8>, token_kind: TokenKind) -> Self {
        Self {
            username,
            token,
            token_kind,
        }
    }
}
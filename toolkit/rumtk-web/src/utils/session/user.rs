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
use crate::session::constants::{DEFAULT_USER_NAME, DEFAULT_USER_PERMISSIONS_SET};
use axum_login::AuthUser;
use rumtk_core::base::RUMVec;
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use rumtk_core::strings::RUMString;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

#[repr(u8)]
#[derive(Debug, Clone, Hash, Eq, PartialEq, PartialOrd, RUMSerJson, RUMDeJson, Default)]
pub enum UserAccess {
    #[default]
    None   =  0b0000,

    //Basic
    Create =  0b0001,
    Read   =  0b0010,
    Update =  0b0100,
    Delete =  0b1000,
}

#[repr(u8)]
#[derive(Debug, Clone, Hash, Eq, PartialEq, PartialOrd, RUMSerJson, RUMDeJson, Default)]
pub enum UserRoles {
    #[default]
    Guest,

    //Roles
    User,
    Staff,
    Management,
    Administrator,
    SuperUser,
}

pub type UserPermission = (UserRoles, UserAccess);
pub type UserPermissions = HashSet<UserPermission>;

#[derive(Debug, Clone, RUMSerJson, RUMDeJson)]
pub enum UserTokenKind {
    Password,
    Token,
}

pub type UserToken = RUMVec<u8>;
pub type UserTokens = HashMap<UserTokenKind, UserToken>;

#[derive(Debug, Clone, RUMSerJson, RUMDeJson)]
pub struct User {
    pub id: usize,
    pub username: RUMString,
    pub token: UserToken,
    pub token_kind: UserTokenKind,
    pub permissions: UserPermissions,
}

impl Default for User {
    fn default() -> Self {
        Self {
            id: 0,
            username: DEFAULT_USER_NAME.into(),
            token: vec![],
            token_kind: UserTokenKind::Password,
            permissions: DEFAULT_USER_PERMISSIONS_SET.clone(),
        }
    }
}

impl AuthUser for User {
    type Id = usize;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        &self.token
    }
}
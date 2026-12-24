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
use crate::session::credentials::UserCredentials;
use crate::session::types::TokenKind;
use axum_login::AuthUser;
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use rumtk_core::strings::RUMString;
use std::collections::HashSet;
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

#[derive(Debug, Clone, RUMSerJson, RUMDeJson, Default)]
pub struct User {
    pub id: usize,
    pub username: RUMString,
    pub credentials: UserCredentials,
    pub permissions: UserPermissions,
}

impl User {
    pub fn new(id: usize, username: RUMString, credentials: UserCredentials, permissions: UserPermissions) -> Self {
        Self {
            id,
            username,
            credentials,
            permissions,
        }
    }

    pub fn token_kind(&self) -> TokenKind {
        self.credentials.token_kind
    }

    pub fn is_admin(&self) -> bool {
        for (role, _) in &self.permissions {
            if *role == UserRoles::Administrator {
                return true;
            }
        }
        false
    }
}

impl AuthUser for User {
    type Id = usize;

    fn id(&self) -> Self::Id {
        self.id
    }

    fn session_auth_hash(&self) -> &[u8] {
        &self.credentials.token
    }
}
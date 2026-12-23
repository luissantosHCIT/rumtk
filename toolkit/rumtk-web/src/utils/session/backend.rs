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
use crate::session::constants::{DEFAULT_USER_PERMISSIONS, DEFAULT_USER_PERMISSION_SIZE};
use crate::session::credentials::Credentials;
use crate::session::user::{User, UserAccess, UserPermission, UserRoles};
use axum_login::{AuthnBackend, AuthzBackend, UserId};
use rumtk_core::base::{RUMError, RUMResult, RUMString};
use rumtk_core::dependencies::maplit::hashset;
use rumtk_core::rumtk_error;
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use std::collections::{HashMap, HashSet};
use std::future::Future;

pub type RUMAuthorizationResult<T> = RUMResult<T>;

#[derive(Debug, Clone, Hash, Eq, PartialEq, PartialOrd, RUMSerJson, RUMDeJson)]
enum BackendPermKind {
    User(UserAccess),
    Group(UserRoles),
    Both(UserPermission)
}

#[derive(Clone)]
struct Backend {
    users: HashMap<RUMString, User>,
}

impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = RUMError;

    #[inline(always)]
    fn authenticate(&self, creds: Self::Credentials) -> impl Future<Output = RUMAuthorizationResult<Option<User>>> {
        let users = self.users.clone();
        let closure = async move || {
            let credentials = creds;
            let user = users.get(&credentials.username).cloned();
            Ok(user)
        };
        closure()
    }

    #[inline(always)]
    fn get_user(&self, user_id: &UserId<Self>) -> impl Future<Output = RUMAuthorizationResult<Option<User>>> {
        let closure = async move || {
            let users = self.users.clone();
            let u_id: usize = *user_id;
            for (username, user) in &users {
                if user.id == u_id {
                    return Ok(Some(user.clone()));
                }
            }
            Ok(None)
        };
        closure()
    }
}

impl AuthzBackend for Backend {
    type Permission = BackendPermKind;

    #[inline(always)]
    fn get_user_permissions(&self, user: &Self::User) -> impl Future<Output = RUMAuthorizationResult<HashSet<Self::Permission>>> + Send {
        let closure = async move || {
            match user.permissions.is_empty() || user.permissions.len() != *DEFAULT_USER_PERMISSION_SIZE {
                true => return rumtk_error!("User permissions for {:?} is malformed => {:?}", &user.username, &user.permissions),
                false => {
                    let user_perm = user.permissions.iter().next().unwrap_or(&DEFAULT_USER_PERMISSIONS);
                    let user_access = user_perm.1.clone();
                    Ok(hashset! {BackendPermKind::User(user_access)})
                }
            }
        };

        closure()
    }

    #[inline(always)]
    fn get_group_permissions(&self, user: &Self::User) -> impl Future<Output = RUMAuthorizationResult<HashSet<Self::Permission>>> + Send {
        let closure = async move || {
            match user.permissions.is_empty() || user.permissions.len() != *DEFAULT_USER_PERMISSION_SIZE {
                true => return rumtk_error!("User permissions for {:?} is malformed => {:?}", &user.username, &user.permissions),
                false => {
                    let user_perm = user.permissions.iter().next().unwrap_or(&DEFAULT_USER_PERMISSIONS);
                    let user_role = user_perm.0.clone();
                    Ok(hashset! {BackendPermKind::Group(user_role)})
                }
            }
        };

        closure()
    }

    #[inline(always)]
    fn get_all_permissions(&self, user: &Self::User) -> impl Future<Output = RUMAuthorizationResult<HashSet<Self::Permission>>> + Send {
        let closure = async move || {
            match user.permissions.is_empty() || user.permissions.len() != *DEFAULT_USER_PERMISSION_SIZE {
                true => return rumtk_error!("User permissions for {:?} is malformed => {:?}", &user.username, &user.permissions),
                false => {
                    let user_perm = user.permissions.iter().next().unwrap_or(&DEFAULT_USER_PERMISSIONS);
                    Ok(hashset! {BackendPermKind::Both(user_perm.clone())})
                }
            }
        };

        closure()
    }

    #[inline(always)]
    fn has_perm(&self, user: &Self::User, perm: Self::Permission) -> impl Future<Output = RUMAuthorizationResult<bool>> + Send {
        let closure = async move || {
            match user.permissions.is_empty() || user.permissions.len() != *DEFAULT_USER_PERMISSION_SIZE {
                true => return rumtk_error!("User permissions for {:?} is malformed => {:?}", &user.username, &user.permissions),
                false => {
                    match perm {
                        BackendPermKind::Both(perm) => {
                            let user_perm = user.permissions.iter().next().unwrap_or(&DEFAULT_USER_PERMISSIONS);
                            let user_role = user_perm.0.clone();
                            let user_access = user_perm.1.clone();
                            let has_perm = user_role >= perm.0 && user_access == perm.1;
                            Ok(has_perm)
                        },
                        _ => rumtk_error!("Unknown or incomplete permission kind => {:?}", perm)
                    }
                }
            }
        };

        closure()
    }
}
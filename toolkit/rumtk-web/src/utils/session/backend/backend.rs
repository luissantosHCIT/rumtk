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
use crate::session::credentials::{Credentials, UserCredentials};
use crate::session::sql::{SQL_SELECT_TOKEN, SQL_SELECT_USER};
use crate::session::user::{User, UserAccess, UserPermission, UserPermissions, UserRoles};
use crate::RUMString;
use axum_login::{AuthnBackend, AuthzBackend, UserId};
use rumtk_core::base::{RUMError, RUMResult};
use rumtk_core::constants::DEFAULT_CONSTANT_TIME_DURATION;
use rumtk_core::db::RUMSqlitePool;
use rumtk_core::dependencies::maplit::hashset;
use rumtk_core::hash::{hash_resolve_pepper, hash_verify_password};
use rumtk_core::serde::{RUMDeJson, RUMSerJson};
use rumtk_core::{rumtk_benchmark_snippet_async, rumtk_error, rumtk_instrumentation_constant_time_exec_async, rumtk_sql_query_async};
use std::collections::HashSet;
use std::future::Future;

#[derive(Clone)]
struct Backend {
    controller: BackendController,
}

impl Backend {
    pub fn new(db: RUMSqlitePool) -> Self {
        Self { db }
    }
}

impl AuthnBackend for Backend {
    type User = User;
    type Credentials = Credentials;
    type Error = RUMError;

    #[inline(always)]
    async fn authenticate(&self, creds: Self::Credentials) -> RUMAuthorizationResult<Option<User>> {
        todo!()
    }

    #[inline(always)]
    fn get_user(&self, user_id: &UserId<Self>) -> impl Future<Output = RUMAuthorizationResult<Option<User>>> {
        todo!()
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
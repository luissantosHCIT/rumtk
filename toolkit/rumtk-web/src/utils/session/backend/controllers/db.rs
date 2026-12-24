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
use crate::session::backend::controllers::sql::{SQL_SELECT_TOKEN, SQL_SELECT_USER};
use crate::session::backend::traits::BackendController;
use crate::session::backend::types::{BackendUser, BackendUserResult};
use crate::session::credentials::{Credentials, UserCredentials};
use crate::session::user::User;
use rumtk_core::base::RUMResult;
use rumtk_core::constants::DEFAULT_CONSTANT_TIME_DURATION;
use rumtk_core::db::traits::RUMResolveSQLHandle;
use rumtk_core::db::SQLPool;
use rumtk_core::dependencies::sqlx::Database;
use rumtk_core::hash::{hash_resolve_pepper, hash_verify_password};
use rumtk_core::{rumtk_instrumentation_constant_time_exec_async, rumtk_sql_query_async};

pub struct DBController {
    pool: SQLPool,
}

impl<DB: Database> DBController {
    pub fn new(pool: SQLPool) -> Self {
        Self { pool }
    }

    #[inline(always)]
    pub fn get_pool(&self) -> &SQLPool {
        &self.pool
    }

    #[inline(always)]
    pub fn get_pool_mut(&mut self) -> &mut SQLPool {
        &mut self.pool
    }
}

impl<DB: Database> BackendController for DBController {
    async fn authenticate(&self, creds: Credentials) -> BackendUserResult {
        // Let's first check with the database backend to see if there is already a session for the user
        rumtk_instrumentation_constant_time_exec_async!( async || -> BackendUserResult {
            // It is safe to begin querying here as long as we do not take more than DEFAULT_CONSTANT_TIME_DURATION
            // Load user from caching in-memory database
            let db: &DB = self.pool.resolve();
            let backend_user: BackendUser = rumtk_sql_query_async!(db, Select(SQL_SELECT_USER), creds.username).await?;
            let backend_credentials: UserCredentials = rumtk_sql_query_async!(db, Select(SQL_SELECT_TOKEN), backend_user.id, creds.token_kind).await?;

            //
            if hash_verify_password(&backend_credentials.token, &creds.token, &hash_resolve_pepper(None)) {
                let user = User::new(backend_user.id, backend_user.username, backend_credentials, backend_user.permissions)
                return Ok(Some(user));
            }

            Ok(None)
        }, DEFAULT_CONSTANT_TIME_DURATION)?
    }

    async fn get_user(&self, id: u64) -> RUMResult<Option<User>> {
        todo!()
    }

    async fn register_user(&self, user: &User) -> RUMResult<()> {
        todo!()
    }
}

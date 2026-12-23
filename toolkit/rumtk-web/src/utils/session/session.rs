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
use rumtk_core::base::RUMResult;
use rumtk_core::db::traits::RUMResolveSQLHandle;
use rumtk_core::db::SQLPool;
use rumtk_core::time::{RUMAsyncDuration, RUMDuration};
use rumtk_core::{rumtk_spawn_task, rumtk_sql_connect};
use tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer};
use tower_sessions_sqlx_store::sqlx::SqlitePool;
use tower_sessions_sqlx_store::SqliteStore;

pub fn session_manager_init(ttl: u64, max_ttl: i64) -> RUMResult<SessionManagerLayer<SqliteStore>> {
    let pool = rumtk_sql_connect!()??;
    let pool_copy = <SQLPool as RUMResolveSQLHandle<SqlitePool>>::resolve(&pool).clone();
    let session_store = SqliteStore::new(pool_copy);

    // Activate session deletion task
    rumtk_spawn_task!( session_store
        .clone()
        .continuously_delete_expired(RUMAsyncDuration::from_secs(ttl))
    );

    Ok(
        SessionManagerLayer::new(session_store)
           .with_secure(true)
           .with_expiry(Expiry::OnInactivity(RUMDuration::seconds(max_ttl)))
    )
}




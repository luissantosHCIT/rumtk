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
use crate::db::connection::{SQLConnectionOptions, DEFAULT_WORKER_COUNT};
use crate::strings::rumtk_format;
use rumtk_arena::base::RUMResult;
use rumtk_arena::rumtk_error;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};
use std::str::FromStr;

pub async fn connect(config: &SQLConnectionOptions) -> RUMResult<SqlitePool> {
    let mut options = match SqliteConnectOptions::from_str(&config.uri()) {
        Ok(options) => options,
        Err(err) => return rumtk_error!("Failed to parse the connection URI => {}", err),
    };

    // Config DB connection with WAL journal mode and create if file is missing
    options = options.journal_mode(SqliteJournalMode::Wal)
        .create_if_missing(true);

    match SqlitePoolOptions::new()
        .max_connections(config.workers.unwrap_or(DEFAULT_WORKER_COUNT).into())
        .connect_with(options)
        .await {
        Ok(pool) => Ok(pool),
        Err(err) => rumtk_error!("Failed to initialize the SQLite connection => {}", err),
    }
}


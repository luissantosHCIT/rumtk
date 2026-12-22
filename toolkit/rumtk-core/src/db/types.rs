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
use crate::db::traits::RUMResolveSQLHandle;
use crate::dependencies::sqlx;
pub use sqlx::MySqlPool as RUMMySqlPool;
pub use sqlx::PgPool as RUMPgPool;
pub use sqlx::SqlitePool as RUMSqlitePool;

#[derive(Debug, Clone, PartialEq)]
pub enum SQLQueryType<T> {
    Select(T),
    Update(T),
}

#[derive(Debug, Clone)]
pub enum SQLPool{
    SQLite(RUMSqlitePool),
    PostgreSQL(RUMPgPool),
    MySQL(RUMMySqlPool),
}

impl RUMResolveSQLHandle<RUMSqlitePool> for SQLPool {
    fn resolve(&self) -> &RUMSqlitePool {
        match self {
            SQLPool::SQLite(pool) => pool,
            _ => panic!("Unsupported database type"),
        }
    }
}

impl RUMResolveSQLHandle<RUMPgPool> for SQLPool {
    fn resolve(&self) -> &RUMPgPool {
        match self {
            SQLPool::PostgreSQL(pool) => pool,
            _ => panic!("Unsupported database type"),
        }
    }
}

impl RUMResolveSQLHandle<RUMMySqlPool> for SQLPool {
    fn resolve(&self) -> &RUMMySqlPool {
        match self {
            SQLPool::MySQL(pool) => pool,
            _ => panic!("Unsupported database type"),
        }
    }
}


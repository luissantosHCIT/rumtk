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
mod sqlite;
mod connection;
pub mod types;
pub mod helpers;
pub mod traits;

pub use connection::{SQLConnectionOptions, SQLConnectionType, DEFAULT_WORKER_COUNT};
pub use helpers::*;
pub use types::*;

///
/// Prepares the connection options for a SQL database connection.
/// Calling this macro will return a [SQLConnectionOptions] struct instance which can be used with
/// [rumtk_sql_connect] to get a connection handle to the database.
///
/// ## Notes
/// - The default connection options are SQLite with an in-memory database.
///
/// ## Example
/// ### Default Connection Options
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!();
///
/// assert_eq!(options.connection_type, SQLConnectionType::SQLite, "The default connection is not SQLite!");
/// assert!(options.is_in_memory(), "The default connection is SQLite but not in-memory!");
/// ```
/// ### Specific DB
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!(SQLConnectionType::SQLite);
///
/// assert_eq!(options.connection_type, SQLConnectionType::SQLite, "The connection is not SQLite!");
/// assert!(options.is_in_memory(), "The connection is SQLite but not in-memory!");
/// ```
/// ### In-Memory SQLite
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!(
///     SQLConnectionType::SQLite,
///     Some(":memory:".to_string())
/// );
///
/// assert_eq!(options.connection_type, SQLConnectionType::SQLite, "The connection is not SQLite!");
/// assert!(options.is_in_memory(), "The connection is SQLite but not in-memory!");
/// ```
/// ### Specific File
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!(
///     SQLConnectionType::SQLite,
///     Some("mydb.sqlite".to_string())
/// );
///
/// assert_eq!(options.connection_type, SQLConnectionType::SQLite, "The connection is not SQLite!");
/// assert!(!options.is_in_memory(), "The connection is SQLite and in-memory, which is not expected!");
/// ```
/// ### Specific File & Options
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!(
///     SQLConnectionType::SQLite,
///     Some("mydb.sqlite".to_string()),
///     Some("mode=ro".to_string())
/// );
///
/// assert_eq!(options.connection_type, SQLConnectionType::SQLite, "The connection is not SQLite!");
/// assert!(!options.is_in_memory(), "The connection is SQLite and in-memory, which is not expected!");
/// ```
/// ### Specific File & Options URI
/// ```
/// use rumtk_core::rumtk_sql_prepare_connection;
/// use rumtk_core::db::SQLConnectionType;
///
/// let options = rumtk_sql_prepare_connection!(
///     SQLConnectionType::SQLite,
///     Some("mydb.sqlite".to_string()),
///     Some("mode=ro".to_string())
/// );
/// let uri = options.uri();
///
/// assert_eq!(uri, "sqlite:mydb.sqlite?mode=ro", "The connection URI is wrong!");
/// ```
///
#[macro_export]
macro_rules! rumtk_sql_prepare_connection {
    (  ) => {{
        use $crate::db::SQLConnectionOptions;

        SQLConnectionOptions::default()
    }};
    ( $connection_type:expr ) => {{
        use $crate::db::DEFAULT_WORKER_COUNT;

        rumtk_sql_prepare_connection!($connection_type, None, None, Some(DEFAULT_WORKER_COUNT))
    }};
    ( $connection_type:expr, $connection_str:expr ) => {{
        use $crate::db::DEFAULT_WORKER_COUNT;

        rumtk_sql_prepare_connection!($connection_type, $connection_str, None, Some(DEFAULT_WORKER_COUNT))
    }};
    ( $connection_type:expr, $connection_str:expr, $options:expr ) => {{
        use $crate::db::DEFAULT_WORKER_COUNT;

        rumtk_sql_prepare_connection!($connection_type, $connection_str, $options, Some(DEFAULT_WORKER_COUNT))
    }};
    ( $connection_type:expr, $connection_str:expr, $options:expr, $workers:expr ) => {{
        use $crate::db::SQLConnectionOptions;

        SQLConnectionOptions::new($connection_type, $connection_str, $options, $workers)
    }};
}

///
/// Connect to a database.
///
/// Currently supported databases are:
/// - [SQLite](https://sqlite.org/)
///
/// ## Examples
/// ### In-Memory SQLite DB
/// ```
/// use rumtk_core::{rumtk_sql_connect_async, rumtk_resolve_task, rumtk_spawn_task};
///
/// let future = async move || {
///     rumtk_sql_connect_async!()
/// };
/// let task = rumtk_spawn_task!(future());
/// let connection = rumtk_resolve_task!(task).unwrap();
///
/// assert!(connection.is_ok(), "Connection could not be started!");
/// ```
///
#[macro_export]
macro_rules! rumtk_sql_connect_async {
    (  ) => {{
        use $crate::rumtk_sql_prepare_connection;

        let opts = rumtk_sql_prepare_connection!();
        rumtk_sql_connect_async!(&opts)
    }};
    ( $opts:expr ) => {{
        use $crate::db::{connect};

        connect($opts).await
    }};
}

///
/// Connect to a database from synchronous code.
///
/// This macro is a wrapper around the asynchronous [`rumtk_sql_connect_async`](crate::rumtk_sql_connect_async) macro.
///
/// Currently supported databases are:
/// - [SQLite](https://sqlite.org/)
///
/// ## Examples
/// ### In-Memory SQLite DB
/// ```
/// use rumtk_core::{rumtk_sql_connect};
///
/// let connection = rumtk_sql_connect!();
///
/// assert!(connection.is_ok(), "Connection could not be started!");
/// ```
#[macro_export]
macro_rules! rumtk_sql_connect {
    (  ) => {{
        use $crate::rumtk_sql_prepare_connection;

        let opts = rumtk_sql_prepare_connection!();
        rumtk_sql_connect!(opts)
    }};
    ( $opts:expr ) => {{
        use $crate::strings::rumtk_format;
        use $crate::{rumtk_sql_connect_async, rumtk_resolve_task, rumtk_spawn_task, rumtk_error};

        let options = $opts.clone();
        let future = async move || {
            // Necessary to force move of copy of options before referencing or you will get lifetime error when crossing to the tokio boundary.
            let options_copy = options;
            // Use reference of moved variable now that its lifetime matches the future's lifetime!
            rumtk_sql_connect_async!(&options_copy)
        };
        let task = rumtk_spawn_task!(future());

        let result = rumtk_resolve_task!(task);

        match result {
            Ok(pool) => Ok(pool),
            Err(err) => rumtk_error!("Error creating connection pool! => {}", err),
        }
    }};
}

///
/// Given a connection of type [Pool<T>](crate::db::Pool) and a query of type [str], execute the query.
///
/// There are 3 modes of execution:
/// - You can send the query with => `rumtk_sql_query_async!(connection, query)`
/// - You can send the query with => `rumtk_sql_query_async!(connection, Select(query))`
/// - You can send the query with => `rumtk_sql_query_async!(connection, Update(query))`
///
/// The latter two modes use [SQLQueryType](SQLQueryType) to route which `sqlx` function to use.
/// See the documentation on [fetch](sqlx::fetch) and [execute](sqlx::execute).
/// The first option reroutes the query to use [SQLQueryType::Select](SQLQueryType::Select) which invokes
/// [fetch](sqlx::fetch) under the hood.
///
/// We query using [query_as](sqlx::query_as) to enable auto conversion into Rust types that you can use
/// immediately. This decision is enforced to ensure safety. For custom types, implement [FromRow](sqlx::FromRow)
/// trait to enable this conversion and validation feature.
///
/// ## Examples
/// ### Create Table
/// ```
/// use rumtk_core::{rumtk_sql_prepare_connection, rumtk_sql_connect_async, rumtk_sql_query_async, rumtk_resolve_task, rumtk_init_threads};
///
/// let result = rumtk_resolve_task!(
///     async move {
///         let options = rumtk_sql_prepare_connection!();
///         let connection = rumtk_sql_connect_async!(&options).unwrap();
///         rumtk_sql_query_async!(
///             &connection,
///             Update("CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT);")
///         );
///
///         return true;
///     }
/// );
///
/// assert!(result, "Failed to create table!");
/// ```
/// ### Create Table & Add Data
/// ```
/// use rumtk_core::base::{RUMResult, RUMVec};
/// use rumtk_core::strings::RUMString;
/// use rumtk_core::{rumtk_sql_prepare_connection, rumtk_sql_connect_async, rumtk_sql_query_async, rumtk_resolve_task, rumtk_init_threads};
///
/// let result: RUMResult<RUMVec<(u32, RUMString)>> = rumtk_resolve_task!(
///     async move {
///         let options = rumtk_sql_prepare_connection!();
///         let connection = rumtk_sql_connect_async!(&options).unwrap();
///         rumtk_sql_query_async!(
///             &connection,
///             Update("CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT);")
///         );
///         rumtk_sql_query_async!(
///             &connection,
///             Update("INSERT INTO test (id, name) VALUES (?, ?)"),
///             1,
///             "Hello World"
///         );
///
///         let result: RUMResult<RUMVec<(u32, RUMString)>> = rumtk_sql_query_async!(
///             &connection,
///             Select("SELECT id, name from test;")
///         );
///
///
///         return result;
///     }
/// );
///
/// let (id, name) = result.unwrap().first().unwrap().clone();
///
/// assert_eq!((id, name.as_str()), (1u32, "Hello World"), "Failed to create, update, and retrieve results from table!");
/// ```
///
#[macro_export]
macro_rules! rumtk_sql_query_async {
    (
        $connection:expr,
        Select($query:expr)
        $(, $args:expr)* $(,)?
    ) => {{
        use $crate::dependencies::sqlx;
        use $crate::db::SQLPool;
        use $crate::db::SQLQueryType::Select;

        match $connection {
            SQLPool::SQLite(pool) => sqlx::query_as($query)
            $(
                .bind($args)
            )*
                .fetch_all(pool)
                .await
                .map_err(|e| e.to_string()),
            _ => Err(String::from("Unsupported database type for query!")),
        }
    }};
    (
        $connection:expr,
        Update($query:expr)
        $(, $args:expr)* $(,)?
    ) => {{
        use $crate::dependencies::sqlx;
        use $crate::db::SQLPool;
        use $crate::db::SQLQueryType::Update;

        match $connection {
            SQLPool::SQLite(pool) => sqlx::query($query)
            $(
                .bind($args)
            )*
                .execute(pool)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string()),
            _ => Err(String::from("Unsupported database type for query!")),
        }
    }};
    (
        $connection:expr,
        $query:expr
        $(, $args:expr)* $(,)?
    ) => {{
        use $crate::db::SQLQueryType::Select;
        $crate::rumtk_sql_query_async!($connection, Select($query) $(, $args)*)
    }};
}

///
/// This is a wrapper macro around [rumtk_sql_query_async!](rumtk_sql_query_async).
///
/// Given a connection of type [Pool<T>](crate::db::Pool) and a query of type [str], execute the query.
///
/// There are 3 modes of execution:
/// - You can send the query with => `rumtk_sql_query_async!(connection, query)`
/// - You can send the query with => `rumtk_sql_query_async!(connection, Select(query))`
/// - You can send the query with => `rumtk_sql_query_async!(connection, Update(query))`
///
/// The latter two modes use [SQLQueryType](SQLQueryType) to route which `sqlx` function to use.
/// See the documentation on [fetch](sqlx::fetch) and [execute](sqlx::execute).
/// The first option reroutes the query to use [SQLQueryType::Select](SQLQueryType::Select) which invokes
/// [fetch](sqlx::fetch) under the hood.
///
/// We query using [query_as](sqlx::query_as) to enable auto conversion into Rust types that you can use
/// immediately. This decision is enforced to ensure safety. For custom types, implement [FromRow](sqlx::FromRow)
/// trait to enable this conversion and validation feature.
///
/// ## Examples
/// ### Create Table
/// ```
/// use rumtk_core::{rumtk_sql_prepare_connection, rumtk_sql_connect_async, rumtk_sql_query_async, rumtk_resolve_task, rumtk_init_threads};
///
/// let result = rumtk_resolve_task!(
///     async move {
///         let options = rumtk_sql_prepare_connection!();
///         let connection = rumtk_sql_connect_async!(&options).unwrap();
///         rumtk_sql_query_async!(
///             &connection,
///             Update("CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT);")
///         );
///
///         return true;
///     }
/// );
///
/// assert!(result, "Failed to create table!");
/// ```
/// ### Create Table & Add Data
/// ```
/// use rumtk_core::base::{RUMResult, RUMVec};
/// use rumtk_core::strings::RUMString;
/// use rumtk_core::{rumtk_sql_prepare_connection, rumtk_sql_connect_async, rumtk_sql_query_async, rumtk_resolve_task, rumtk_init_threads};
///
/// let result: RUMResult<RUMVec<(u32, RUMString)>> = rumtk_resolve_task!(
///     async move {
///         let options = rumtk_sql_prepare_connection!();
///         let connection = rumtk_sql_connect_async!(&options).unwrap();
///         rumtk_sql_query_async!(
///             &connection,
///             Update("CREATE TABLE IF NOT EXISTS test (id INTEGER PRIMARY KEY, name TEXT);")
///         );
///         rumtk_sql_query_async!(
///             &connection,
///             Update("INSERT INTO test (id, name) VALUES (?, ?)"),
///             1,
///             "Hello World"
///         );
///
///         let result: RUMResult<RUMVec<(u32, RUMString)>> = rumtk_sql_query_async!(
///             &connection,
///             Select("SELECT id, name from test;")
///         );
///
///
///         return result;
///     }
/// );
///
/// let (id, name) = result.unwrap().first().unwrap().clone();
///
/// assert_eq!((id, name.as_str()), (1u32, "Hello World"), "Failed to create, update, and retrieve results from table!");
/// ```
///
#[macro_export]
macro_rules! rumtk_sql_query {
    (
        $connection:expr,
        Select($query:expr)
        $(, $args:expr)* $(,)?
    ) => {{
        use $crate::rumtk_resolve_task;

        rumtk_resolve_task!($crate::rumtk_sql_query_async!($connection, Select($query) $(, $args)*))
    }};
    (
        $connection:expr,
        Update($query:expr)
        $(, $args:expr)* $(,)?
    ) => {{
        use $crate::rumtk_resolve_task;

        rumtk_resolve_task!($crate::rumtk_sql_query_async!($connection, Update($query) $(, $args)*))
    }};
    (
        $connection:expr,
        $query:expr
        $(, $args:expr)* $(,)?
    ) => {{
        $crate::rumtk_sql_query!($connection, Select($query) $(, $args)*)
    }};
}

#[cfg(test)]
mod db_tests {
    use crate::db::{SQLConnectionOptions, SQLConnectionType};
    use std::num::NonZero;

    #[test]
    fn test_sqlite_connection_string() {
        let options = SQLConnectionOptions::new(SQLConnectionType::SQLite, None, None, None);
        let options_uri = options.uri();

        assert_eq!(options_uri, "sqlite::memory:", "Wrong uri for SQLite In-memory connection");
    }

    #[test]
    fn test_sqlite_connection_string_with_db() {
        let options = SQLConnectionOptions::new(SQLConnectionType::SQLite, Some("my.db".to_string()), None, None);
        let options_uri = options.uri();

        assert_eq!(options_uri, "sqlite:my.db", "Wrong uri for SQLite In-memory connection");
    }

    #[test]
    fn test_sqlite_connection_string_with_db_with_options() {
        let options = SQLConnectionOptions::new(
            SQLConnectionType::SQLite,
            Some("my.db".to_string()),
            Some("mode=ro".to_string()),
            None
        );
        let options_uri = options.uri();

        assert_eq!(options_uri, "sqlite:my.db?mode=ro", "Wrong uri for SQLite In-memory connection");
    }

    #[test]
    fn test_sqlite_connection_string_with_db_with_options_with_workers() {
        let options = SQLConnectionOptions::new(
            SQLConnectionType::SQLite,
            Some("my.db".to_string()),
            Some("mode=ro".to_string()),
            Some(NonZero::new(4).unwrap())
        );
        let options_uri = options.uri();

        assert_eq!(options_uri, "sqlite:my.db?mode=ro", "Wrong uri for SQLite In-memory connection");
        assert_eq!(options.workers, Some(NonZero::new(4).unwrap()), "Wrong workers for SQLite In-memory connection");
    }
}

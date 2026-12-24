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


///
/// Benchmark how many microseconds it takes to execute an `sync/regular` closure.
///
/// ## Example
/// ```
/// use rumtk_core::{rumtk_benchmark_snippet, rumtk_sleep};
///
/// const EXPECTED: &str = "I ❤ my wife!";
/// let (r, time) = rumtk_benchmark_snippet!(|| {
///     rumtk_sleep!(0.5);
///     EXPECTED
/// });
///
/// assert_eq!(r, EXPECTED);
/// assert!(time > 0, "Function executed in {} microseconds", time);
/// ```
///
#[macro_export]
macro_rules! rumtk_benchmark_snippet {
    ( $closure:expr ) => {{
        use std::time::Instant;

        let start = Instant::now();
        let r = $closure();
        let end = Instant::now();

        let time = end - start;
        let micros = time.as_micros();

        (r, micros)
    }};
}

///
/// Benchmark how many microseconds it takes to execute an `async` closure.
///
/// ## Example
/// ```
/// use rumtk_core::{rumtk_benchmark_snippet_async, rumtk_async_sleep, rumtk_resolve_task};
///
/// const EXPECTED: &str = "I ❤ my wife!";
///
/// async fn test() -> (&'static str, u128) {
///     rumtk_benchmark_snippet_async!(async || {
///         rumtk_async_sleep!(0.5).await;
///         EXPECTED
///     })
/// }
///
/// let (r, time) = rumtk_resolve_task!(test());
///
/// assert_eq!(r, EXPECTED);
/// assert!(time > 0, "Function executed in {} microseconds", time);
/// ```
///
#[macro_export]
macro_rules! rumtk_benchmark_snippet_async {
    ( $closure:expr ) => {{
        use std::time::Instant;

        let start = Instant::now();
        let r = $closure().await;
        let end = Instant::now();

        let time = end - start;
        let micros = time.as_micros();

        (r, micros)
    }};
}

///
/// Attempt to execute closure at a minimum the specified time. Used for helping minimize side
/// channel attacks. This macro should be re-evaluated to harden over time with known
/// sound methods. For now, this is a naive implementation.
///
/// This is the `async` flavor of the [`rumtk_instrumentation_constant_time_exec`] macro.
///
/// `$time` is the minimum execution time in milliseconds.
///
/// ## Example
/// ```
/// use rumtk_arena::base::RUMResult;
/// use rumtk_core::constants::DEFAULT_CONSTANT_TIME_DURATION;
/// use rumtk_core::{
///     rumtk_benchmark_snippet_async,
///     rumtk_instrumentation_constant_time_exec_async,
///     rumtk_async_sleep,
///     rumtk_resolve_task
/// };
///
/// const EXPECTED: &str = "I ❤ my wife!";
///
/// async fn test() -> (&'static str, u128) {
///     rumtk_benchmark_snippet_async!(async || {
///         rumtk_async_sleep!(0.5).await;
///         EXPECTED
///     })
/// }
///
/// async fn constant_time() -> RUMResult<(&'static str, u128)> {
///     rumtk_instrumentation_constant_time_exec_async!(test, DEFAULT_CONSTANT_TIME_DURATION)
/// }
///
/// async fn benchmark_constant_time() -> (RUMResult<(&'static str, u128)>, u128) {
///     rumtk_benchmark_snippet_async!(
///         constant_time
///     )
/// }
///
/// let (r, time) = rumtk_resolve_task!(benchmark_constant_time());
///
/// assert_eq!(r.unwrap().0, EXPECTED);
/// assert!(time > 0, "Function executed in {} microseconds", time);
///
/// ```
///
#[macro_export]
macro_rules! rumtk_instrumentation_constant_time_exec_async {
    ( $closure:expr, $time:expr ) => {{
        use $crate::constants::{MICROS_PER_SEC, MILLIS_PER_SEC};
        use $crate::{rumtk_benchmark_snippet_async, rumtk_async_sleep, rumtk_error};

        let (r, elapsed_micros) = rumtk_benchmark_snippet_async!($closure);

        // Both values in seconds. `$time` is expressed in milliseconds.
        let elapsed_secs = elapsed_micros as f64 / MICROS_PER_SEC as f64;
        let target_secs = $time as f64 / MILLIS_PER_SEC as f64;
        let delta = target_secs - elapsed_secs;

        match delta > 0.0 {
            // If execution already overran the target, there is nothing left to pad.
            true => {
                rumtk_async_sleep!(delta).await;
                Ok(r)
            },
            false if delta < 0.0 => rumtk_error!("Execution took longer than expected! Expected: {}, Actual: {}", target_secs, elapsed_secs),
            false => Ok(r)
        }
    }};
}

///
/// Attempt to execute closure at a minimum the specified time. Used for helping minimize side
/// channel attacks. This macro should be re-evaluated to harden over time with known
/// sound methods. For now, this is a naive implementation.
///
/// This is the `sync` flavor of the [`rumtk_instrumentation_constant_time_exec_async`] macro.
///
/// `$time` is the minimum execution time in milliseconds.
///
/// ## Example
/// ```
/// use rumtk_arena::base::RUMResult;
/// use rumtk_core::constants::DEFAULT_CONSTANT_TIME_DURATION;
/// use rumtk_core::{
///     rumtk_benchmark_snippet,
///     rumtk_instrumentation_constant_time_exec,
///     rumtk_sleep
/// };
///
/// const EXPECTED: &str = "I ❤ my wife!";
///
/// fn test() -> (&'static str, u128) {
///     rumtk_benchmark_snippet!(|| {
///         rumtk_sleep!(0.5);
///         EXPECTED
///     })
/// }
///
/// fn constant_time() -> RUMResult<(&'static str, u128)> {
///     rumtk_instrumentation_constant_time_exec!(test, DEFAULT_CONSTANT_TIME_DURATION)
/// }
///
/// fn benchmark_constant_time() -> (RUMResult<(&'static str, u128)>, u128) {
///     rumtk_benchmark_snippet!(
///         constant_time
///     )
/// }
///
/// let (r, time) = benchmark_constant_time();
///
/// assert_eq!(r.unwrap().0, EXPECTED);
/// assert!(time > 0, "Function executed in {} microseconds", time);
///
/// ```
///
///
#[macro_export]
macro_rules! rumtk_instrumentation_constant_time_exec {
    ( $closure:expr, $time:expr ) => {{
        use $crate::constants::{MICROS_PER_SEC, MILLIS_PER_SEC};
        use $crate::{rumtk_benchmark_snippet, rumtk_sleep, rumtk_error};

        let (r, elapsed_micros) = rumtk_benchmark_snippet!($closure);

        // Both values in seconds. `$time` is expressed in milliseconds.
        let elapsed_secs = elapsed_micros as f64 / MICROS_PER_SEC as f64;
        let target_secs = $time as f64 / MILLIS_PER_SEC as f64;
        let delta = target_secs - elapsed_secs;

        match delta > 0.0 {
            // If execution already overran the target, there is nothing left to pad.
            true => {
                rumtk_sleep!(delta);
                Ok(r)
            },
            false if delta < 0.0 => rumtk_error!("Execution took longer than expected! Expected: {}, Actual: {}", target_secs, elapsed_secs),
            false => Ok(r)
        }
    }};
}
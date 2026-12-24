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
use std::sync::Mutex;

pub static ENV_LOCK: Mutex<()> = Mutex::new(());

///
/// Macro for reading environment variables.
///
/// There are two forms of this macro. The first form takes a single argument,
/// which is the environment variable key. The second form takes two arguments, the first being
/// the environment variable key and the second being the default value to return if the
/// environment variable is not found.
///
/// In the case of the first form, the return value is wrapped within `RUMResult`. The second form
/// returns the values raw since any errors are automatically silenced with the default value.
///
/// ***This macro is safe in multithreading because we use a global lock before reading or writing to the environment variables.***
///
/// ## Examples
/// ### Returning Result
/// ```
/// use rumtk_core::rumtk_env;
///
/// let result = rumtk_env!("MY_ENV_KEY");
/// assert!(result.is_err());
/// ```
///
/// ### With Default Value
/// ```
/// use rumtk_core::rumtk_env;
///
/// let key = "MY_ENV_KEY";
/// let expected = "My_DEFAULT_VALUE";
/// let result = rumtk_env!(key, expected);
/// assert_eq!(&result, expected, "Default value was not returned when querying environment for key: {}", key);
/// ```
///
#[macro_export]
macro_rules! rumtk_env {
    ( $key:expr ) => {{
        use std::env;
        use $crate::env::ENV_LOCK;
        use $crate::rumtk_error;

        match ENV_LOCK.lock() {
            Ok(_) => {
                match env::var($key) {
                    Ok(v) => Ok(v),
                    Err(e) => rumtk_error!("Issue retrieving value from environment key! {} => {}", $key, e),
                }
            }
            Err(e) => rumtk_error!("Failed to acquire lock on environment variable: {}", e),
        }

    }};
    ( $key:expr, $default:expr ) => {{
        use std::env;
        use $crate::env::ENV_LOCK;

        let _lock = ENV_LOCK.lock().unwrap();
        env::var($key).unwrap_or($default.into())
    }};
}


///
/// Macro for updating the environment variables.
///
/// ***This macro is safe in multithreading because we use a global lock before reading or writing to the environment variables.***
///
/// ## Examples
/// ### Adding/Updating Variable
/// ```
/// use rumtk_core::{rumtk_env, rumtk_env_update};
///
/// let key = "MY_ENV_KEY";
/// let expected = "I ❤ my wife!";
///
/// rumtk_env_update!(key, expected);
/// let result = rumtk_env!(key);
/// assert!(result.is_ok());
/// assert_eq!(&result.unwrap(), expected, "Value was not updated when querying environment for key: {}", key);
/// ```
///
#[macro_export]
macro_rules! rumtk_env_update {
    ( $key:expr, $value:expr ) => {{
        use std::env;
        use $crate::env::ENV_LOCK;

        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            env::set_var($key, $value)
        }
    }};
}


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
use crate::buffers::RUMBuffer;
use crate::cast_to_nonnull;
use core::fmt::Display;
pub use format as rumtk_format;
use std::error::Error;

pub type RUMString = String;

///
/// Type used for propagating error messages.
///
pub type RUMResult<T> = Result<T, RUMError>;

pub type RUMVec<T> = Vec<T>;


/////////////////////// Structs ////////////////////////////////
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RUMError{
    pub message: RUMString,
}

/////////////////////// Traits ////////////////////////////////
impl Display for RUMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for RUMError {}

/////////////////////// Conversions ////////////////////////////////
impl From<RUMBuffer> for RUMVec<u8> {
    #[inline]
    fn from(data: RUMBuffer) -> Self {
        let (s, l, c) = data.into_raw_parts();
        let ptr = cast_to_nonnull(s);
        unsafe { Self::from_parts(ptr, l, c) }
    }
}

/////////////////////// Macros ////////////////////////////////

///
/// Macro for creating a `RUMError`. In particular, this macro returns the new `RUMError` instance
/// wrapped in an `Err` variant. Why? To force consumers to handle errors explicitly.
///
/// ## Example
/// ```
/// use rumtk_arena::rumtk_error;
/// use rumtk_arena::base::RUMResult;
///
/// fn my_error() -> RUMResult<()> {
///     rumtk_error!("This is an error message")
/// }
///
/// let error = my_error();
/// assert!(error.is_err());
/// ```
///
#[macro_export]
macro_rules! rumtk_error {
    ($($arg:tt)*) => {{
        use $crate::base::{RUMError, rumtk_format};

        Err(RUMError {
            message: rumtk_format!($($arg)*),
        })
    }};
}


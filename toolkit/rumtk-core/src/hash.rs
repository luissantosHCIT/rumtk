/*
 * rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 * This toolkit aims to be reliable, simple, performant, and standards compliant.
 * Copyright (C) 2025  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 * Copyright (C) 2025  MedicalMasses L.L.C. <contact@medicalmasses.com>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */
use crate::constants::RUMTK_ENV_PEPPER;
use crate::rumtk_env;
use argon2::{Algorithm, Argon2, Params, PasswordHasher, PasswordVerifier, Version};
use rumtk_arena::base::{RUMResult, RUMVec};
use rumtk_arena::rumtk_error;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};

//////////////////////////// Basic Hashing Functions //////////////////////////////////////
#[inline]
pub fn hash_data<T>(t: &T) -> u64
where
    T: Hash + ?Sized,
{
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

#[inline]
pub fn has_same_hash<T: Hash>(lhs: &T, rhs: &T) -> bool {
    let lhs_hash = hash_data(lhs);
    let rhs_hash = hash_data(rhs);
    lhs_hash == rhs_hash
}


//////////////////////////// Password Hashing Functions //////////////////////////////////////
fn hash_new_argon(pepper: &Option<RUMVec<u8>>) -> RUMResult<Argon2> {
    match pepper {
        Some(pepper) => {
            match Argon2::new_with_secret(
                pepper,
                Algorithm::default(),
                Version::default(),
                Params::default(),
            ) {
                Ok(argon2) => Ok(argon2),
                Err(e) => rumtk_error!("Failed to create argon2 instance => {}", e),
            }
        },
        None => Ok(Argon2::default()),
    }
}

///
/// Helper function to resolve pepper from path or environment variable.
///
/// The `path` is an optional path to a file containing the pepper.
/// We check the path first, and if it is not provided or fails, we check the environment variable.
///
/// The environment variable is named [`RUMTK_PEPPER`](crate::constants::RUMTK_ENV_PEPPER).
///
/// ## Examples
/// ### No Path or Env
/// ```
/// use rumtk_core::hash::hash_resolve_pepper;
///
/// let pepper = hash_resolve_pepper(None);
/// assert!(pepper.is_none());
/// ```
/// ### With Path
/// ```
/// use std::fs;
/// use rumtk_core::hash::hash_resolve_pepper;
/// use rumtk_core::{rumtk_generate_id, strings::rumtk_format};
///
/// let fpath = rumtk_format!("/tmp/.{}", rumtk_generate_id!());
/// let pepper_value = "I ❤ my wife!";
///
/// fs::write(&fpath, pepper_value.as_bytes()).unwrap();
///
/// let pepper = hash_resolve_pepper(Some(&fpath));
/// assert!(pepper.is_some());
/// assert_eq!(pepper.unwrap(), pepper_value.as_bytes().to_vec(), "Resolved pepper mismatches!");
///
/// fs::remove_file(&fpath).unwrap();
/// ```
/// ### With Env Path
/// ```
/// use std::fs;
/// use rumtk_core::constants::RUMTK_ENV_PEPPER;
/// use rumtk_core::hash::hash_resolve_pepper;
/// use rumtk_core::{rumtk_generate_id, strings::rumtk_format, rumtk_env_update};
///
/// let fpath = rumtk_format!("/tmp/.{}", rumtk_generate_id!());
/// let pepper_value = "I ❤ my wife!";
///
/// fs::write(&fpath, pepper_value.as_bytes()).unwrap();
///
/// rumtk_env_update!(RUMTK_ENV_PEPPER, &fpath);
/// let pepper = hash_resolve_pepper(None);
/// assert!(pepper.is_some());
/// assert_eq!(pepper.unwrap(), pepper_value.as_bytes().to_vec(), "Resolved pepper mismatches!");
///
/// fs::remove_file(&fpath).unwrap();
/// ```
/// ### With Env Value
/// ```
/// use std::fs;
/// use rumtk_core::constants::RUMTK_ENV_PEPPER;
/// use rumtk_core::hash::hash_resolve_pepper;
/// use rumtk_core::{rumtk_generate_id, strings::rumtk_format, rumtk_env_update};
///
/// let fpath = rumtk_format!("/tmp/.{}", rumtk_generate_id!());
/// let pepper_value = "I ❤ my wife!";
///
/// fs::write(&fpath, pepper_value.as_bytes()).unwrap();
///
/// rumtk_env_update!(RUMTK_ENV_PEPPER, pepper_value);
/// let pepper = hash_resolve_pepper(None);
/// assert!(pepper.is_some());
/// assert_eq!(pepper.unwrap(), pepper_value.as_bytes().to_vec(), "Resolved pepper mismatches!");
///
/// fs::remove_file(&fpath).unwrap();
/// ```
///
pub fn hash_resolve_pepper(path: Option<&str>) -> Option<RUMVec<u8>> {
    // Check if path is provided
    if let Some(path) = path {
        match fs::read(path) {
            Ok(pepper) => Some(pepper.into()),
            Err(_) => None,
        }
    } else {
        // See if environment variable is provided
        let pepper = rumtk_env!(RUMTK_ENV_PEPPER, "");

        if !pepper.is_empty() {
            match fs::read(&pepper) {
                Ok(pepper) => Some(pepper.into()),  // Return the contents of the pepper file as the pepper value
                Err(_) => Some(pepper.into()),               // Return the raw pepper value
            }
        } else {
            None
        }
    }
}

///
/// Cryptographically strong password hashing using Argon2
///
pub fn hash_password(password: &[u8], pepper: &Option<RUMVec<u8>>) -> RUMResult<RUMVec<u8>> {
    let argon2 = hash_new_argon(pepper)?;

    match argon2.hash_password(password) {
        Ok(hash) => Ok(hash.to_string().into()),
        Err(e) => rumtk_error!("Failed to hash password with Argon => {}", e),
    }
}

///
/// Cryptographically strong password verification using Argon2
///
pub fn hash_verify_password(password: &[u8], hash: &str, pepper: &Option<RUMVec<u8>>) -> RUMResult<bool> {
    let argon2 = hash_new_argon(pepper)?;

    match argon2.verify_password(password, hash) {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}

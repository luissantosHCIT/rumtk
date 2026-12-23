/*
 * rumtk attempts to implement HL7 and medical protocols for interoperability in medicine.
 * This toolkit aims to be reliable, simple, performant, and standards compliant.
 * Copyright (C) 2025  Luis M. Santos, M.D. <lsantos@medicalmasses.com>
 * Copyright (C) 2025  Ethan Dixon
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
use crate::rumtk_core::hash::has_same_hash;
use crate::rumtk_core::strings::RUMString;
use crate::utils::packaging::{minify_asset, Asset};
use std::{fs, path};
mod defaults;

use crate::rumtk_core::base::RUMResult;
pub use defaults::*;
use rumtk_core::rumtk_error;

pub fn bundle_css(sources: &Vec<String>, out_dir: &str, out_file: &str, skip_default_css: bool) -> RUMResult<()> {
    let mut css: RUMString = match skip_default_css {
        true => RUMString::default(),
        false => DEFAULT_CSS.to_string(),
    };

    for source in sources {
        let css_data = fs::read_to_string(source).unwrap_or_default();
        css += &css_data;
    }

    fs::create_dir_all(out_dir).unwrap_or_default();

    let path = path::Path::new(out_dir)
        .join(out_file)
        .with_extension("css");
    let out_path = match path
        .to_str()
    {
        Some(path) => path,
        None => return rumtk_error!("Could not create path to CSS file!"),
    };

    let minified = match minify_asset(Asset::CSS(&css))
    {
        Ok(minified) => minified,
        Err(err) => return rumtk_error!("Failed to minify the CSS contents! {}", err),
    };

    let file_exists = fs::exists(&out_path).unwrap_or_default();
    let skip_write_css = file_exists
        && has_same_hash(
            &minified,
            &fs::read_to_string(&out_path)
                .unwrap_or_default()
                .to_string(),
        );

    if !skip_write_css {
        println!("Generated minified CSS file!");
        match fs::write(&out_path, minified){
            Ok(_) => (),
            Err(err) => return rumtk_error!("Failed to write to CSS file! {}", err),
        };
    }
    Ok(())
}

pub fn collect_css_sources(root: &str, depth: u8) -> Vec<String> {
    let mut files = Vec::<String>::new();

    let dirs = match fs::read_dir(root) {
        Ok(dirs) => dirs,
        Err(_) => return files,
    };

    for dir_entry in dirs {
        let dir = dir_entry.unwrap();
        let dir_name = dir.file_name().into_string().unwrap();
        let dir_path = dir.path().to_str().unwrap().to_string();
        if dir_name.ends_with(".css") && dir_name != DEFAULT_OUT_CSS {
            files.push(dir_path.clone());
        }

        if depth == 255 {
            return files;
        }

        if dir.file_type().unwrap().is_dir() {
            files.extend(collect_css_sources(&dir_path, depth + 1));
        }
    }

    files
}

#[macro_export]
macro_rules! rumtk_web_compile_css_bundle {
    (  ) => {{
        use $crate::css::DEFAULT_OUT_CSS_DIR;
        let sources = collect_css_sources(DEFAULT_OUT_CSS_DIR, 0);
        rumtk_web_compile_css_bundle!(DEFAULT_OUT_CSS_DIR, true);
    }};
    ( $static_dir_path:expr ) => {{
        rumtk_web_compile_css_bundle!($static_dir_path, true);
    }};
    ( $static_dir_path:expr, $skip_default_css:expr ) => {{
        use $crate::css::{bundle_css, collect_css_sources};
        use $crate::css::{DEFAULT_OUT_CSS, DEFAULT_OUT_CSS_DIR};
        let sources = collect_css_sources($static_dir_path, 0);
        bundle_css(
            &sources,
            DEFAULT_OUT_CSS_DIR,
            DEFAULT_OUT_CSS,
            $skip_default_css,
        );
    }};
}

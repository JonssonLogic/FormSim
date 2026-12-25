//! The errors of the lower crates as diagnostics. Every match over an error enum is
//! exhaustive and has no wildcard arm, so that a new variant stops this crate from compiling
//! until it has a message ID (ADR-0011); only formsim-results' `FileEnd`, which is
//! `#[non_exhaustive]`, has one.

mod geom;
mod mesh;
mod model;
mod results;
mod run;

pub(crate) use geom::geom_error;
pub(crate) use mesh::mesh_error;
pub(crate) use model::{problem, read_error};
pub(crate) use results::{file_end, results_error};
pub(crate) use run::{element_error, explicit_error, material_error, run_warning, setup_error};

use crate::strings::api;

/// How many items a list shows before it counts the rest.
const SHOWN: usize = 5;

/// The first [`SHOWN`] items joined by ", ", and how many more there are.
fn shown(items: &[String]) -> String {
    let list = items
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if items.len() > SHOWN {
        api::LIST_MORE.render(&[("items", &list), ("more", &(items.len() - SHOWN))])
    } else {
        list
    }
}

/// The names in quotes, as `"a"`, `"a" or "b"`, or `"a", "b" or "c"`.
fn one_of(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("\"{name}\"")).collect();
    match quoted.split_last() {
        Some((last, items)) if !items.is_empty() => {
            api::LIST_OR.render(&[("items", &items.join(", ")), ("last", last)])
        }
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// A vector as (x, y, z).
fn components(v: &formsim_core::math::Vec3) -> String {
    format!(
        "({}, {}, {})",
        crate::strings::Num(v.x),
        crate::strings::Num(v.y),
        crate::strings::Num(v.z)
    )
}

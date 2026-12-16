//! The live page's shaders: functions of a place and a time, from
//! examples/live/Live.xtl, each made a whole WGSL module.
//!
//! The entry points and the uniform are written here by hand until the
//! compiler makes them (docs/plan.md, Saga 1's interface step).

mod page;
mod source;

use std::error::Error;
use std::path::Path;

use shader_lower::{Param, lower};

pub use page::page;

/// A shader of the page.
pub struct Demo {
    /// Its name in the page's address and buttons.
    pub name: &'static str,
    /// Its X_eTaL, with the functions it uses.
    pub xetal: String,
    /// The WGSL the compiler wrote.
    pub wgsl: String,
    /// That and the entry points around it, as the page draws it.
    pub module: String,
}

/// The page's shaders in order: name, function, and the library's
/// functions it calls.
const DEMOS: [(&str, &str, &[&str]); 5] = [
    ("ball", "b_all", &["u_nit", "l_it"]),
    ("waves", "w_aves", &[]),
    ("horizon", "h_orizon", &[]),
    ("rings", "r_ings", &[]),
    ("light", "l_ight", &["u_nit", "l_it"]),
];

/// Every shader of the page, compiled from the library `file`.
pub fn demos(file: &Path) -> Result<Vec<Demo>, Box<dyn Error>> {
    let text = std::fs::read_to_string(file)?;
    let params = [Param::float("p", &[2]), Param::float("t", &[])];
    let compile = |(name, function, uses): &(&'static str, &str, &[&str])| {
        let lowered = lower(file, function, &params)?;
        let program = shader_profile::check(&lowered).map_err(|e| format!("{function}: {e}"))?;
        let wgsl = shader_wgsl::function(function, &program)?;
        Ok(Demo {
            name,
            xetal: source::definitions(&text, &[&[*function], *uses].concat()),
            module: format!("{wgsl}{}", source::entries(&wgsl.name)),
            wgsl: wgsl.to_string(),
        })
    };
    DEMOS.iter().map(compile).collect()
}

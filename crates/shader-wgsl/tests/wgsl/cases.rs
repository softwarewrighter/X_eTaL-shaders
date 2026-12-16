//! Functions to emit, from the profile's and the lowering's files.

use std::path::{Path, PathBuf};

use shader_lower::{Param, Scalar, lower};
use shader_wgsl::{EmitError, Function, function};

pub const PROFILE: &str = "tests/profile/Profile.xtl";
pub const PROBES: &str = "crates/shader-lower/tests/fixtures/Probes.xtl";

pub fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// `n:3 m:2x2 t: i:int b:bool`.
fn param(text: &str) -> Param {
    let (name, ty) = text.split_once(':').expect("name:type");
    let axes = ty.split('x').filter_map(|a| a.parse().ok());
    match ty {
        "int" => Param::new(name, Scalar::I64, &[]),
        "bool" => Param::new(name, Scalar::Bool, &[]),
        _ => Param::float(name, &axes.collect::<Vec<usize>>()),
    }
}

pub fn emitted(file: &Path, name: &str, params: &str) -> Result<Function, EmitError> {
    let params: Vec<Param> = params.split(' ').map(param).collect();
    let lowered = lower(file, name, &params).unwrap_or_else(|e| panic!("{e}"));
    let program = shader_profile::check(&lowered).unwrap_or_else(|e| panic!("{name}: {e}"));
    function(name, &program)
}

/// Every function of the profile's file, its parameters from its first
/// `run:` note: (name, parameters).
pub fn profile() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root(PROFILE)).expect("the profile");
    let (mut found, mut params) = (Vec::new(), None);
    for line in text.lines() {
        if let Some(note) = line.strip_prefix("## run: ") {
            let names: Vec<&str> = note
                .split(';')
                .filter_map(|a| a.trim().split_once(" = "))
                .map(|a| a.0)
                .collect();
            params.get_or_insert(names.join(" "));
        } else if let Some((name, _)) = line.strip_prefix("l:").and_then(|l| l.split_once(" :=")) {
            found.push((name.to_string(), params.take().expect("a run: note")));
        }
    }
    found
}

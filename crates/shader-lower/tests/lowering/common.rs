//! The fixture library, and how to ask for one of its functions.

use std::path::{Path, PathBuf};

use shader_lower::{Checked, LowerError, Op, Param, lower};

pub fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/Probes.xtl")
}

/// `function` of the fixture, for Float parameters written `n:3 m:4x4 t:`.
pub fn lowered(function: &str, params: &str) -> Result<Checked, LowerError> {
    let params: Vec<Param> = params.split(' ').map(param).collect();
    lower(&fixture(), function, &params)
}

fn param(text: &str) -> Param {
    let (name, shape) = text.split_once(':').expect("name:shape");
    let axes = shape.split('x').filter(|a| !a.is_empty());
    let shape: Vec<usize> = axes.map(|a| a.parse().expect("a length")).collect();
    Param::float(name, &shape)
}

pub fn result_type(program: &Checked) -> String {
    program.ty(program.program.outputs[0]).to_string()
}

pub fn guards(program: &Checked) -> usize {
    count(program, |op| matches!(op, Op::Guard { .. }))
}

pub fn regions(program: &Checked) -> usize {
    count(program, |op| matches!(op, Op::Region { .. }))
}

fn count(program: &Checked, is: impl Fn(&Op) -> bool) -> usize {
    program.program.values.iter().filter(|v| is(&v.op)).count()
}

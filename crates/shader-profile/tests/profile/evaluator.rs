//! The specification: the pinned evaluator, run on one call.

use std::process::Command;

use shader_lower::Param;

use crate::case::{Case, root};
use crate::params::expression;

/// What the evaluator prints for the case's function of the arguments,
/// as numbers in row order (a Bool is 1 or 0).
pub fn numbers(case: &Case, arguments: &[(Param, &str)]) -> Vec<f64> {
    let args: Vec<String> = arguments
        .iter()
        .map(|(p, items)| expression(p, items))
        .collect();
    let function = format!("f:{}", case.function);
    let call = match args.as_slice() {
        [x] => format!("{function} {x}"),
        [x, y] => format!("{x} {function} {y}"),
        [x, y, z] => format!("({x} {function} {y})_ {z}"),
        _ => panic!("{function}: one to three arguments here"),
    };
    let file = case.file.canonicalize().expect("the library");
    let program = format!("\"f:\" u_se< \"{}\"\n{call}", file.display());
    let xetal = Command::new(root("bin/xetal"))
        .args(["eval", "-e", &program])
        .output();
    let out = xetal.expect("bin/xetal: run just toolchain");
    assert!(
        out.status.success(),
        "{call}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).expect("text");
    text.split_whitespace()
        .map(|w| w.parse().expect("a number"))
        .collect()
}

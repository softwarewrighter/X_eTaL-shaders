//! Every function of tests/profile/Profile.xtl is in the profile, and
//! in f32 and i32 gives what the evaluator gives.

use std::collections::HashMap;

use shader_lower::{Param, Scalar, lower};
use xetal_gpu_xir::interp::{Array, Data, run};

use crate::case::{Case, cases, root};
use crate::{evaluator, params};

/// How far an f32 result may be from the f64 one, of its size (of 1,
/// below 1): a few roundings at 6e-8 each.
const NEAR: f64 = 1e-6;

#[test]
fn each_agrees_with_the_evaluator() {
    let files = ["tests/profile/Profile.xtl", "examples/live/Live.xtl"];
    for case in files.iter().flat_map(|file| cases(&root(file))) {
        let runs = case.notes("run");
        assert!(!runs.is_empty(), "{}: no run: line", case.function);
        for note in runs {
            agrees(&case, &params::arguments(note));
        }
    }
}

fn agrees(case: &Case, arguments: &[(Param, &str)]) {
    let name = &case.function;
    let wanted = evaluator::numbers(case, arguments);
    let given = in_single(case, arguments);
    let given = match &given.data {
        Data::Float(v) => v.clone(),
        Data::Int(v) => v.iter().map(|x| *x as f64).collect(),
        Data::Bool(v) => v.iter().map(|x| f64::from(u8::from(*x))).collect(),
    };
    assert_eq!(given.len(), wanted.len(), "{name}: items");
    for (g, w) in given.iter().zip(&wanted) {
        assert!(
            (g - w).abs() <= NEAR * w.abs().max(1.0),
            "{name}: {given:?}, the evaluator {wanted:?}"
        );
    }
}

/// The function through the lowering and the profile, then interpreted.
fn in_single(case: &Case, arguments: &[(Param, &str)]) -> Array {
    let name = &case.function;
    let types: Vec<Param> = arguments.iter().map(|(p, _)| p.clone()).collect();
    let lowered = lower(&case.file, name, &types).unwrap_or_else(|e| panic!("{e}"));
    let program = shader_profile::check(&lowered).unwrap_or_else(|e| panic!("{name}: {e}"));
    for ty in &program.types {
        assert!(
            !matches!(ty.scalar, Scalar::F64 | Scalar::I64),
            "{name}: a 64-bit value is left"
        );
    }
    let inputs: HashMap<String, Array> = arguments
        .iter()
        .map(|(p, items)| (p.name.clone(), params::array(p, items)))
        .collect();
    run(&program, &inputs)
        .unwrap_or_else(|e| panic!("{name}: {}", e.0))
        .remove(0)
}

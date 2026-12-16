//! Values that depend on nothing the caller gives: computed here, in
//! f64 and i64 as X_eTaL does, to see what a shader compiler would.

use std::collections::HashMap;

use xetal_gpu_xir::check;
use xetal_gpu_xir::interp::{Array, Data, run};
use xetal_gpu_xir::ir::{Const, Op, Program, Ty, Value, ValueId};

use crate::fits;
use crate::walk::Known;

/// The value of `op` when every argument is known. Loops and checks
/// are not computed: what is in them is checked on its own.
pub(crate) fn result(op: &Op, ty: &Ty, known: &Known) -> Option<Array> {
    if matches!(op, Op::Region { .. } | Op::Input) {
        return None;
    }
    let mut values = Vec::new();
    for id in op.args() {
        values.push(constant(values.len(), known[id.0].as_ref()?));
    }
    let mut next = 0..values.len();
    let op = op.remap(|_| ValueId(next.next().unwrap_or_default()));
    let outputs = vec![ValueId(values.len())];
    values.push(Value {
        name: "known".to_string(),
        ty: Some(ty.clone()),
        op,
    });
    let program = check(Program { values, outputs }).ok()?;
    run(&program, &HashMap::new()).ok()?.pop()
}

fn constant(i: usize, array: &Array) -> Value {
    Value {
        name: format!("c{i}"),
        ty: Some(array.ty()),
        op: Op::Const(match &array.data {
            Data::Float(v) => Const::Float(v.clone()),
            Data::Int(v) => Const::Int(v.clone()),
            Data::Bool(v) => Const::Bool(v.clone()),
        }),
    }
}

/// A computed constant no shader compiler accepts: WGSL makes it an
/// error (its section 15.7.2). Written ones are fits.rs's.
pub(crate) fn reasons(op: &Op, result: Option<&Array>) -> Vec<String> {
    let reason = match result.map(|r| &r.data) {
        _ if matches!(op, Op::Const(_)) => None,
        Some(Data::Float(v)) => v.iter().find(|x| !(**x as f32).is_finite()).map(|x| {
            let what = if x.is_nan() {
                "not a number"
            } else {
                "infinite in a shader's f32"
            };
            format!("a constant computed here is {what}")
        }),
        Some(Data::Int(v)) => v.iter().find_map(|x| fits::int(*x)),
        _ => None,
    };
    reason.into_iter().collect()
}

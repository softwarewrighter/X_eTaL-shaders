//! Where the evaluator stops and a shader would go on: checked as far
//! as the arguments are known.

use xetal_gpu_xir::interp::{Array, Data};
use xetal_gpu_xir::ir::{MapOp, Op, Ty, ValueId};

use crate::walk::Known;

pub(crate) fn reasons(op: &Op, types: &[Ty], known: &Known) -> Vec<String> {
    let of = |id: &ValueId| known[id.0].as_ref();
    let reason = match op {
        Op::Map {
            op: MapOp::Div | MapOp::IDiv | MapOp::Mod,
            args,
        } => of(&args[1])
            .filter(|d| has(d, |x| x == 0.0))
            .map(|_| "division by zero: the divisor is 0".to_string()),
        Op::Map {
            op: MapOp::Pow,
            args,
        } => of(&args[0])
            .filter(|b| has(b, |x| x < 0.0))
            .and_then(|_| power(of(&args[1]))),
        Op::Lookup { axis, idx, arg } => {
            of(idx).and_then(|at| position(at, types[arg.0].shape.0[axis - 1]))
        }
        Op::Select { cond, .. } if !types[cond.0].shape.0.is_empty() => Some(format!(
            "a condition is one Bool, and this one has the shape {} (`m_ax` and `m_in` choose item by item)",
            types[cond.0].shape
        )),
        Op::Guard { cond, message } => guard(of(cond), message),
        _ => None,
    };
    reason.into_iter().collect()
}

fn has(array: &Array, is: impl Fn(f64) -> bool) -> bool {
    match &array.data {
        Data::Float(v) => v.iter().any(|x| is(*x)),
        Data::Int(v) => v.iter().any(|x| is(*x as f64)),
        Data::Bool(v) => v.iter().any(|x| is(f64::from(u8::from(*x)))),
    }
}

/// A negative number may be raised to a whole number, if it is known.
fn power(exponent: Option<&Array>) -> Option<String> {
    let whole = exponent.is_some_and(|e| !has(e, |x| x.fract() != 0.0));
    (!whole).then(|| {
        "`^` of a negative number needs a whole exponent, known while compiling".to_string()
    })
}

/// The lowering checks the positions written where they are used; this
/// one finds those a loop's body was given.
fn position(at: &Array, length: usize) -> Option<String> {
    let outside = has(at, |x| x < 1.0 || x > length as f64);
    outside.then(|| format!("a position is outside 1..{length}"))
}

/// A check that is known to pass is no check; one that fails, or that
/// the values at run time decide, refuses the program.
fn guard(fails: Option<&Array>, message: &str) -> Option<String> {
    match fails {
        Some(fails) if has(fails, |x| x != 0.0) => Some(format!("always stops with \"{message}\"")),
        Some(_) => None,
        None => Some(format!(
            "may stop with \"{message}\", and a shader cannot stop"
        )),
    }
}

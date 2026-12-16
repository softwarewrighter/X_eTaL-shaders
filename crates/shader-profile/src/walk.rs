//! Every value of a program, in order, the bodies of its loops and
//! branches included: what is known of it, and what is wrong with it.

use xetal_gpu_xir::interp::Array;
use xetal_gpu_xir::ir::{Op, Program, ValueId};
use xetal_gpu_xir::{Checked, check};

use crate::{Reason, edges, fits, known};

/// What is known while compiling of each value so far.
pub(crate) type Known = Vec<Option<Array>>;

pub(crate) fn reasons(program: &Checked) -> Vec<Reason> {
    let mut found = Vec::new();
    values(program, &[], &mut found);
    found
}

/// `inputs` are the known arguments of a body, in input order.
fn values(program: &Checked, inputs: &[Option<Array>], found: &mut Vec<Reason>) {
    let mut known: Known = Vec::new();
    let mut inputs = inputs.iter().cloned();
    for (value, ty) in program.program.values.iter().zip(&program.types) {
        // A predicated operation is checked as if it ran.
        let op = plain(&value.op);
        let mut wrong = fits::reasons(op, ty);
        wrong.extend(edges::reasons(op, &program.types, &known));
        let result = match op {
            Op::Input => inputs.next().flatten(),
            _ if wrong.is_empty() => known::result(op, ty, &known),
            _ => None,
        };
        wrong.extend(known::reasons(op, result.as_ref()));
        found.extend(wrong.into_iter().map(|message| Reason {
            value: value.name.clone(),
            message,
        }));
        if let Op::Region { args, body, .. } = op {
            region(args, body, &known, found);
        }
        known.push(if matches!(value.op, Op::Predicated { .. }) {
            None
        } else {
            result
        });
    }
}

fn plain(op: &Op) -> &Op {
    match op {
        Op::Predicated { op, .. } => plain(op),
        _ => op,
    }
}

/// A body's first input is the state or the item, which changes; the
/// others are captured values, known inside when they are outside.
fn region(args: &[ValueId], body: &Program, known: &Known, found: &mut Vec<Reason>) {
    let inputs: Vec<Option<Array>> = args
        .iter()
        .enumerate()
        .map(|(i, a)| if i == 0 { None } else { known[a.0].clone() })
        .collect();
    match check(body.clone()) {
        Ok(body) => values(&body, &inputs, found),
        Err(e) => found.push(Reason::whole(e.0)),
    }
}

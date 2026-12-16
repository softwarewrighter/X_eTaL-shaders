//! The same program in f32 and i32. Nothing is refused here: what does
//! not fit was found before.

use xetal_gpu_xir::ir::{CastOp, Const, Op, Program, Scalar, Shape, Ty, Value};

pub(crate) fn program(wide: &Program) -> Program {
    Program {
        values: wide.values.iter().map(value).collect(),
        outputs: wide.outputs.clone(),
    }
}

fn value(wide: &Value) -> Value {
    Value {
        name: wide.name.clone(),
        ty: ty(wide),
        op: op(&wide.op),
    }
}

/// The type a value declares; a constant must declare one.
fn ty(wide: &Value) -> Option<Ty> {
    if matches!(wide.op, Op::Guard { .. }) {
        return Some(Ty {
            scalar: Scalar::Bool,
            shape: Shape::scalar(),
        });
    }
    wide.ty.as_ref().map(|t| Ty {
        scalar: scalar(t.scalar),
        shape: t.shape.clone(),
    })
}

fn op(wide: &Op) -> Op {
    match wide {
        // Any check left is known to pass, and a passing one is "false".
        Op::Guard { .. } => Op::Const(Const::Bool(vec![false])),
        Op::Cast { op, arg } => Op::Cast {
            op: CastOp { to: scalar(op.to) },
            arg: *arg,
        },
        Op::Predicated { cond, op: inner } => Op::Predicated {
            cond: *cond,
            op: Box::new(op(inner)),
        },
        Op::Region { kind, args, body } => Op::Region {
            kind: *kind,
            args: args.clone(),
            body: Box::new(program(body)),
        },
        other => other.clone(),
    }
}

fn scalar(wide: Scalar) -> Scalar {
    match wide {
        Scalar::F64 => Scalar::F32,
        Scalar::I64 => Scalar::I32,
        other => other,
    }
}

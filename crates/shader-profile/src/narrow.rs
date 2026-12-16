//! The same program in f32 and i32. Nothing is refused here: what does
//! not fit was found before.

use xetal_gpu_xir::ir::{CastOp, Op, Program, Scalar, Ty, Value};

pub(crate) fn program(wide: &Program) -> Program {
    Program {
        values: wide.values.iter().map(value).collect(),
        outputs: wide.outputs.clone(),
    }
}

fn value(wide: &Value) -> Value {
    Value {
        name: wide.name.clone(),
        ty: wide.ty.as_ref().map(|t| Ty {
            scalar: scalar(t.scalar),
            shape: t.shape.clone(),
        }),
        op: op(&wide.op),
    }
}

fn op(wide: &Op) -> Op {
    match wide {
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

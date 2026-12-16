//! Written numbers.

use xetal_gpu_xir::ir::Const;

use crate::Expr;

/// Item `i` of a constant, a Float as the shortest text that gives its
/// f32.
pub fn literal(items: &Const, i: usize) -> Expr {
    Expr::number(match items {
        Const::Float(v) => format!("{:?}", v[i] as f32),
        Const::Int(v) => v[i].to_string(),
        Const::Bool(v) => v[i].to_string(),
    })
}

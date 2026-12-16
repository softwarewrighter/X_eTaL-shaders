//! What a value may be: the operations, shapes and written numbers a
//! shader has.

use xetal_gpu_xir::ir::{Const, Op, RegionKind, Ty};

/// The most items WGSL promises an array's constructor takes (its
/// section 2.4, Limits).
const MOST: usize = 2047;

pub(crate) fn reasons(op: &Op, ty: &Ty) -> Vec<String> {
    shape(ty).into_iter().chain(kind(op)).collect()
}

fn shape(ty: &Ty) -> Option<String> {
    match ty.shape.len() {
        0 => Some(format!(
            "an empty array (its shape is {}): a shader has none",
            ty.shape
        )),
        n if n > MOST => Some(format!(
            "an array of {n} items (its shape is {}): a shader's hold at most {MOST}",
            ty.shape
        )),
        _ => None,
    }
}

fn kind(op: &Op) -> Option<String> {
    match op {
        Op::TopK { .. } => Some("the mask of the k largest is not in the shader profile".to_string()),
        Op::Region {
            kind: RegionKind::RepeatDynamic,
            ..
        } => Some("`p_ower` needs a count known while compiling; this one is known only when the shader runs".to_string()),
        Op::Const(Const::Float(items)) => items.iter().find_map(|x| float(*x)),
        Op::Const(Const::Int(items)) => items.iter().find_map(|x| int(*x)),
        _ => None,
    }
}

fn float(x: f64) -> Option<String> {
    let single = x as f32;
    if !single.is_finite() {
        Some(format!(
            "the number {x:?} is too large for a shader's f32 (at most 3.4028235e38)"
        ))
    } else if x != 0.0 && single.abs() < f32::MIN_POSITIVE {
        Some(format!(
            "the number {x:?} is too close to 0 for a shader's f32 (at least 1.1754944e-38)"
        ))
    } else {
        None
    }
}

pub(crate) fn int(x: i64) -> Option<String> {
    let fits = i32::try_from(x).is_ok();
    (!fits).then(|| format!("the Int {x} does not fit a shader's i32 (-2147483648 to 2147483647)"))
}

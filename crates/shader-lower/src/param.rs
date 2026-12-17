//! A function's parameters: what the interface says of each.

use std::collections::HashSet;

use xetal_gpu_xir::ir::{Scalar, Shape, Ty};

use crate::LowerError;

/// A parameter's name, scalar type and shape (no axes: one value). The
/// name is the caller's, for reading the program; the function's own
/// parameter names do not matter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub ty: Ty,
}

impl Param {
    pub fn new(name: &str, scalar: Scalar, shape: &[usize]) -> Param {
        Param {
            name: name.to_string(),
            ty: Ty {
                scalar,
                shape: Shape(shape.to_vec()),
            },
        }
    }

    /// A Float parameter.
    pub fn float(name: &str, shape: &[usize]) -> Param {
        Param::new(name, Scalar::F64, shape)
    }
}

/// At least one, each with a plain name of its own and no empty axis.
pub(crate) fn check(params: &[Param]) -> Result<(), LowerError> {
    if params.is_empty() {
        return Err(LowerError::request(
            "no parameters: a shader function takes at least one",
        ));
    }
    let mut seen = HashSet::new();
    for Param { name, ty } in params {
        if !is_plain(name) {
            return Err(LowerError::request(format!(
                "`{name}` is not a parameter name: letters, digits and _, a letter first"
            )));
        }
        if !seen.insert(name) {
            return Err(LowerError::request(format!(
                "the parameter `{name}` is given twice"
            )));
        }
        if ty.shape.0.contains(&0) {
            return Err(LowerError::request(format!(
                "the parameter `{name}` is empty: its shape is {}",
                ty.shape
            )));
        }
    }
    Ok(())
}

/// Letters, digits and underscores, a letter first.
pub(crate) fn is_plain(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

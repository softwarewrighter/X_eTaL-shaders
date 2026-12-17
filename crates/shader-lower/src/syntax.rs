//! Parameters as they are written on a command line.

use crate::param::check;
use crate::{LowerError, Param, Scalar};

const EXAMPLE: &str = "write name:shape, as n:3 (a vector), m:4x4 (a matrix), t: (one Float), i:int, i:int:3 or b:bool";

/// `n:3 m:4x4 t: i:int b:bool`, one or more parameters in order.
pub fn parameters(text: &str) -> Result<Vec<Param>, LowerError> {
    let params = text
        .split_whitespace()
        .map(parameter)
        .collect::<Result<Vec<Param>, LowerError>>()?;
    check(&params)?;
    Ok(params)
}

fn parameter(text: &str) -> Result<Param, LowerError> {
    let wrong = || LowerError::request(format!("`{text}` is not a parameter: {EXAMPLE}"));
    let (name, ty) = text.split_once(':').ok_or_else(wrong)?;
    let (kind, shape) = match ty.split_once(':') {
        Some((kind, shape)) if !shape.is_empty() => (kind, shape),
        Some(_) => return Err(wrong()),
        None if ty.starts_with(|c: char| c.is_ascii_digit()) => ("float", ty),
        None => (ty, ""),
    };
    let scalar = match kind {
        "float" | "" => Scalar::F64,
        "int" => Scalar::I64,
        "bool" => Scalar::Bool,
        _ => return Err(wrong()),
    };
    let axes = if shape.is_empty() {
        Vec::new()
    } else {
        shape.split('x').collect()
    };
    let shape = axes
        .iter()
        .map(|a| a.parse::<u16>().map(usize::from))
        .collect::<Result<Vec<usize>, _>>();
    Ok(Param::new(name, scalar, &shape.map_err(|_| wrong())?))
}

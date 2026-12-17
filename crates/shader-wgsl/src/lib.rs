//! A program of the shader profile as one readable WGSL function.
//!
//! The input is what `shader_profile::check` gives. Each XIR value that
//! is used several times, or is long, becomes a `let`; the others are
//! written where they are used. Operations that only move items (a
//! join, a take, a selection) are followed to where each item comes
//! from, so they become swizzles and constructors, not arrays.

mod emitter;
mod fold;
mod helpers;
mod map;
mod origin;
mod render;

use std::collections::BTreeMap;
use std::fmt;

use xetal_gpu_xir::Checked;
use xetal_gpu_xir::ir::{Op, Program, Scalar};

/// A WGSL function and the small functions it calls, by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// Its name in the shader.
    pub name: String,
    pub text: String,
    pub helpers: BTreeMap<String, String>,
    /// Each value that has text of its own, in order: its place in the
    /// program and the text. The others are part of another's, or unused.
    pub written: Vec<(usize, String)>,
}

/// The function, then what it calls.
impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)?;
        self.helpers
            .values()
            .try_for_each(|helper| write!(f, "\n{helper}"))
    }
}

/// What this emitter has no WGSL for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmitError(pub String);

impl fmt::Display for EmitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for EmitError {}

/// The program as a function named after X_eTaL's `name`, without the
/// underscore that marks a function there: `l_ambert` is `lambert`.
pub fn function(name: &str, program: &Checked) -> Result<Function, EmitError> {
    let plain = match name.split_once('_') {
        Some((first, rest)) if first.len() == 1 && !rest.is_empty() => format!("{first}{rest}"),
        _ => name.to_string(),
    };
    in_profile(&program.program)?;
    emitter::Emitter::new(program).function(&plain)
}

/// Unused values are left out of the text, so what must never be left
/// out is looked for first: a check, or a number not yet f32 or i32.
fn in_profile(program: &Program) -> Result<(), EmitError> {
    for value in &program.values {
        let wide = value
            .ty
            .as_ref()
            .is_some_and(|t| matches!(t.scalar, Scalar::F64 | Scalar::I64));
        if wide {
            return Err(EmitError(format!(
                "%{}: a 64-bit number: the program has not been through the shader profile",
                value.name
            )));
        }
        check_in(&value.op).map_err(|why| EmitError(format!("%{}: {why}", value.name)))?;
    }
    Ok(())
}

fn check_in(op: &Op) -> Result<(), &'static str> {
    match op {
        Op::Guard { .. } => Err("a check is left in the program: it is not in the shader profile"),
        Op::Predicated { op, .. } => check_in(op),
        _ => Ok(()),
    }
}

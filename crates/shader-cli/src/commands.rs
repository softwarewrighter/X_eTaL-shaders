//! check, compile and inspect.

use std::path::Path;

use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::Outcome;
use crate::asked::Failed;
use crate::cli::{Command, Function};
use crate::table;

pub(crate) fn run(command: &Command) -> Result<Outcome, Failed> {
    let stdout = match command {
        Command::Check(function) => check(function)?,
        Command::Compile {
            function,
            target,
            out,
        } => compile(function, target, out.as_deref())?,
        Command::Inspect { function, ir } => inspect(function, *ir)?,
    };
    Ok(Outcome {
        stdout,
        ..Outcome::default()
    })
}

fn check(asked: &Function) -> Result<String, Failed> {
    let yet = match shader_wgsl::function(&asked.function, &asked.program()?) {
        Ok(_) => String::new(),
        Err(e) => format!("; no WGSL for it yet: {e}"),
    };
    Ok(asked.says(format!("in the shader profile{yet}\n")))
}

fn compile(asked: &Function, target: &str, out: Option<&Path>) -> Result<String, Failed> {
    if target != "wgsl" {
        return Err(Failed::command(format!(
            "no target `{target}`: wgsl is the only one so far"
        )));
    }
    let function = shader_wgsl::function(&asked.function, &asked.program()?);
    let text = function
        .map_err(|e| Failed::program(asked.says(e)))?
        .to_string();
    valid(&text).map_err(|e| {
        Failed::program(asked.says(format!("a fault in xetal-shader: {e}\n{text}")))
    })?;
    let Some(out) = out else { return Ok(text) };
    let cannot = |e| Failed::command(format!("cannot write {}: {e}", out.display()));
    std::fs::write(out, &text).map_err(cannot)?;
    Ok(format!("{}\n", out.display()))
}

/// Nothing is given out that Naga refuses (docs/plan.md, S5).
fn valid(wgsl: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl))?;
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    let checked = validator.validate(&module);
    checked.map(|_| ()).map_err(|e| e.emit_to_string(wgsl))
}

/// A function without WGSL yet is still shown, and then refused.
fn inspect(asked: &Function, ir: bool) -> Result<String, Failed> {
    let program = asked.program()?;
    let wgsl = shader_wgsl::function(&asked.function, &program);
    let shown = match ir {
        true => table::values(&program, wgsl.as_ref().ok()),
        false => table::types(&program),
    };
    match wgsl {
        Ok(_) => Ok(shown),
        Err(e) => Err(Failed {
            so_far: shown,
            ..Failed::program(asked.says(e))
        }),
    }
}

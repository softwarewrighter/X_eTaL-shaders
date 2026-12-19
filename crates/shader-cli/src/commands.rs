//! check, compile and inspect.

use std::path::Path;

use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::Outcome;
use crate::asked::Failed;
use crate::cli::{Command, Function};
use crate::module::write;
use crate::table;

pub(crate) fn run(command: &Command) -> Result<Outcome, Failed> {
    let stdout = match command {
        Command::Check(named) => check(&named.into())?,
        Command::Compile {
            function,
            interface: Some(interface),
            fragment,
            vertex,
            target,
            out,
        } => {
            let stages = (fragment.as_deref(), vertex.as_deref());
            crate::module::module(function, interface, stages, target, out.as_deref())?
        }
        Command::Compile {
            function,
            target,
            out,
            fragment,
            vertex,
            ..
        } => {
            if fragment.is_some() || vertex.is_some() {
                return Err(Failed::command(
                    "--fragment and --vertex go with --interface NAME",
                ));
            }
            compile(function, target, out.as_deref())?
        }
        Command::Inspect { function, ir } => inspect(&function.into(), *ir)?,
    };
    Ok(Outcome {
        stdout,
        ..Outcome::default()
    })
}

fn check(asked: &Function) -> Result<String, Failed> {
    let yet = match shader_wgsl::function(asked.name()?, &asked.program()?) {
        Ok(_) => String::new(),
        Err(e) => format!("; no WGSL for it yet: {e}"),
    };
    Ok(asked.says(format!("in the shader profile{yet}\n")))
}

pub(crate) fn wgsl_only(target: &str) -> Result<(), Failed> {
    match target {
        "wgsl" => Ok(()),
        _ => Err(Failed::command(format!(
            "no target `{target}`: wgsl is the only one so far"
        ))),
    }
}

fn compile(asked: &Function, target: &str, out: Option<&Path>) -> Result<String, Failed> {
    wgsl_only(target)?;
    let function = shader_wgsl::function(asked.name()?, &asked.program()?);
    let text = function
        .map_err(|e| Failed::program(asked.says(e)))?
        .to_string();
    valid(asked, &text)?;
    let Some(out) = out else { return Ok(text) };
    write(out, &text)?;
    Ok(format!("{}\n", out.display()))
}

/// Nothing is given out that Naga refuses (docs/plan.md, S5).
pub(crate) fn valid(asked: &Function, wgsl: &str) -> Result<(), Failed> {
    let parsed = naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl));
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    let checked = parsed.and_then(|module| {
        validator
            .validate(&module)
            .map(|_| ())
            .map_err(|e| e.emit_to_string(wgsl))
    });
    checked
        .map_err(|e| Failed::program(asked.says(format!("a fault in xetal-shader: {e}\n{wgsl}"))))
}

/// A function without WGSL yet is still shown, and then refused.
fn inspect(asked: &Function, ir: bool) -> Result<String, Failed> {
    let program = asked.program()?;
    let wgsl = shader_wgsl::function(asked.name()?, &program);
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

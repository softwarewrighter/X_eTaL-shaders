//! compile --interface: a whole module and its artifacts.

use std::path::Path;

use shader_module::Source;

use crate::asked::Failed;
use crate::cli::Function;
use crate::commands::{valid, wgsl_only};

/// A whole module for an interface: printed, or its three files written
/// into the directory `out`.
pub(crate) fn module(
    asked: &Function,
    interface: &str,
    (fragment, vertex): (Option<&str>, Option<&str>),
    target: &str,
    out: Option<&Path>,
) -> Result<String, Failed> {
    wgsl_only(target)?;
    if asked.function.is_some() || asked.params.is_some() {
        return Err(Failed::command(
            "with --interface, the function is --fragment NAME, and its parameters are the interface's",
        ));
    }
    if vertex.is_some() {
        return Err(Failed::command(
            "--vertex: not yet: a vertex function gives a position and values together, a tuple, which X_eTaL-gpu does not lower yet (ask GP2); without it the interface's vertex stage is used",
        ));
    }
    let interface =
        shader_interface::load(interface).map_err(|e| Failed::command(e.to_string()))?;
    let fragment =
        fragment.ok_or_else(|| Failed::command("which function? give --fragment NAME"))?;
    let asked = Function {
        function: Some(fragment.to_string()),
        ..asked.clone()
    };
    let params: Vec<_> = interface
        .varying
        .iter()
        .map(|s| s.ty.param(&s.name))
        .collect();
    let program = asked.program_for(&params)?;
    let file = asked.file.display().to_string();
    let source = Source {
        file: &file,
        function: fragment,
    };
    let made = shader_module::fragment(&interface, source, &program)
        .map_err(|e| Failed::program(asked.says(e)))?;
    valid(&asked, &made.wgsl)?;
    match out {
        Some(dir) => files(dir, &made),
        None => Ok(made.wgsl),
    }
}

/// NAME.wgsl, NAME.interface.json and NAME.map.json in `dir`; their paths.
fn files(dir: &Path, made: &shader_module::Module) -> Result<String, Failed> {
    let mut written = String::new();
    let files = [
        ("wgsl", &made.wgsl),
        ("interface.json", &made.interface_json),
        ("map.json", &made.map_json),
    ];
    for (ending, text) in files {
        let path = dir.join(format!("{}.{ending}", made.name));
        write(&path, text)?;
        written += &format!("{}\n", path.display());
    }
    Ok(written)
}

pub(crate) fn write(path: &Path, text: &str) -> Result<(), Failed> {
    let cannot = |e| Failed::command(format!("cannot write {}: {e}", path.display()));
    std::fs::write(path, text).map_err(cannot)
}

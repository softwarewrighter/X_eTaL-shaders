//! A whole WGSL module: the entry points an interface asks for, around
//! a function compiled from X_eTaL, and the artifacts that describe it
//! (docs/plan.md S9). Structures and attributes are written here; the
//! X_eTaL function never sees them. Only what XIR does not model is
//! written here (S4).

mod artifacts;
mod entry;

use std::fmt;

use shader_interface::Interface;
use xetal_gpu_xir::Checked;

/// The module and its two descriptions, each text ending in a newline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    /// The name its files take: NAME.wgsl, NAME.interface.json,
    /// NAME.map.json.
    pub name: String,
    pub wgsl: String,
    pub interface_json: String,
    pub map_json: String,
}

/// Why there is no module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleError(pub String);

impl fmt::Display for ModuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ModuleError {}

/// Where a function came from, as the artifacts record it.
#[derive(Debug, Clone, Copy)]
pub struct Source<'a> {
    /// The file as it was given.
    pub file: &'a str,
    /// The X_eTaL function, as l_ambert.
    pub function: &'a str,
}

/// The module whose fragment stage is `program`, compiled for the
/// interface's values between the stages, and whose vertex stage is
/// the interface's default.
pub fn fragment(
    interface: &Interface,
    source: Source,
    program: &Checked,
) -> Result<Module, ModuleError> {
    let wanted = interface.fragment_out.ty.name();
    let given = wgsl_text::Type::of(program.ty(program.program.outputs[0])).name();
    if given != wanted {
        return Err(ModuleError(format!(
            "{} wants a fragment function that gives {wanted}, and this one gives {given}",
            interface.name
        )));
    }
    let function =
        shader_wgsl::function(source.function, program).map_err(|e| ModuleError(e.to_string()))?;
    entry::not_taken(interface, &function)?;
    let entries = entry::points(interface, &function.name);
    let header = format!(
        "// {} (version {}), written by xetal-shader from {}, function {}.\n",
        interface.name, interface.version, source.file, source.function
    );
    let wgsl = format!("{header}\n{entries}\n{function}");
    let first = wgsl.lines().count() - function.to_string().lines().count() + 1;
    Ok(Module {
        name: function.name.clone(),
        interface_json: artifacts::interface(interface, source),
        map_json: artifacts::map(&wgsl, first, interface, source),
        wgsl,
    })
}

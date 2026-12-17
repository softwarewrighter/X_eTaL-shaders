//! The call to X_eTaL-gpu's lowering.

use std::path::Path;

use xetal_gpu_lower::lower_function_regions;
use xetal_gpu_xir::ir::Ty;
use xetal_gpu_xir::{Checked, check};

use crate::{LowerError, Param, function, param, source};

/// The alias the function's library is imported under.
const ALIAS: &str = "shader:";

/// `function` of the library `file`, for arguments of the types
/// `params`, as a checked XIR program with one input a parameter, in
/// order, and one output. Branches and counted loops are kept as
/// structured regions. An error names the file and the function.
pub fn lower(file: &Path, function: &str, params: &[Param]) -> Result<Checked, LowerError> {
    let name = function::exported(function)?;
    param::check(params)?;
    let import = function::import(file, ALIAS)?;
    let types: Vec<(String, Ty)> = params
        .iter()
        .map(|p| (p.name.clone(), p.ty.clone()))
        .collect();
    let refused = |e: xetal_gpu_xir::Error| {
        LowerError::program(format!(
            "{}: {name}: {}",
            file.display(),
            e.0.replace(ALIAS, "")
        ))
    };
    let checked = source::check(&import, &format!("{ALIAS}{name}"), params);
    checked.map_err(|e| refused(xetal_gpu_xir::Error(e)))?;
    // The function by its bare name: it is given the parameters one
    // after another, however many it takes.
    let lowered = lower_function_regions(
        &format!("{ALIAS}{name}"),
        &types,
        Path::new("."),
        &import,
        true,
    )
    .map_err(refused)?;
    check(lowered.program).map_err(refused)
}

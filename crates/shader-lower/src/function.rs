//! Which function: a library file and a name it exports.

use std::path::Path;

use crate::LowerError;
use crate::param::is_plain;

/// `name` as the library exports it: `l_ambert`, or `l:l_ambert` as its
/// definition writes it. It becomes part of a program's text, so it is
/// checked first.
pub(crate) fn exported(name: &str) -> Result<&str, LowerError> {
    let plain = name.strip_prefix("l:").unwrap_or(name);
    if is_plain(plain) {
        return Ok(plain);
    }
    Err(LowerError::request(format!(
        "`{name}` is not a function name: give one a library exports, as l_ambert or l:l_ambert"
    )))
}

/// The line importing the library `file` as `alias`. An import whose
/// text ends in .xtl is a path, so the file may be anywhere; its own
/// imports are found beside it, then on XETAL_PATH.
pub(crate) fn import(file: &Path, alias: &str) -> Result<String, LowerError> {
    let shown = file.display();
    if file.extension().is_none_or(|e| e != "xtl") {
        return Err(LowerError::request(format!(
            "{shown} is not an X_eTaL library (.xtl)"
        )));
    }
    let full = file
        .canonicalize()
        .map_err(|e| LowerError::request(format!("cannot read {shown}: {e}")))?;
    match full.to_str() {
        Some(path) if !path.contains(['"', '\\', '\n']) => {
            Ok(format!("\"{alias}\" u_se< \"{path}\""))
        }
        _ => Err(LowerError::request(format!(
            "{shown}: its full path has a character an X_eTaL import cannot hold"
        ))),
    }
}

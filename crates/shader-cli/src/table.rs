//! What `inspect` prints.

use shader_profile::Checked;
use shader_wgsl::Function;
use xetal_gpu_xir::ir::{Op, ValueId};
use xetal_gpu_xir::text::print;

/// The widest a value's operation is before its WGSL starts a new line.
const WIDE: usize = 44;

/// The parameters and the result, and how many values are between.
pub(crate) fn types(program: &Checked) -> String {
    let values = &program.program.values;
    let mut out = String::new();
    for (i, value) in values.iter().enumerate().filter(|(_, v)| v.op == Op::Input) {
        out += &format!("{}: {}\n", value.name, program.ty(ValueId(i)));
    }
    let result = program.ty(program.program.outputs[0]);
    let steps = values
        .iter()
        .filter(|v| !matches!(v.op, Op::Input | Op::Const(_)))
        .count();
    out + &format!(
        "gives {result}, in {steps} operation{}\n",
        if steps == 1 { "" } else { "s" }
    )
}

/// Each value's operation beside the WGSL it became; nothing beside one
/// that is part of another's, or unused.
pub(crate) fn values(program: &Checked, wgsl: Option<&Function>) -> String {
    let printed = print(&program.program);
    let mut out = String::new();
    for (i, line) in printed.lines().enumerate() {
        let line = readable(line);
        let written = wgsl.and_then(|f| f.written.iter().find(|w| w.0 == i));
        out += &match written {
            Some((_, text)) if line.chars().count() > WIDE => {
                format!("{line}\n{:WIDE$}  {text}\n", "")
            }
            Some((_, text)) => format!("{line:WIDE$}  {text}\n"),
            None => format!("{line}\n"),
        };
    }
    out
}

/// XIR keeps an operation inside another, and text, in hexadecimal.
fn readable(line: &str) -> String {
    let Some((before, last)) = line.rsplit_once(' ') else {
        return line.to_string();
    };
    match last.strip_prefix('x').and_then(decoded) {
        Some(text) if before.contains(" = predicated ") => {
            format!(
                "{}: {}",
                before.replace(" = predicated ", " = when "),
                readable(&text)
            )
        }
        Some(text) => format!(
            "{before} {{ {} }}",
            text.lines().map(readable).collect::<Vec<_>>().join("; ")
        ),
        None => line.to_string(),
    }
}

fn decoded(hex: &str) -> Option<String> {
    let digits: Option<Vec<u32>> = hex.chars().map(|c| c.to_digit(16)).collect();
    let digits = digits.filter(|d| !d.is_empty() && d.len() % 2 == 0)?;
    let bytes = digits
        .chunks(2)
        .filter_map(|pair| u8::try_from(pair[0] * 16 + pair[1]).ok())
        .collect();
    String::from_utf8(bytes).ok()
}

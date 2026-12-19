//! The structures and entry points, as X_eTaL-graphics writes them.

use shader_interface::{Interface, Slot};
use shader_wgsl::Function;

const VERTEX_IN: &str = "VertexIn";
const VERTEX_OUT: &str = "VertexOut";

/// A compiled function may not take a name the entry points use.
pub(crate) fn not_taken(
    interface: &Interface,
    function: &Function,
) -> Result<(), crate::ModuleError> {
    let taken = [
        VERTEX_IN,
        VERTEX_OUT,
        &interface.vertex_entry,
        &interface.fragment_entry,
    ];
    let names = std::iter::once(&function.name).chain(function.helpers.keys());
    match names.into_iter().find(|n| taken.contains(&n.as_str())) {
        Some(name) => Err(crate::ModuleError(format!(
            "the function would be named `{name}` in the shader, which {} uses: rename it",
            interface.name
        ))),
        None => Ok(()),
    }
}

/// The two structures and the two entry points, the fragment's calling
/// `function` with each value between the stages, in order.
pub(crate) fn points(interface: &Interface, function: &str) -> String {
    let fields = |slots: &[Slot]| -> String {
        let field = |s: &Slot| {
            let flat = if s.ty.scalar == "i32" {
                " @interpolate(flat)"
            } else {
                ""
            };
            format!(
                "    @location({}){flat} {}: {},\n",
                s.location,
                s.name,
                s.ty.name()
            )
        };
        slots.iter().map(field).collect()
    };
    let position = interface
        .vertex_in
        .iter()
        .find(|s| s.name == interface.position);
    let at = format!("v.{}", interface.position);
    let clip = match position.map_or(4, |p| p.ty.len) {
        2 => format!("vec4<f32>({at}, 0.0, 1.0)"),
        3 => format!("vec4<f32>({at}, 1.0)"),
        _ => at,
    };
    let copies: String = interface
        .varying
        .iter()
        .map(|s| format!("    out.{0} = v.{0};\n", s.name))
        .collect();
    let args: Vec<String> = interface
        .varying
        .iter()
        .map(|s| format!("v.{}", s.name))
        .collect();
    format!(
        "struct {VERTEX_IN} {{\n{}}};\n\nstruct {VERTEX_OUT} {{\n    @builtin(position) position: vec4<f32>,\n{}}};\n\n\
         @vertex\nfn {}(v: {VERTEX_IN}) -> {VERTEX_OUT} {{\n    var out: {VERTEX_OUT};\n    out.position = {clip};\n{copies}    return out;\n}}\n\n\
         @fragment\nfn {}(v: {VERTEX_OUT}) -> @location({}) {} {{\n    return {function}({});\n}}\n",
        fields(&interface.vertex_in),
        fields(&interface.varying),
        interface.vertex_entry,
        interface.fragment_entry,
        interface.fragment_out.location,
        interface.fragment_out.ty.name(),
        args.join(", "),
    )
}

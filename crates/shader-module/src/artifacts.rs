//! NAME.interface.json and NAME.map.json: versioned schemas
//! (interfaces/README.md). Keys come out sorted, so the same module
//! gives the same bytes.

use serde_json::{Value, json};
use shader_interface::{Interface, Slot};

use crate::Source;

pub const INTERFACE_SCHEMA: &str = "xetal-shader-interface/1";
pub const MAP_SCHEMA: &str = "xetal-shader-map/1";

fn slots(slots: &[Slot]) -> Vec<Value> {
    let slot = |s: &Slot| json!({"name": s.name, "location": s.location, "type": s.ty.name()});
    slots.iter().map(slot).collect()
}

/// What a renderer needs to make a pipeline for the module.
pub(crate) fn interface(interface: &Interface, source: Source) -> String {
    let mut position =
        vec![json!({"name": "position", "builtin": "position", "type": "vec4<f32>"})];
    position.extend(slots(&interface.varying));
    let mut offset = 0;
    let attribute = |s: &Slot| {
        let kind = if s.ty.scalar == "i32" {
            "sint32"
        } else {
            "float32"
        };
        let format = match s.ty.len {
            1 => kind.to_string(),
            n => format!("{kind}x{n}"),
        };
        let at = offset;
        offset += 4 * s.ty.len;
        json!({"location": s.location, "format": format, "offset": at})
    };
    let attributes: Vec<Value> = interface.vertex_in.iter().map(attribute).collect();
    let out = &interface.fragment_out;
    let document = json!({
        "schema": INTERFACE_SCHEMA,
        "interface": {"name": interface.name, "version": interface.version},
        "source": {"file": source.file, "function": source.function},
        "entryPoints": [
            {"stage": "vertex", "name": interface.vertex_entry, "inputs": slots(&interface.vertex_in), "outputs": position},
            {"stage": "fragment", "name": interface.fragment_entry, "inputs": slots(&interface.varying),
             "outputs": [{"location": out.location, "type": out.ty.name()}]},
        ],
        "vertexBuffers": [{"arrayStride": offset, "stepMode": "vertex", "attributes": attributes}],
        "bindings": [],
        "features": [],
    });
    pretty(&document)
}

/// Which X_eTaL each line of the WGSL came from: the entry points from
/// the interface, the rest from the function (finer with ask GP6).
pub(crate) fn map(wgsl: &str, first: usize, interface: &Interface, source: Source) -> String {
    let last = wgsl.lines().count();
    let document = json!({
        "schema": MAP_SCHEMA,
        "wgsl": format!("{}.wgsl", source.function.replacen('_', "", 1)),
        "ranges": [
            {"lines": [1, first - 1], "from": {"interface": interface.name}},
            {"lines": [first, last], "from": {"file": source.file, "function": source.function}},
        ],
    });
    pretty(&document)
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_default() + "\n"
}

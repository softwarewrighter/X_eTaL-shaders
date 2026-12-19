//! The module made for flat-v1 against X_eTaL-graphics' triangle.wgsl,
//! through Naga's reflection of both: the same entry points, locations,
//! built-ins and types.

use std::path::{Path, PathBuf};

use naga::{Binding, Module as Naga, TypeInner};
use shader_interface::Interface;
use shader_module::{Module, Source, fragment};

fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

fn flat() -> Interface {
    shader_interface::load("flat-v1").expect("flat-v1")
}

fn module(file: &str, function: &str) -> Result<Module, String> {
    let interface = flat();
    let params: Vec<_> = interface
        .varying
        .iter()
        .map(|s| s.ty.param(&s.name))
        .collect();
    let lowered = shader_lower::lower(&root(file), function, &params).map_err(|e| e.to_string())?;
    let program = shader_profile::check(&lowered).map_err(|e| e.to_string())?;
    let source = Source { file, function };
    fragment(&interface, source, &program).map_err(|e| e.to_string())
}

fn parsed(wgsl: &str) -> Naga {
    let module =
        naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
    let flags = naga::valid::ValidationFlags::all();
    let mut validator = naga::valid::Validator::new(flags, naga::valid::Capabilities::empty());
    validator
        .validate(&module)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
    module
}

/// Each entry point: its stage, its name, and each value it takes or
/// gives, with its binding and type, structures opened.
fn reflected(module: &Naga) -> Vec<String> {
    let mut lines = Vec::new();
    let bindings = |side: &str,
                    ty: naga::Handle<naga::Type>,
                    binding: &Option<Binding>,
                    lines: &mut Vec<String>| {
        match (&module.types[ty].inner, binding) {
            (TypeInner::Struct { members, .. }, None) => {
                for m in members {
                    lines.push(format!(
                        "  {side} {:?} {:?}",
                        m.binding, module.types[m.ty].inner
                    ));
                }
            }
            (inner, binding) => lines.push(format!("  {side} {binding:?} {inner:?}")),
        }
    };
    for entry in &module.entry_points {
        lines.push(format!("{:?} {}", entry.stage, entry.name));
        for argument in &entry.function.arguments {
            bindings("in", argument.ty, &argument.binding, &mut lines);
        }
        if let Some(result) = &entry.function.result {
            bindings("out", result.ty, &result.binding, &mut lines);
        }
    }
    lines
}

#[test]
fn the_triangle_has_the_entry_points_of_x_etal_graphics() {
    let made = module("examples/triangle/Triangle.xtl", "c_olor").expect("the module");
    let theirs = std::fs::read_to_string(root("work/graphics/shaders/wgsl/triangle.wgsl"))
        .expect("triangle.wgsl");
    let (ours, theirs) = (reflected(&parsed(&made.wgsl)), reflected(&parsed(&theirs)));
    assert_eq!(ours, theirs);
    assert!(ours.len() == 9 && ours[0] == "Vertex vs_main", "{ours:#?}");
    assert_eq!(made.name, "color");
}

#[test]
fn the_artifacts_describe_the_module() {
    let made = module("examples/triangle/Triangle.xtl", "g_ray").expect("the module");
    let interface: serde_json::Value = serde_json::from_str(&made.interface_json).expect("JSON");
    assert_eq!(interface["schema"], "xetal-shader-interface/1");
    assert_eq!(interface["vertexBuffers"][0]["arrayStride"], 20);
    assert_eq!(
        interface["vertexBuffers"][0]["attributes"][1]["format"],
        "float32x3"
    );
    assert_eq!(
        interface["entryPoints"][1]["outputs"][0]["type"],
        "vec4<f32>"
    );
    let map: serde_json::Value = serde_json::from_str(&made.map_json).expect("JSON");
    let [entries, function] = [&map["ranges"][0]["lines"], &map["ranges"][1]["lines"]];
    let lines: Vec<&str> = made.wgsl.lines().collect();
    let at = |n: &serde_json::Value| lines[n.as_u64().expect("a line") as usize - 1];
    assert!(
        at(&entries[1]).is_empty() && at(&function[0]).starts_with("fn gray("),
        "{map}"
    );
    assert_eq!(function[1].as_u64(), Some(lines.len() as u64));
    assert_eq!(module("examples/triangle/Triangle.xtl", "g_ray"), Ok(made));
}

#[test]
fn a_function_that_does_not_fit_is_refused() {
    let file = "examples/live/Live.xtl";
    let says = module(file, "u_nit").unwrap_err();
    assert_eq!(
        says,
        "flat-v1 wants a fragment function that gives vec4<f32>, and this one gives vec3<f32>"
    );
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("taken");
    std::fs::create_dir_all(&dir).expect("a directory");
    let taken = dir.join("Taken.xtl");
    std::fs::write(&taken, "l:V_ertexIn := { c -> c c_at 1.0 }\n").expect("a file");
    let says = module(taken.to_str().expect("a path"), "V_ertexIn").unwrap_err();
    assert_eq!(
        says,
        "the function would be named `VertexIn` in the shader, which flat-v1 uses: rename it"
    );
}

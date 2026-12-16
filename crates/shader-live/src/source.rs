//! The X_eTaL shown, and the WGSL around a color function.

/// The definitions of `names` in a library's text, in that order, each
/// with the comment above it (the tests' notes left out).
pub(crate) fn definitions(text: &str, names: &[&str]) -> String {
    let defines = |block: &str, name: &str| {
        block
            .lines()
            .any(|l| l.starts_with(&format!("l:{name} :=")))
    };
    let found = names
        .iter()
        .filter_map(|name| text.split("\n\n").find(|block| defines(block, name)));
    let without_notes = |block: &str| {
        let lines: Vec<&str> = block
            .lines()
            .filter(|l| !l.starts_with("## run:"))
            .collect();
        lines.join("\n")
    };
    let shown: Vec<String> = found.map(without_notes).collect();
    shown.join("\n\n") + "\n"
}

/// One triangle over the whole picture, and the color of each pixel:
/// the middle is 0 0 and the shorter side goes from -1 to 1.
pub(crate) fn entries(color: &str) -> String {
    format!(
        "
struct View {{
    size: vec2<f32>,
    time: f32,
}}

@group(0) @binding(0) var<uniform> the_view: View;

@vertex
fn vertex_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}}

@fragment
fn fragment_main(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    let size = the_view.size;
    let p = (2.0 * at.xy - size) / min(size.x, size.y) * vec2<f32>(1.0, -1.0);
    return vec4<f32>({color}(p, the_view.time), 1.0);
}}
"
    )
}

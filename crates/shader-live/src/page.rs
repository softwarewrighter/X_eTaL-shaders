//! The page: web/index.html with the shaders and the build written in.

use serde_json::json;

use crate::Demo;

/// The template with `@DEMOS@` and `@BUILD@` filled in. The shaders go
/// into a script element, so no `<` is left in them.
pub fn page(template: &str, demos: &[Demo], build: &str) -> String {
    let shaders: Vec<_> = demos
        .iter()
        .map(|d| json!({ "name": d.name, "xetal": d.xetal, "wgsl": d.wgsl, "module": d.module }))
        .collect();
    let shaders = json!(shaders).to_string().replace('<', "\\u003c");
    let build = build.replace('&', "&amp;").replace('<', "&lt;");
    template
        .replace("@BUILD@", &build)
        .replace("@DEMOS@", &shaders)
}

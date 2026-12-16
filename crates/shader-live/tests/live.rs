//! The page's shaders compile, and what goes into the page is whole.

use std::path::{Path, PathBuf};

use naga::ShaderStage;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use shader_live::{demos, page};

fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

#[test]
fn each_shader_is_a_valid_module_with_both_stages() {
    let all = demos(&root("examples/live/Live.xtl")).unwrap_or_else(|e| panic!("{e}"));
    for demo in &all {
        let module = naga::front::wgsl::parse_str(&demo.module)
            .unwrap_or_else(|e| panic!("{}: {}", demo.name, e.emit_to_string(&demo.module)));
        let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}: {e:?}", demo.name));
        let stages: Vec<ShaderStage> = module.entry_points.iter().map(|e| e.stage).collect();
        assert_eq!(
            stages,
            [ShaderStage::Vertex, ShaderStage::Fragment],
            "{}",
            demo.name
        );
        assert!(
            demo.xetal.contains("l:") && !demo.xetal.contains("## run:"),
            "{}",
            demo.xetal
        );
    }
}

#[test]
fn the_page_is_filled_in_and_links_here() {
    let all = demos(&root("examples/live/Live.xtl")).unwrap_or_else(|e| panic!("{e}"));
    let template = std::fs::read_to_string(root("web/index.html")).expect("the template");
    let text = page(&template, &all, "here 1234567 <now>");
    assert!(!text.contains("@DEMOS@") && !text.contains("@BUILD@"));
    assert!(text.contains("Build (here 1234567 &lt;now>)"));
    let footer = text.split("<footer>").nth(1).expect("a footer");
    assert!(footer.contains("https://github.com/softwarewrighter/X_eTaL-shaders\""));
    for demo in &all {
        assert!(text.contains(&format!("\"name\":\"{}\"", demo.name)));
    }
}

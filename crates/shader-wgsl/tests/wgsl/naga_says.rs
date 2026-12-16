//! Naga's parser and validator.

use naga::valid::{Capabilities, ValidationFlags, Validator};

pub fn valid(wgsl: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl))?;
    let mut validator = Validator::new(ValidationFlags::all(), Capabilities::empty());
    validator
        .validate(&module)
        .map(|_| ())
        .map_err(|e| e.emit_to_string(wgsl))
}

#[test]
fn naga_refuses_what_is_not_wgsl() {
    assert!(valid("fn f(x: f32) -> f32 { return x; }").is_ok());
    assert!(valid("fn f(x: f32) -> i32 { return x; }").is_err());
}

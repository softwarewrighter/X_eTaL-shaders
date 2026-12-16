//! What has no WGSL yet is refused by name, never left out.

use shader_lower::{Param, lower};
use shader_wgsl::function;
use xetal_gpu_xir::check;
use xetal_gpu_xir::text::parse;

use crate::cases::{PROBES, PROFILE, emitted, root};

#[test]
fn loops_are_refused_by_name() {
    let reason =
        |file: &str, name: &str, params: &str| emitted(&root(file), name, params).unwrap_err().0;
    assert!(
        reason(PROFILE, "l_oop", "x:").contains("a loop (`p_ower`) is not written as WGSL yet")
    );
    assert!(reason(PROBES, "m_arch", "o:3 d:3").contains("a loop (`p_ower`)"));
    assert!(reason(PROFILE, "e_achItem", "x:3").contains("`e_ach` is not written as WGSL yet"));
}

#[test]
fn a_check_never_disappears() {
    // nothing uses the check, so no text would ask for it
    let text = "%x = input f32 []\n%zero = const f32 [] 0.0\n%below = map lt %x %zero\n%check = guard %below x6e6f\noutput %x\n";
    let program = check(parse(text).expect("XIR")).expect("XIR types");
    let reason = function("c_hecked", &program).unwrap_err().0;
    assert!(
        reason.contains("a check is left in the program"),
        "{reason}"
    );
}

#[test]
fn a_program_that_skipped_the_profile_is_refused() {
    let lowered = lower(&root(PROBES), "f_ifth", &[Param::float("x", &[])]).expect("it lowers");
    let reason = function("f_ifth", &lowered).unwrap_err().0;
    assert!(reason.contains("a 64-bit number"), "{reason}");
}

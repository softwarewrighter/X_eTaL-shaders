//! What is refused, and that the reason says why.

use crate::common::{fixture, lowered};
use shader_lower::{Param, lower};

/// (function, parameters, part of the reason)
const REFUSED: &[(&str, &str, &str)] = &[
    ("b_oth", "p:2 c:3", "gives a tuple"),
    ("a_rc", "x:", "`a_tan` is outside the subset"),
    ("t_anH", "x:", "`t_anh` is outside the subset"),
    ("e_rrF", "x:", "`e_rf` is outside the subset"),
    ("c_eil", "x:", "`c_eiling` is outside the subset"),
    ("w_hich", "x:3", "Boolean positions"),
    ("t_int", "n:3 l:3", "gives a function"),
    ("t_int", "n:3 l:4 c:3", "shapes differ, [3] and [4]"),
    ("n_one", "x:", "n_one is not defined"),
];

#[test]
fn each_is_refused_with_its_reason() {
    for (function, params, part) in REFUSED {
        let reason = match lowered(function, params) {
            Ok(_) => panic!("{function}: lowered"),
            Err(e) => e.to_string(),
        };
        assert!(reason.contains(part), "{function}: {reason}");
        assert!(reason.contains(function), "no function name: {reason}");
    }
}

#[test]
fn a_function_is_named_as_its_library_exports_it() {
    let x = [Param::float("x", &[])];
    for name in ["", "u:f_ifth", "f_ifth x", "f_ifth\nl:q := 1", "\"", "l:"] {
        let e = lower(&fixture(), name, &x).unwrap_err().to_string();
        assert!(e.contains("function name"), "{name:?}: {e}");
    }
    assert_eq!(
        lower(&fixture(), "l:f_ifth", &x),
        lower(&fixture(), "f_ifth", &x)
    );
}

#[test]
fn parameters_are_checked_before_the_lowering() {
    let reason = |params: &[Param]| lower(&fixture(), "t_int", params).unwrap_err().to_string();
    assert!(reason(&[]).contains("no parameters"));
    let twice = [Param::float("n", &[3]), Param::float("n", &[3])];
    assert!(reason(&twice).contains("`n` is given twice"));
    assert!(reason(&[Param::float("a b", &[])]).contains("parameter name"));
    assert!(reason(&[Param::float("n", &[3, 0])]).contains("empty"));
}

#[test]
fn a_missing_or_unreadable_file_is_an_error() {
    let x = [Param::float("x", &[])];
    let missing = fixture().with_file_name("Nope.xtl");
    let e = lower(&missing, "f_ifth", &x).unwrap_err().to_string();
    assert!(e.contains("Nope.xtl"), "{e}");
    let directory = fixture().with_file_name("");
    assert!(lower(&directory, "f_ifth", &x).is_err());
    let rust = fixture().with_file_name("../lowering/main.rs");
    let e = lower(&rust, "f_ifth", &x).unwrap_err().to_string();
    assert!(e.contains(".xtl"), "{e}");
}

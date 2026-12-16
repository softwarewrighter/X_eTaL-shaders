//! Names, and that the same input gives the same text.

use crate::cases::{PROBES, PROFILE, emitted, root};
use crate::naga_says::valid;

#[test]
fn names_that_are_wgsls_are_changed() {
    let given = emitted(&root(PROBES), "t_int", "from:3 max:3 dot:3").expect("it emits");
    assert_eq!(given.name, "tint");
    let text = given.to_string();
    valid(&text).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        text.starts_with("fn tint(from_: vec3<f32>, max_: vec3<f32>, dot_: vec3<f32>)"),
        "{text}"
    );
}

#[test]
fn a_parameter_named_as_the_function_or_a_helper() {
    let text = emitted(&root(PROBES), "f_ifth", "fifth:")
        .expect("it emits")
        .to_string();
    valid(&text).unwrap_or_else(|e| panic!("{e}"));
    let text = emitted(&root(PROBES), "f_ifth", "pow5:")
        .expect("it emits")
        .to_string();
    valid(&text).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn other_shapes_are_valid_too() {
    for (name, params) in [
        ("a_rithmetic", "x:4x4 y:"),
        ("a_rithmetic", "x:2x2 y:2x2"),
        ("a_rithmetic", "x:7 y:"),
        ("e_xtremes", "x:3x3 y:3x3"),
        ("c_omparisons", "x:5"),
        ("b_oolean", "b:bool x:2x3"),
        ("f_loored", "x:2x2"),
        ("f_old", "x:40"),
        ("f_old", "x:3x3"),
        ("t_ransposed", "m:3x3"),
        ("r_owIsFirst", "m:4x4"),
        ("m_atrixPoint", "m:3x4 p:4"),
        ("m_atrixMatrix", "a:2x3 b:3x2"),
        ("r_unTimePosition", "x:6 i:"),
        ("r_unTimePosition", "x:3x3 i:"),
        ("r_unTimePosition", "x:4x2 i:2"),
        ("w_holePower", "x:5"),
        ("t_abled", "a:3 b:3"),
    ] {
        let text = emitted(&root(PROFILE), name, params)
            .unwrap_or_else(|e| panic!("{name}: {e}"))
            .to_string();
        valid(&text).unwrap_or_else(|e| panic!("{name} {params}: {e}\n{text}"));
        assert_eq!(
            text,
            emitted(&root(PROFILE), name, params)
                .expect("it emits")
                .to_string()
        );
    }
}

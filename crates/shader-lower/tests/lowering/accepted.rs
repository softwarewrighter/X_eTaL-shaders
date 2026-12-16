//! The functions of docs/plan.md's "What was measured" that lower, with
//! the number of values each becomes and the kind of its result.

use crate::common::{guards, lowered, regions};

/// (function, parameters, values, the result's type)
const ACCEPTED: &[(&str, &str, usize, &str)] = &[
    ("l_ambert", "n:3 l:3 c:3 a:", 13, "f64 [3]"),
    ("t_int", "n:3 l:3 c:3", 8, "f64 [3]"),
    ("u_nit", "n:3", 5, "f64 [3]"),
    ("g_radient", "uv:2 t:", 14, "f64 [4]"),
    ("c_hecker", "uv:2", 7, "i64 []"),
    ("s_aturate", "x:3", 5, "f64 [3]"),
    ("s_wizzle", "c:3", 3, "f64 [3]"),
    ("f_ifth", "x:", 3, "f64 []"),
    ("p_lace", "m:4x4 p:3", 5, "f64 [4]"),
    ("p_ick", "s: a:3 b:3", 7, "f64 [3]"),
    ("m_arch", "o:3 d:3", 5, "f64 []"),
    ("b_rdf", "base:3 n:3 l:3 v:3 s:4", 81, "f64 [3]"),
    ("f_irstOf", "p:2 c:3", 4, "f64 [4]"),
    ("g_uarded", "a:3 b:3", 32, "f64 [1]"),
    ("h_uge", "x:3", 3, "f64 [3]"),
];

#[test]
fn each_lowers_as_the_plan_says() {
    for (function, params, values, result) in ACCEPTED {
        let program = lowered(function, params).unwrap_or_else(|e| panic!("{function}: {e}"));
        assert_eq!(program.program.values.len(), *values, "{function}: values");
        assert_eq!(program.program.outputs.len(), 1, "{function}: outputs");
        assert_eq!(
            crate::common::result_type(&program),
            *result,
            "{function}: type"
        );
    }
}

#[test]
fn a_function_gives_the_same_program_for_its_shapes_only() {
    let three = lowered("s_aturate", "x:3").unwrap();
    assert_eq!(three, lowered("s_aturate", "x:3").unwrap());
    assert_ne!(three, lowered("s_aturate", "x:2").unwrap());
}

#[test]
fn a_counted_loop_stays_one_region() {
    assert_eq!(regions(&lowered("m_arch", "o:3 d:3").unwrap()), 1);
}

#[test]
fn a_library_guard_is_kept_for_the_caller_to_see() {
    assert_eq!(guards(&lowered("g_uarded", "a:3 b:3").unwrap()), 3);
    assert_eq!(
        guards(&lowered("b_rdf", "base:3 n:3 l:3 v:3 s:4").unwrap()),
        0
    );
}

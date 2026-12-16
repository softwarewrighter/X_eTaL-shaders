//! Each function's WGSL against tests/golden/NAME.wgsl. After a change
//! that is meant: XETAL_BLESS=1 cargo test -p shader-wgsl, then read
//! the differences.

use crate::cases::{PROBES, PROFILE, emitted, profile, root};
use crate::naga_says;

/// The functions of docs/plan.md's "What was measured".
const PROBED: &[(&str, &str)] = &[
    ("l_ambert", "n:3 l:3 c:3 a:"),
    ("t_int", "n:3 l:3 c:3"),
    ("u_nit", "n:3"),
    ("g_radient", "uv:2 t:"),
    ("c_hecker", "uv:2"),
    ("s_aturate", "x:3"),
    ("s_wizzle", "c:3"),
    ("f_ifth", "x:"),
    ("p_lace", "m:4x4 p:3"),
    ("p_ick", "s: a:3 b:3"),
    ("b_rdf", "base:3 n:3 l:3 v:3 s:4"),
    ("f_irstOf", "p:2 c:3"),
];

/// In the profile, and not written as WGSL yet (Saga 2 step 6).
const LOOPS: &[&str] = &["l_oop", "e_achItem"];

#[test]
fn each_is_valid_and_as_recorded() {
    let mut cases: Vec<(&str, String, String)> = PROBED
        .iter()
        .map(|(name, params)| (PROBES, name.to_string(), params.to_string()))
        .collect();
    cases.extend(
        profile()
            .into_iter()
            .filter(|c| !LOOPS.contains(&c.0.as_str()))
            .map(|(n, p)| (PROFILE, n, p)),
    );
    let mut wrong = String::new();
    for (file, name, params) in cases {
        let text = emitted(&root(file), &name, &params)
            .unwrap_or_else(|e| panic!("{name}: {e}"))
            .to_string();
        if let Err(e) = naga_says::valid(&text) {
            wrong += &format!("{name}: {e}\n{text}\n");
        }
        wrong += &compared(&name, &text);
    }
    assert!(wrong.is_empty(), "{wrong}");
}

fn compared(name: &str, text: &str) -> String {
    let path = root("tests/golden").join(format!("{name}.wgsl"));
    if std::env::var_os("XETAL_BLESS").is_some() {
        std::fs::write(&path, text).expect("tests/golden");
    }
    match std::fs::read_to_string(&path) {
        Ok(recorded) if recorded == text => String::new(),
        Ok(recorded) => format!("{name}: gives\n{text}recorded\n{recorded}"),
        Err(e) => format!("{name}: {}: {e}; gives\n{text}", path.display()),
    }
}

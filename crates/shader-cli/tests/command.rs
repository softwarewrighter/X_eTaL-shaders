//! The command as it is run: what it prints where, its exit codes, and
//! that nothing it is given makes it crash.

use std::path::{Path, PathBuf};
use std::process::Command;

const PROBES: &str = "crates/shader-lower/tests/fixtures/Probes.xtl";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// (exit code, stdout, stderr)
fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_xetal-shader"))
        .current_dir(root())
        .args(args)
        .output();
    let out = out.expect("the command starts");
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    let err = text(out.stderr);
    assert!(!err.contains("panicked"), "{args:?}: {err}");
    (
        out.status
            .code()
            .unwrap_or_else(|| panic!("{args:?}: killed by a signal")),
        text(out.stdout),
        err,
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

#[test]
fn compile_prints_or_writes_the_same_bytes() {
    let asked = [
        "compile",
        PROBES,
        "--function",
        "l_ambert",
        "--params",
        "n:3 l:3 c:3 a:",
    ];
    let (code, printed, err) = run(&asked);
    assert_eq!((code, err.as_str()), (0, ""));
    let golden =
        std::fs::read_to_string(root().join("tests/golden/l_ambert.wgsl")).expect("the golden");
    assert_eq!(printed, golden);
    let out = scratch("out").join("light.wgsl");
    let path = out.to_str().expect("a path");
    let (code, said, _) = run(&[&asked[..], &["--out", path]].concat());
    assert_eq!((code, said), (0, format!("{path}\n")));
    assert_eq!(std::fs::read_to_string(&out).expect("the file"), golden);
}

#[test]
fn a_wrong_command_is_2() {
    let check = |file: &str, function: &str, params: &str| {
        run(&["check", file, "--function", function, "--params", params])
    };
    for (given, part) in [
        (
            check("nowhere.xtl", "l_ambert", "n:3"),
            "cannot read nowhere.xtl",
        ),
        (
            check("README.md", "l_ambert", "n:3"),
            "not an X_eTaL library",
        ),
        (check(PROBES, "l_ambert x", "n:3"), "is not a function name"),
        (check(PROBES, "l_ambert", "n:vec3"), "is not a parameter"),
        (run(&["check", PROBES]), "--function"),
        (run(&["draw"]), "unrecognized subcommand"),
        (
            run(&[
                "compile",
                PROBES,
                "--function",
                "u_nit",
                "--params",
                "n:3",
                "--target",
                "msl",
            ]),
            "no target `msl`",
        ),
        (
            run(&[
                "compile",
                PROBES,
                "--function",
                "u_nit",
                "--params",
                "n:3",
                "--out",
                "nowhere/a.wgsl",
            ]),
            "cannot write",
        ),
    ] {
        let (code, out, err) = given;
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        assert!(err.contains(part), "{err}");
    }
}

#[test]
fn every_reason_is_a_line_with_its_place() {
    let file = "tests/compile-fail/two-things.xtl";
    let (code, out, err) = run(&["check", file, "--function", "s_cale", "--params", "x:3"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert_eq!(err.lines().count(), 2);
    assert!(
        err.lines()
            .all(|line| line.starts_with(&format!("{file}: s_cale: %"))),
        "{err}"
    );
}

#[test]
fn a_loop_is_in_the_profile_and_has_no_wgsl_yet() {
    let loops = |command: &str| {
        run(&[
            command,
            PROBES,
            "--function",
            "m_arch",
            "--params",
            "o:3 d:3",
        ])
    };
    let (code, out, _) = loops("check");
    assert!(
        code == 0 && out.contains("in the shader profile; no WGSL for it yet: "),
        "{out}"
    );
    let (code, out, err) = loops("compile");
    assert!(
        (code, out.as_str()) == (1, "") && err.contains("a loop (`p_ower`)"),
        "{err}"
    );
}

/// Functions that each call the next, inside `deep` more calls.
fn chain(functions: usize, deep: usize) -> Vec<u8> {
    let mut text = "l:f_irstOf := { x -> l:a_0 x }\n".to_string();
    for i in 0..functions {
        text += &format!(
            "l:a_{i} := {{ x -> {}l:a_{} x }}\n",
            "n_eg ".repeat(deep),
            i + 1
        );
    }
    (text + &format!("l:a_{functions} := {{ x -> x }}\n")).into_bytes()
}

#[test]
fn broken_files_are_errors() {
    let whole = std::fs::read(root().join(PROBES)).expect("the probes");
    let mut files: Vec<Vec<u8>> = (1..40)
        .map(|i| whole[..whole.len() * i / 40].to_vec())
        .collect();
    files.push(Vec::new());
    files.push(vec![0xff, 0xfe, 0x00, 0x80]);
    files.push((0..=255).cycle().take(5000).collect());
    files.push(
        whole
            .iter()
            .map(|b| if *b == b'}' { b'{' } else { *b })
            .collect(),
    );
    files.push(format!("l:f_irstOf := {{ x -> {}x }}", "(".repeat(20_000)).into_bytes());
    files.push(
        format!(
            "l:f_irstOf := {{ x -> {}x{} }}",
            "(".repeat(20_000),
            ")".repeat(20_000)
        )
        .into_bytes(),
    );
    files.push(chain(5000, 1));
    files.push(chain(150, 60));
    files.push(b"l:f_irstOf := { x -> l:f_irstOf x }".to_vec());
    files.push(b"\"me:\" u_se< \"Broken\"\nl:f_irstOf := { x -> me:f_irstOf x }".to_vec());
    let file = scratch("broken").join("Broken.xtl");
    for (i, text) in files.iter().enumerate() {
        std::fs::write(&file, text).expect("a scratch file");
        let path = file.to_str().expect("a path");
        let (code, _, err) = run(&["compile", path, "--function", "f_irstOf", "--params", "x:2"]);
        assert!(code == 1 && !err.is_empty(), "file {i}: {code} {err}");
    }
}

#[test]
fn a_module_is_the_same_bytes_wherever_it_is_made() {
    let source = std::fs::read(root().join("examples/triangle/Triangle.xtl")).expect("the example");
    let mut made = Vec::new();
    for place in ["here", "there"] {
        let dir = scratch(&format!("same/{place}"));
        std::fs::write(dir.join("Triangle.xtl"), &source).expect("a copy");
        std::fs::create_dir_all(dir.join("out")).expect("out");
        let args = [
            "compile",
            "Triangle.xtl",
            "--interface",
            "flat-v1",
            "--fragment",
            "c_olor",
            "--out",
            "out",
        ];
        let out = Command::new(env!("CARGO_BIN_EXE_xetal-shader"))
            .current_dir(&dir)
            .args(args)
            .output()
            .expect("runs");
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(
            said,
            "out/color.wgsl\nout/color.interface.json\nout/color.map.json\n"
        );
        let read = |name: &str| std::fs::read(dir.join("out").join(name)).expect("a file");
        made.push([
            read("color.wgsl"),
            read("color.interface.json"),
            read("color.map.json"),
        ]);
    }
    assert!(made[0] == made[1]);
}

#[test]
fn an_interface_is_asked_for_rightly() {
    let file = "examples/triangle/Triangle.xtl";
    let compile = |more: &[&str]| run(&[&["compile", file][..], more].concat());
    for (more, part) in [
        (&["--interface", "flat-v1"][..], "give --fragment NAME"),
        (
            &["--interface", "lit-v9", "--fragment", "c_olor"][..],
            "no interface `lit-v9`",
        ),
        (
            &[
                "--interface",
                "flat-v1",
                "--fragment",
                "c_olor",
                "--vertex",
                "v_",
            ][..],
            "ask GP2",
        ),
        (
            &[
                "--interface",
                "flat-v1",
                "--fragment",
                "c_olor",
                "--params",
                "c:3",
            ][..],
            "parameters are the interface's",
        ),
        (&["--fragment", "c_olor"][..], "go with --interface"),
        (&["--function", "c_olor"][..], "--params"),
    ] {
        let (code, out, err) = compile(more);
        assert!(
            code == 2 && out.is_empty() && err.contains(part),
            "{more:?}: {err}"
        );
    }
    let (code, _, err) = run(&[
        "compile",
        "examples/live/Live.xtl",
        "--interface",
        "flat-v1",
        "--fragment",
        "u_nit",
    ]);
    assert!(code == 1 && err.ends_with("flat-v1 wants a fragment function that gives vec4<f32>, and this one gives vec3<f32>\n"), "{err}");
}

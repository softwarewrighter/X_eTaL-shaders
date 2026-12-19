//! flat-v1 as X_eTaL-graphics' triangle has it, and what is refused.

use shader_interface::{Slot, SlotType, load, read};

const FLAT: &str = include_str!("../../../interfaces/flat-v1.xtln");

fn slot(name: &str, location: u32, ty: &str) -> Slot {
    let ty = SlotType::parse(ty).expect("a type");
    Slot {
        name: name.to_string(),
        location,
        ty,
    }
}

#[test]
fn flat_v1_is_the_triangle() {
    let flat = load("flat-v1").expect("flat-v1");
    assert_eq!((flat.name.as_str(), flat.version), ("flat-v1", 1));
    assert_eq!(
        (flat.vertex_entry.as_str(), flat.fragment_entry.as_str()),
        ("vs_main", "fs_main")
    );
    assert_eq!(
        flat.vertex_in,
        [
            slot("position", 0, "vec2<f32>"),
            slot("color", 1, "vec3<f32>")
        ]
    );
    assert_eq!(flat.position, "position");
    assert_eq!(flat.varying, [slot("color", 0, "vec3<f32>")]);
    assert_eq!(flat.fragment_out, slot("color", 0, "vec4<f32>"));
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../interfaces/flat-v1.xtln");
    assert_eq!(load(path).expect("by its path"), flat);
}

#[test]
fn types_are_f32_and_i32_and_vectors_of_them() {
    for (text, name, param) in [
        ("f32", "f32", "x: f64 []"),
        ("vec4<i32>", "vec4<i32>", "x: i64 [4]"),
    ] {
        let ty = SlotType::parse(text).expect(text);
        let p = ty.param("x");
        assert_eq!(
            (ty.name().as_str(), format!("{}: {}", p.name, p.ty)),
            (name, param.to_string())
        );
    }
    for text in [
        "vec5<f32>",
        "vec1<f32>",
        "u32",
        "vec3<bool>",
        "vec3",
        "f32>",
        "vec<f32>",
        "mat4x4<f32>",
    ] {
        assert!(SlotType::parse(text).is_err(), "{text}");
    }
}

#[test]
fn a_wrong_interface_says_what_is_wrong() {
    let changed = |from: &str, to: &str| {
        assert!(FLAT.contains(from), "{from}");
        read(&FLAT.replace(from, to))
            .map(|_| format!("accepted: {to}"))
            .unwrap_or_else(|e| e.to_string())
    };
    for (from, to, says) in [
        (
            "version := 1",
            "version := -1",
            "`version` of the file is not a whole number",
        ),
        ("version := 1", "level := 1", "the file has no `version`"),
        (
            "(\"location\", 0 1)",
            "(\"location\", 0 0)",
            "with one name or location",
        ),
        (
            "(\"location\", 0 1)",
            "(\"location\", 0 1 2)",
            "the columns of `vertexIn` differ in length",
        ),
        (
            "\"vec2<f32>\" \"vec3<f32>\")",
            "\"vec2<f32>\" \"vec3<u32>\")",
            "`vec3<u32>` is not a type",
        ),
        (
            "position := \"position\"",
            "position := \"place\"",
            "the position `place` is not a vertex input",
        ),
        (
            "e_nclose \"color\"), (\"location\", 1",
            "e_nclose \"shade\"), (\"location\", 1",
            "`shade` between the stages",
        ),
        (
            "(\"fragment\", \"fs_main\")",
            "\"fs_main\"",
            "`entries` of the file is not an object",
        ),
        ("name := \"flat-v1\"", "name := f_ \"x\"", "f_"),
    ] {
        let said = changed(from, to);
        assert!(said.contains(says), "{to}: {said}");
    }
    let unknown = load("lit-v9").unwrap_err().to_string();
    assert_eq!(
        unknown,
        "no interface `lit-v9`: there is flat-v1, or give a file ending in .xtln"
    );
    assert!(
        load("nowhere.xtln")
            .unwrap_err()
            .to_string()
            .starts_with("cannot read nowhere.xtln")
    );
}

//! Parameters as a command line writes them.

use shader_lower::{Param, Scalar, parameters};

#[test]
fn each_kind_and_shape() {
    let given =
        parameters("n:3 m:4x4 t: u:float i:int k:int:3 b:bool c:bool:2").expect("parameters");
    let wanted = [
        Param::float("n", &[3]),
        Param::float("m", &[4, 4]),
        Param::float("t", &[]),
        Param::float("u", &[]),
        Param::new("i", Scalar::I64, &[]),
        Param::new("k", Scalar::I64, &[3]),
        Param::new("b", Scalar::Bool, &[]),
        Param::new("c", Scalar::Bool, &[2]),
    ];
    assert_eq!(given, wanted);
}

#[test]
fn a_wrong_one_is_an_error_with_an_example() {
    for text in [
        "n",
        "n:x",
        "n:3x",
        "n:-1",
        "n:3.0",
        "n:vec3",
        "n:int:",
        "n:3:int",
        "n:99999999",
        "n:3,l:3",
    ] {
        let e = parameters(text).unwrap_err();
        assert!(
            e.is_request()
                && e.to_string()
                    .contains("is not a parameter: write name:shape, as n:3"),
            "{e}"
        );
    }
    for (text, part) in [
        ("", "no parameters"),
        ("n:3 n:3", "given twice"),
        ("n:0", "is empty"),
        ("3:3", "parameter name"),
    ] {
        let e = parameters(text).unwrap_err().to_string();
        assert!(e.contains(part), "{text:?}: {e}");
    }
}

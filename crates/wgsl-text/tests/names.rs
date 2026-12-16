//! Tests of src/names.rs.

use wgsl_text::Names;

#[test]
fn a_name_is_not_wgsls_and_is_used_once() {
    let mut names = Names::default();
    let given = ["n", "n", "from", "max", "max_", "power", "pow5"].map(|n| names.fresh(n));
    assert_eq!(
        given,
        ["n", "n_", "from_", "max_", "max__", "power", "pow5_"]
    );
}

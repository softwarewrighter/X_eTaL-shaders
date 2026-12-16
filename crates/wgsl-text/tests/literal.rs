//! Tests of src/literal.rs.

use wgsl_text::literal;
use xetal_gpu_xir::ir::Const;

#[test]
fn numbers_read_as_they_were_written() {
    let floats = Const::Float(vec![0.1, 1.0, -2.5, 2.71234567, 1e20, 0.0001, 1e-20]);
    let texts: Vec<String> = (0..7)
        .map(|i| literal(&floats, i).text().to_string())
        .collect();
    assert_eq!(
        texts,
        ["0.1", "1.0", "-2.5", "2.7123456", "1e20", "0.0001", "1e-20"]
    );
    assert_eq!(literal(&Const::Int(vec![-7]), 0).text(), "-7");
    assert_eq!(literal(&Const::Bool(vec![true]), 0).text(), "true");
}

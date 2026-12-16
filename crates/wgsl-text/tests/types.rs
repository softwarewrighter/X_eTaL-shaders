//! Tests of src/types.rs.

use wgsl_text::{Expr, Type};
use xetal_gpu_xir::ir::{Scalar, Shape, Ty};

fn of(scalar: Scalar, shape: &[usize]) -> Type {
    Type::of(&Ty {
        scalar,
        shape: Shape(shape.to_vec()),
    })
}

#[test]
fn each_shape_has_a_type() {
    let name = |shape: &[usize]| of(Scalar::F32, shape).name();
    assert_eq!(name(&[]), "f32");
    assert_eq!(name(&[3]), "vec3<f32>");
    assert_eq!(name(&[4, 4]), "mat4x4<f32>");
    assert_eq!(name(&[2, 3]), "array<f32, 6>");
    assert_eq!(name(&[5]), "array<f32, 5>");
    assert_eq!(of(Scalar::I32, &[2, 2]).name(), "array<i32, 4>");
    assert_eq!(of(Scalar::Bool, &[2]).name(), "vec2<bool>");
}

#[test]
fn a_matrix_is_rows_first_outside_and_columns_first_inside() {
    let m = of(Scalar::F32, &[2, 2]);
    let items: Vec<Expr> = (0..4).map(|i| m.item(&Expr::primary("m"), i)).collect();
    let texts: Vec<&str> = items.iter().map(Expr::text).collect();
    assert_eq!(texts, ["m[0].x", "m[1].x", "m[0].y", "m[1].y"]);
    let numbers = ["1.0", "2.0", "3.0", "4.0"].map(Expr::primary);
    assert_eq!(m.build(&numbers).text(), "mat2x2<f32>(1.0, 3.0, 2.0, 4.0)");
}

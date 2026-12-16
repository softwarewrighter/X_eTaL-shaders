//! Tests of src/expr.rs.

use wgsl_text::Expr;

#[test]
fn parentheses_where_they_are_needed() {
    let [a, b, c] = ["a", "b", "c"].map(Expr::primary);
    let text = |e: Expr| e.text().to_string();
    assert_eq!(
        text(Expr::binary("*", &a, &Expr::binary("+", &b, &c))),
        "a * (b + c)"
    );
    assert_eq!(
        text(Expr::binary("+", &Expr::binary("*", &a, &b), &c)),
        "a * b + c"
    );
    assert_eq!(
        text(Expr::binary("-", &a, &Expr::binary("-", &b, &c))),
        "a - (b - c)"
    );
    assert_eq!(
        text(Expr::binary("-", &Expr::binary("-", &a, &b), &c)),
        "a - b - c"
    );
    let minus = Expr::unary("-", &a);
    assert_eq!(text(Expr::unary("-", &minus)), "-(-a)");
    assert_eq!(
        text(Expr::unary("-", &Expr::number("-2.0".into()))),
        "-(-2.0)"
    );
    let less = Expr::binary("<", &a, &b);
    assert_eq!(
        text(Expr::binary("&&", &less, &Expr::binary("||", &b, &c))),
        "a < b && (b || c)"
    );
    assert_eq!(text(Expr::binary("&", &less, &c)), "(a < b) & c");
    assert_eq!(text(Expr::binary("==", &less, &c)), "(a < b) == c");
    assert_eq!(
        text(Expr::call("f", &[less.clone(), less])),
        "f((a < b), a < b)"
    );
}

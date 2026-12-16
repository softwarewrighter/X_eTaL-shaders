//! One operation's WGSL, and the functions added to a shader where
//! WGSL has none of X_eTaL's meaning.

use wgsl_text::{Expr, Form, Type};
use xetal_gpu_xir::ir::{MapOp, ReduceOp};

use crate::emitter::Emitter;
use crate::fold::combine;

const FLOOR_DIV: &str = "\
fn floor_div(a: i32, b: i32) -> i32 {
    let inexact = a % b != 0;
    return a / b - i32(inexact && ((a < 0) != (b < 0)));
}
";

const FLOOR_MOD: &str = "\
fn floor_mod(a: i32, b: i32) -> i32 {
    let r = a % b;
    return select(r, r + b, r != 0 && ((r < 0) != (b < 0)));
}
";

impl Emitter<'_> {
    /// The operation on arguments of the type `ty`; `power` is the
    /// exponent of a `^` when it is written in the program.
    pub fn apply(&mut self, op: MapOp, xs: &[Expr], ty: Type, power: Option<f64>) -> Expr {
        let one = ty.form == Form::One;
        let operator = match op {
            MapOp::Add => "+",
            MapOp::Sub => "-",
            MapOp::Mul => "*",
            MapOp::Div => "/",
            MapOp::Eq => "==",
            MapOp::Ne => "!=",
            MapOp::Lt => "<",
            MapOp::Le => "<=",
            MapOp::Gt => ">",
            MapOp::Ge => ">=",
            MapOp::And if one => "&&",
            MapOp::And => "&",
            MapOp::Or if one => "||",
            MapOp::Or => "|",
            MapOp::Neg => return Expr::unary("-", &xs[0]),
            MapOp::Not => return Expr::unary("!", &xs[0]),
            MapOp::IDiv => return self.helper("floor_div", FLOOR_DIV, xs),
            MapOp::Mod => return self.helper("floor_mod", FLOOR_MOD, xs),
            MapOp::Pow => return self.power(xs, ty, power),
            MapOp::Min | MapOp::Max | MapOp::Abs | MapOp::Exp => return Expr::call(op.name(), xs),
            MapOp::Log | MapOp::Cos | MapOp::Sin | MapOp::Sqrt => return Expr::call(op.name(), xs),
        };
        Expr::binary(operator, &xs[0], &xs[1])
    }

    fn helper(&mut self, name: &str, text: &str, args: &[Expr]) -> Expr {
        self.helpers
            .entry(name.to_string())
            .or_insert_with(|| text.to_string());
        Expr::call(name, args)
    }

    /// WGSL's `pow` has no negative base, so a written whole power is
    /// multiplied out.
    fn power(&mut self, xs: &[Expr], ty: Type, power: Option<f64>) -> Expr {
        let whole = power.filter(|n| n.fract() == 0.0 && n.abs() <= f64::from(i32::MAX));
        let one = || ty.build(&[Expr::number("1.0".to_string())]);
        match (power, whole.map(|n| (n < 0.0, n.abs() as u32))) {
            (Some(0.5), _) => Expr::call("sqrt", &xs[..1]),
            (_, None) => Expr::call("pow", xs),
            (_, Some((_, 0))) => one(),
            (_, Some((false, 1))) => xs[0].clone(),
            (_, Some((true, 1))) => Expr::binary("/", &Expr::number("1.0".to_string()), &xs[0]),
            (_, Some((below, n))) => {
                let suffix = if let Form::Vector(k) = ty.form {
                    format!("_vec{k}")
                } else {
                    String::new()
                };
                let power = self.helper(
                    &format!("pow{n}{suffix}"),
                    &multiplied(n, &suffix, &ty.name()),
                    &xs[..1],
                );
                if below {
                    Expr::binary("/", &Expr::number("1.0".to_string()), &power)
                } else {
                    power
                }
            }
        }
    }

    /// A fold too long to write out, as a loop from the right.
    pub fn long_fold(&mut self, op: ReduceOp, line: &[Expr], one: Type) -> Expr {
        let n = line.len();
        let array = Type {
            form: Form::Array(n),
            ..one
        };
        let name = format!("fold_{op}_{}_{n}", one.name());
        let step = combine(op, &Expr::primary("items[i]"), &Expr::primary("result"));
        let text = format!(
            "fn {name}(x: {}) -> {} {{\n    var items = x;\n    var result = items[{}];\n    \
             for (var i = {}; i >= 0; i--) {{\n        result = {};\n    }}\n    return result;\n}}\n",
            array.name(),
            one.name(),
            n - 1,
            n as i64 - 2,
            step.text()
        );
        self.helper(&name, &text, &[array.build(line)])
    }
}

/// x to the power n (2 or more) by squaring.
fn multiplied(n: u32, suffix: &str, ty: &str) -> String {
    let (mut body, mut factors) = (String::new(), Vec::new());
    let (mut left, mut square) = (n, "x".to_string());
    let mut power = 1_u64;
    while left > 0 {
        if left & 1 == 1 {
            factors.push(square.clone());
        }
        left >>= 1;
        if left > 0 {
            power *= 2;
            body += &format!("    let x{power} = {square} * {square};\n");
            square = format!("x{power}");
        }
    }
    factors.reverse();
    format!(
        "fn pow{n}{suffix}(x: {ty}) -> {ty} {{\n{body}    return {};\n}}\n",
        factors.join(" * ")
    )
}

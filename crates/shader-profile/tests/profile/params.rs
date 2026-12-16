//! Parameters and arguments as the test files write them: `x:3` a
//! vector, `x:` one Float, `i:int`, `b:bool`, and `x:3 = 1.0 2.0 3.0`.

use shader_lower::{Param, Scalar};
use xetal_gpu_xir::interp::{Array, Data};

pub fn param(text: &str) -> Param {
    let (name, ty) = text.split_once(':').expect("name:type");
    match ty {
        "int" => Param::new(name, Scalar::I64, &[]),
        "bool" => Param::new(name, Scalar::Bool, &[]),
        _ => {
            let axes = ty.split('x').filter(|a| !a.is_empty());
            let shape: Vec<usize> = axes.map(|a| a.parse().expect("a length")).collect();
            Param::float(name, &shape)
        }
    }
}

/// The parameters of a `run:` note, each with its items as written.
pub fn arguments<'a>(note: &'a str) -> Vec<(Param, &'a str)> {
    let argument = |text: &'a str| {
        let (p, items) = text.split_once(" = ").expect("param = items");
        (param(p.trim()), items.trim())
    };
    note.split(';').map(argument).collect()
}

/// An argument as an X_eTaL expression.
pub fn expression(param: &Param, items: &str) -> String {
    let shape = &param.ty.shape.0;
    match param.ty.scalar {
        Scalar::Bool => format!("(1 = {items})"),
        _ if shape.is_empty() => format!("({items})"),
        _ => {
            let axes: Vec<String> = shape.iter().map(usize::to_string).collect();
            format!("({} r_eshape {items})", axes.join(" "))
        }
    }
}

/// An argument for the XIR interpreter, in f32 and i32.
pub fn array(param: &Param, items: &str) -> Array {
    let words = || items.split_whitespace();
    let (scalar, data) = match param.ty.scalar {
        Scalar::Bool => (
            Scalar::Bool,
            Data::Bool(words().map(|w| w == "1").collect()),
        ),
        s if s.is_int() => (
            Scalar::I32,
            Data::Int(words().map(|w| w.parse().expect("an Int")).collect()),
        ),
        _ => (
            Scalar::F32,
            Data::Float(words().map(|w| w.parse().expect("a Float")).collect()),
        ),
    };
    Array::new(scalar, param.ty.shape.clone(), data).expect("items of the shape")
}

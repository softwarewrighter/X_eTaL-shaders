//! What is wrong with the X_eTaL before it is lowered, found with
//! X_eTaL's own crates. X_eTaL-gpu's lowering does not check types (GP9
//! in docs/xetal-gpu-asks.md), and inlines every call, so a function
//! that calls itself would never end there (GP10).

use std::collections::{BTreeSet, HashMap};

use xetal_gpu_xir::ir::Scalar;
use xetal_ir::{Expr, Item, Kind, Program};

use crate::Param;

/// The functions each library function names; under "", those the
/// program's own expression does.
type Calls = HashMap<String, BTreeSet<String>>;

/// The most operations a shader's functions may have together. No chain of
/// calls is longer, and each takes stack in the lowering, which has 64 MB.
const MOST: usize = 10_000;

/// Check `function`, imported by the line `import`, given arguments of
/// the kinds of `params`. Nothing is run.
pub(crate) fn check(import: &str, function: &str, params: &[Param]) -> Result<(), String> {
    let text = format!("{import}\n{}", applied(function, params));
    let told = |code: &dyn std::fmt::Display, message: &str| format!("{code}: {message}");
    let mut program = xetal_program::load("shader", &text)
        .map_err(|d| told(&d.code, &d.message))?
        .program;
    ends(&program)?;
    xetal_types::check_program(&mut program).map_err(|d| told(&d.code, &d.message))?;
    Ok(())
}

/// The function applied to one number of each parameter's kind: X_eTaL's
/// types do not tell an array from a number.
fn applied(function: &str, params: &[Param]) -> String {
    let given = |p: &Param| match p.ty.scalar {
        Scalar::I64 => "1",
        Scalar::Bool => "(1 = 1)",
        _ => "1.0",
    };
    let given: Vec<&str> = params.iter().map(given).collect();
    match given.as_slice() {
        [left, right, more @ ..] => {
            let first = format!("{left} {function} {right}");
            more.iter()
                .fold(first, |before, next| format!("({before})_ {next}"))
        }
        one => format!("{function} {}", one.concat()),
    }
}

/// Whether inlining every call comes to an end.
fn ends(program: &Program) -> Result<(), String> {
    let mut calls = Calls::new();
    let mut sizes = HashMap::new();
    for item in &program.items {
        let (name, value) = match item {
            Item::Def { name, value } => (name.as_str(), value),
            Item::Let { value, .. } | Item::Set { value, .. } | Item::Eval(value) => ("", value),
        };
        let (names, size) = named(value);
        calls.entry(name.to_string()).or_default().extend(names);
        sizes.insert(name, size);
    }
    let used = reached("", &calls);
    let size: usize = used
        .iter()
        .filter_map(|name| sizes.get(name.as_str()))
        .sum();
    if size > MOST {
        return Err(format!(
            "its functions have {size} operations; a shader may have {MOST}"
        ));
    }
    match used
        .iter()
        .find(|name| reached(name, &calls).contains(*name))
    {
        Some(name) => Err(format!(
            "`{}` calls itself, which a shader cannot: use a fold, or `p_ower` with a known count",
            name.rsplit(':').next().unwrap_or(name)
        )),
        None => Ok(()),
    }
}

/// The library functions an expression names, and how many expressions
/// are in it.
fn named(value: &Expr) -> (BTreeSet<String>, usize) {
    let mut size = 0;
    let mut names = BTreeSet::new();
    let mut left = vec![value];
    while let Some(e) = left.pop() {
        size += 1;
        if let Kind::Global(name) = &e.kind {
            names.insert(name.clone());
        }
        left.extend(e.children());
    }
    (names, size)
}

/// Every function that `from` calls, or that one it calls does.
fn reached(from: &str, calls: &Calls) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut left = vec![from.to_string()];
    while let Some(name) = left.pop() {
        let next = calls.get(&name).into_iter().flatten();
        left.extend(next.filter(|n| seen.insert((*n).clone())).cloned());
    }
    seen
}

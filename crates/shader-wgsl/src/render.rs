//! One value's text: moved items, constants, casts and positions the
//! shader computes. Arithmetic is map.rs's, folds are fold.rs's.

use wgsl_text::{Expr, Form, LETTERS, Type};
use xetal_gpu_xir::interp::axis_split;
use xetal_gpu_xir::ir::{Op, RegionKind, TableOp, ValueId};

use crate::EmitError;
use crate::emitter::Emitter;
use crate::origin::Origin;

impl Emitter<'_> {
    pub fn render(&mut self, id: ValueId) -> Result<Expr, EmitError> {
        let mut op = &self.program.program.value(id).op;
        // WGSL's arithmetic cannot stop, so what a branch computes may
        // be computed always; the branch's end selects.
        while let Op::Predicated { op: inner, .. } = op {
            op = inner;
        }
        if matches!(op, Op::Const(_)) || self.origins[id.0][0].root != id {
            return Ok(self.gather(id));
        }
        match op {
            Op::Map { op, args } => Ok(self.map(id, *op, args)),
            Op::Select { cond, a, b } => Ok(self.select(id, [*b, *a, *cond])),
            Op::Cast { arg, .. } => Ok(self.cast(id, *arg)),
            Op::Reduce { op, arg, axis } => Ok(self.reduce(id, *op, *arg, *axis)),
            Op::Matmul { a, b } => Ok(self.matmul(id, *a, *b)),
            Op::Table {
                op: TableOp::Map(op),
                a,
                b,
            } => Ok(self.table(id, *op, *a, *b)),
            Op::Lookup { axis, idx, arg } => Ok(self.lookup(id, *axis, *idx, *arg)),
            other => Err(EmitError(format!(
                "%{}: {}",
                self.program.program.value(id).name,
                missing(other)
            ))),
        }
    }

    /// A value made of other values' items: a constructor, of whole
    /// vectors where they are found.
    fn gather(&mut self, id: ValueId) -> Expr {
        let (ty, items) = (self.types[id.0], self.origins[id.0].clone());
        let same = |a: &Origin, b: &Origin| {
            a.root == b.root && self.types[a.root.0].form == Form::One || a == b
        };
        if matches!(ty.form, Form::Vector(_)) && items.iter().all(|o| same(o, &items[0])) {
            let item = self.item(id, 0);
            return ty.build(&[item]);
        }
        let mut parts = Vec::new();
        let mut i = 0;
        while i < items.len() {
            let run = items[i..]
                .iter()
                .take_while(|o| o.root == items[i].root)
                .count();
            let vector = matches!(ty.form, Form::Vector(_)) && run > 1;
            match vector.then(|| self.parts_of(&items[i..i + run])).flatten() {
                Some(part) => {
                    parts.push(part);
                    i += run;
                }
                None => {
                    parts.push(self.item(id, i));
                    i += 1;
                }
            }
        }
        ty.build(&parts)
    }

    /// Items of one vector, as `v` or `v.yz`.
    fn parts_of(&mut self, items: &[Origin]) -> Option<Expr> {
        let root = items[0].root;
        let form = self.types[root.0].form;
        if !matches!(form, Form::Vector(_)) || self.constant(root).is_some() {
            return None;
        }
        if form == Form::Vector(items.len()) && items.iter().enumerate().all(|(i, o)| o.item == i) {
            return Some(self.whole(root));
        }
        let letters: String = items.iter().map(|o| LETTERS[o.item]).collect();
        Some(Expr::primary(format!(
            "{}.{letters}",
            self.named(root).text()
        )))
    }

    /// A value that is another one, or a plain part of it.
    pub fn swizzle(&mut self, id: ValueId) -> Option<Expr> {
        let items = self.origins[id.0].clone();
        let (root, ty) = (items[0].root, self.types[id.0]);
        if root == id || items.iter().any(|o| o.root != root) {
            return None;
        }
        let from = self.types[root.0];
        let are =
            |f: &dyn Fn(usize) -> usize| items.iter().enumerate().all(|(i, o)| o.item == f(i));
        match (from.form, ty.form) {
            (_, Form::One) => Some(self.item(id, 0)),
            _ if from == ty && are(&|i| i) => Some(self.whole(root)),
            (Form::Vector(_), Form::Vector(_)) => self.parts_of(&items),
            (Form::Matrix(n), Form::Vector(m)) if n == m && are(&|i| i * n + items[0].item) => {
                Some(Expr::primary(format!(
                    "{}[{}]",
                    self.named(root).text(),
                    items[0].item
                )))
            }
            (Form::Matrix(n), Form::Matrix(_)) if are(&|i| i % n * n + i / n) => {
                Some(Expr::call("transpose", &[self.whole(root)]))
            }
            _ => None,
        }
    }

    fn cast(&mut self, id: ValueId, arg: ValueId) -> Expr {
        let (from, to) = (self.types[arg.0], self.types[id.0]);
        let down = from.scalar.is_float() && to.scalar.is_int();
        let convert = |x: Expr, to: Type| match (from.scalar == to.scalar, down) {
            (true, _) => x,
            (_, true) => Expr::call(&to.name(), &[Expr::call("floor", &[x])]),
            _ => Expr::call(&to.name(), &[x]),
        };
        if matches!(to.form, Form::One | Form::Vector(_)) {
            return convert(self.whole(arg), to);
        }
        let items: Vec<Expr> = (0..to.count())
            .map(|i| convert(self.item(arg, i), to.one()))
            .collect();
        to.build(&items)
    }

    /// `idx s_elect arg`, the positions known only when the shader runs.
    fn lookup(&mut self, id: ValueId, axis: usize, idx: ValueId, arg: ValueId) -> Expr {
        let (outer, _, inner) = axis_split(&self.program.types[arg.0].shape, axis);
        let len = self.program.types[arg.0].shape.0[axis - 1];
        let (ty, one) = (self.types[id.0], Expr::number("1".into()));
        let mut items = Vec::new();
        for o in 0..outer {
            for p in 0..self.types[idx.0].count() {
                for i in 0..inner {
                    let at = Expr::binary("-", &self.item(idx, p), &one);
                    let whole = self.named(arg);
                    items.push(self.types[arg.0].item_at(
                        &whole,
                        axis,
                        &at,
                        [o * len * inner + i, inner],
                    ));
                }
            }
        }
        ty.build(&items)
    }
}

/// What an operation is called when there is no WGSL for it here.
fn missing(op: &Op) -> &'static str {
    match op {
        Op::Region {
            kind: RegionKind::Once,
            ..
        } => "a branch with a loop in it is not written as WGSL yet",
        Op::Region {
            kind: RegionKind::Each,
            ..
        } => "`e_ach` is not written as WGSL yet",
        Op::Region { .. } => "a loop (`p_ower`) is not written as WGSL yet",
        _ => "this operation is not in the shader profile",
    }
}

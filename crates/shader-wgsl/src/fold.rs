//! Folds and the products made of them. A short fold is written out
//! from the right, as X_eTaL's; a sum of products is WGSL's `dot`.

use wgsl_text::{Expr, Form, Type};
use xetal_gpu_xir::interp::{axis_split, matmul_split};
use xetal_gpu_xir::ir::{MapOp, Op, ReduceOp, ValueId};

use crate::emitter::Emitter;

/// The longest fold written out.
const WRITTEN: usize = 16;

impl Emitter<'_> {
    /// `op r_/ arg`: the whole, or along one axis.
    pub fn reduce(&mut self, id: ValueId, op: ReduceOp, arg: ValueId, axis: Option<usize>) -> Expr {
        let ty = self.types[id.0];
        if let Some(dot) = self.sum_of_products(op, arg) {
            return dot;
        }
        let shape = &self.program.types[arg.0].shape;
        let (outer, len, inner) = axis.map_or((1, shape.len(), 1), |axis| axis_split(shape, axis));
        let mut items = Vec::new();
        for o in 0..outer {
            for i in 0..inner {
                let line: Vec<Expr> = (0..len)
                    .map(|j| self.item(arg, (o * len + j) * inner + i))
                    .collect();
                items.push(self.fold(op, line, ty.one()));
            }
        }
        ty.build(&items)
    }

    /// `'+ r_/ a * b` of two vectors.
    fn sum_of_products(&mut self, op: ReduceOp, arg: ValueId) -> Option<Expr> {
        let mut product = &self.program.program.value(arg).op;
        while let Op::Predicated { op, .. } = product {
            product = op;
        }
        let Op::Map {
            op: MapOp::Mul,
            args,
        } = product
        else {
            return None;
        };
        let vectors = args
            .iter()
            .all(|a| matches!(self.types[a.0].form, Form::Vector(_)));
        (op == ReduceOp::Add && vectors).then(|| self.call("dot", args[0], args[1]))
    }

    fn call(&mut self, function: &str, a: ValueId, b: ValueId) -> Expr {
        let args = [self.whole(a), self.whole(b)];
        Expr::call(function, &args)
    }

    fn fold(&mut self, op: ReduceOp, mut line: Vec<Expr>, one: Type) -> Expr {
        if line.len() > WRITTEN {
            return self.long_fold(op, &line, one);
        }
        let last = line.pop().unwrap_or_else(|| Expr::number("0".to_string()));
        line.iter().rev().fold(last, |sum, x| combine(op, x, &sum))
    }

    /// `a '+ '* i_nner b`.
    pub fn matmul(&mut self, id: ValueId, a: ValueId, b: ValueId) -> Expr {
        match (self.types[a.0].form, self.types[b.0].form) {
            (Form::Vector(_), Form::Vector(_)) => return self.call("dot", a, b),
            (Form::Matrix(_), Form::Matrix(_) | Form::Vector(_))
            | (Form::Vector(_), Form::Matrix(_)) => {
                let (a, b) = (self.whole(a), self.whole(b));
                return Expr::binary("*", &a, &b);
            }
            _ => {}
        }
        let (rows, n, columns) = matmul_split(
            &self.program.types[a.0].shape,
            &self.program.types[b.0].shape,
        );
        let ty = self.types[id.0];
        let mut items = Vec::new();
        for i in 0..rows {
            for j in 0..columns {
                let product = |k: usize| {
                    Expr::binary(
                        "*",
                        &self.item(a, i * n + k),
                        &self.item(b, k * columns + j),
                    )
                };
                let line: Vec<Expr> = (0..n).map(product).collect();
                items.push(self.fold(ReduceOp::Add, line, ty.one()));
            }
        }
        ty.build(&items)
    }

    /// `a 'op t_able b`: each item of a with each of b.
    pub fn table(&mut self, id: ValueId, op: MapOp, a: ValueId, b: ValueId) -> Expr {
        let one = self.types[a.0].one();
        let mut items = Vec::new();
        for i in 0..self.types[a.0].count() {
            for j in 0..self.types[b.0].count() {
                let xs = [self.item(a, i), self.item(b, j)];
                items.push(self.apply(op, &xs, one, None));
            }
        }
        self.types[id.0].build(&items)
    }
}

/// One step of a fold.
pub(crate) fn combine(op: ReduceOp, x: &Expr, y: &Expr) -> Expr {
    match op {
        ReduceOp::Add => Expr::binary("+", x, y),
        ReduceOp::Mul => Expr::binary("*", x, y),
        ReduceOp::Min => Expr::call("min", &[x.clone(), y.clone()]),
        ReduceOp::Max => Expr::call("max", &[x.clone(), y.clone()]),
    }
}

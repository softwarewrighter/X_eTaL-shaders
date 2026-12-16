//! Elementwise operations: on whole numbers and vectors where WGSL has
//! them, on each item where it has not.

use wgsl_text::{Expr, Form, Type};
use xetal_gpu_xir::ir::{Const, MapOp, Op, ValueId};

use crate::emitter::Emitter;

impl Emitter<'_> {
    pub fn map(&mut self, id: ValueId, op: MapOp, args: &[ValueId]) -> Expr {
        let ty = self.types[id.0];
        if !self.is_whole(op, args, ty.form) {
            let items: Vec<Expr> = (0..ty.count())
                .map(|i| self.map_item(op, args, i))
                .collect();
            return ty.build(&items);
        }
        let power = args.get(1).and_then(|y| self.exponent(*y, None));
        let operand = Type {
            scalar: self.types[args[0].0].scalar,
            form: ty.form,
        };
        // WGSL extends a number to a vector for these, and only these
        let extends = matches!(op, MapOp::Add | MapOp::Sub | MapOp::Mul | MapOp::Div);
        let xs: Vec<Expr> = args
            .iter()
            .map(|a| self.extended(*a, if extends { None } else { Some(operand) }))
            .collect();
        self.apply(op, &xs, operand, power)
    }

    /// Whether WGSL has the operation on this form.
    fn is_whole(&self, op: MapOp, args: &[ValueId], form: Form) -> bool {
        let matrices = args.iter().filter(|a| self.types[a.0].form == form).count();
        match (form, op) {
            (Form::One, _) => true,
            (Form::Vector(_), MapOp::IDiv | MapOp::Mod) => false,
            (Form::Vector(_), MapOp::Pow) => {
                self.exponent(args[1], Some(0)) == self.exponent(args[1], None)
            }
            (Form::Vector(_), _) => true,
            (Form::Matrix(_), MapOp::Add | MapOp::Sub) => matrices == 2,
            (Form::Matrix(_), MapOp::Mul) => matrices == 1,
            _ => false,
        }
    }

    /// The operation on item `i` of each argument.
    pub fn map_item(&mut self, op: MapOp, args: &[ValueId], i: usize) -> Expr {
        let at = |one: bool| if one { 0 } else { i };
        let places: Vec<usize> = args
            .iter()
            .map(|a| at(self.types[a.0].form == Form::One))
            .collect();
        let xs: Vec<Expr> = args
            .iter()
            .zip(&places)
            .map(|(a, i)| self.item(*a, *i))
            .collect();
        let power = args.get(1).and_then(|y| self.exponent(*y, Some(places[1])));
        self.apply(op, &xs, self.types[args[0].0].one(), power)
    }

    /// A value, made a vector when it is one number and `to` says so.
    fn extended(&mut self, id: ValueId, to: Option<Type>) -> Expr {
        let x = self.whole(id);
        match to {
            Some(to) if to.form != Form::One && self.types[id.0].form == Form::One => {
                Expr::call(&to.name(), &[x])
            }
            _ => x,
        }
    }

    /// The Float written for item `i`, or for every item.
    fn exponent(&self, id: ValueId, i: Option<usize>) -> Option<f64> {
        let written = |i: usize| {
            let o = self.origins[id.0][if self.types[id.0].form == Form::One {
                0
            } else {
                i
            }];
            match &self.program.program.value(o.root).op {
                Op::Const(Const::Float(v)) => Some(v[o.item]),
                _ => None,
            }
        };
        let first = written(i.unwrap_or(0))?;
        let all = i.is_some() || (0..self.types[id.0].count()).all(|i| written(i) == Some(first));
        all.then_some(first)
    }

    /// `cond ? a : b`, given as WGSL's `select` takes them: b, a, cond.
    pub fn select(&mut self, id: ValueId, [b, a, cond]: [ValueId; 3]) -> Expr {
        let ty = self.types[id.0];
        if matches!(ty.form, Form::One | Form::Vector(_)) {
            let values = [b, a].map(|v| self.extended(v, Some(ty)));
            let cond = self.whole(cond);
            return Expr::call("select", &[&values[..], &[cond]].concat());
        }
        let mut items = Vec::new();
        for i in 0..ty.count() {
            let at = [b, a, cond].map(|v| {
                if self.types[v.0].form == Form::One {
                    0
                } else {
                    i
                }
            });
            items.push(Expr::call(
                "select",
                &[
                    self.item(b, at[0]),
                    self.item(a, at[1]),
                    self.item(cond, at[2]),
                ],
            ));
        }
        ty.build(&items)
    }
}

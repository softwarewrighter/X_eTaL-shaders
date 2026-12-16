//! An array's WGSL type (docs/plan.md S3), and its items in X_eTaL's
//! order: rows first, counted here from 0.

use xetal_gpu_xir::ir::{Scalar, Ty};

use crate::Expr;

/// How WGSL holds an array of some shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    One,
    /// 2, 3 or 4 items.
    Vector(usize),
    /// 2 by 2, 3 by 3 or 4 by 4 Floats: the same matrix, so `m * p` is
    /// `m '+ '* i_nner p`, though WGSL stores its columns.
    Matrix(usize),
    /// Any other shape: its items in row order.
    Array(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Type {
    pub scalar: Scalar,
    pub form: Form,
}

impl Type {
    pub fn of(ty: &Ty) -> Type {
        let form = match ty.shape.0.as_slice() {
            [] => Form::One,
            [n @ 2..=4] => Form::Vector(*n),
            [n @ 2..=4, m] if n == m && ty.scalar.is_float() => Form::Matrix(*n),
            _ => Form::Array(ty.shape.len()),
        };
        Type {
            scalar: ty.scalar,
            form,
        }
    }

    /// One item's type.
    pub fn one(self) -> Type {
        Type {
            form: Form::One,
            ..self
        }
    }

    pub fn name(self) -> String {
        let scalar = self.scalar.name();
        match self.form {
            Form::One => scalar.to_string(),
            Form::Vector(n) => format!("vec{n}<{scalar}>"),
            Form::Matrix(n) => format!("mat{n}x{n}<{scalar}>"),
            Form::Array(n) => format!("array<{scalar}, {n}>"),
        }
    }

    /// How many items it holds.
    pub fn count(self) -> usize {
        match self.form {
            Form::One => 1,
            Form::Vector(n) | Form::Array(n) => n,
            Form::Matrix(n) => n * n,
        }
    }

    /// Item `i` of `whole`, a name or another primary expression.
    pub fn item(self, whole: &Expr, i: usize) -> Expr {
        let whole = whole.text();
        Expr::primary(match self.form {
            Form::One => whole.to_string(),
            Form::Vector(_) => format!("{whole}.{}", LETTERS[i]),
            Form::Matrix(n) => format!("{whole}[{}].{}", i % n, LETTERS[i / n]),
            Form::Array(_) => format!("{whole}[{i}]"),
        })
    }

    /// An item at a position computed in the shader: `at` (from 0) along
    /// `axis`, the axes after it holding `inner` items, in the item
    /// `offset` items after that position's first.
    pub fn item_at(
        self,
        whole: &Expr,
        axis: usize,
        at: &Expr,
        [offset, inner]: [usize; 2],
    ) -> Expr {
        let (whole, n) = (whole.text(), |n: usize| Expr::number(n.to_string()));
        let place = match self.form {
            Form::Matrix(_) if axis == 1 => {
                return Expr::primary(format!("{whole}[{offset}][{}]", at.text()));
            }
            Form::Matrix(size) => {
                return Expr::primary(format!("{whole}[{}].{}", at.text(), LETTERS[offset / size]));
            }
            _ if inner == 1 => at.clone(),
            _ => Expr::binary("*", at, &n(inner)),
        };
        let place = if offset == 0 {
            place
        } else {
            Expr::binary("+", &place, &n(offset))
        };
        Expr::primary(format!("{whole}[{}]", place.text()))
    }

    /// The array of these items, each one value (a vector's may also be
    /// shorter vectors, end to end); one alone fills a vector.
    pub fn build(self, items: &[Expr]) -> Expr {
        match self.form {
            Form::One => items[0].clone(),
            Form::Matrix(n) => {
                let columns: Vec<Expr> = (0..n * n)
                    .map(|i| items[i % n * n + i / n].clone())
                    .collect();
                Expr::call(&self.name(), &columns)
            }
            _ => Expr::call(&self.name(), items),
        }
    }
}

/// The names of a vector's items.
pub const LETTERS: [char; 4] = ['x', 'y', 'z', 'w'];

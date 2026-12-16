//! Where each item of a value comes from. An operation that only moves
//! items has no text of its own: its items are another value's.

use wgsl_text::{Expr, Form, literal};
use xetal_gpu_xir::Checked;
use xetal_gpu_xir::interp::{axis_split, rotate_indices, slice_of};
use xetal_gpu_xir::ir::{Const, Op, Shape, TableOp, ValueId, permutation, transpose_indices};

use crate::emitter::Emitter;

/// Item `item` (from 0, in row order) of a value that is computed,
/// given or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Origin {
    pub root: ValueId,
    pub item: usize,
}

/// The origins of every value's items.
pub(crate) fn origins(program: &Checked) -> Vec<Vec<Origin>> {
    let mut all: Vec<Vec<Origin>> = Vec::new();
    for (i, value) in program.program.values.iter().enumerate() {
        let own = |item| Origin {
            root: ValueId(i),
            item,
        };
        let moved = moved(program, &value.op, &all);
        all.push(moved.unwrap_or_else(|| (0..program.types[i].shape.len()).map(own).collect()));
    }
    all
}

fn moved(program: &Checked, op: &Op, all: &[Vec<Origin>]) -> Option<Vec<Origin>> {
    let shape = |id: &ValueId| &program.types[id.0].shape;
    let pick =
        |id: &ValueId, items: Vec<usize>| Some(items.into_iter().map(|i| all[id.0][i]).collect());
    match op {
        Op::Predicated { op, .. } => moved(program, op, all),
        Op::Take { arg, .. } | Op::Drop { arg, .. } => {
            pick(arg, slice_of(op, shape(arg)).indices())
        }
        Op::Ravel { arg } => Some(all[arg.0].clone()),
        Op::Rotate { axis, amounts, arg } => pick(arg, rotate_indices(shape(arg), *axis, amounts)),
        Op::Reshape { shape, arg } => Some(
            all[arg.0]
                .iter()
                .copied()
                .cycle()
                .take(shape.len())
                .collect(),
        ),
        Op::Transpose { perm, arg } => {
            let perm = permutation(shape(arg).rank(), perm).ok()?;
            pick(arg, transpose_indices(shape(arg), &perm))
        }
        Op::Lookup { axis, idx, arg } => pick(
            arg,
            looked_up(shape(arg), *axis, &positions(program, &all[idx.0])?),
        ),
        Op::Concat { axis, a, b } => Some(joined(
            *axis,
            [(shape(a), &all[a.0]), (shape(b), &all[b.0])],
        )),
        Op::Table {
            op: TableOp::Left,
            a,
            b,
        } => Some(
            all[a.0]
                .iter()
                .flat_map(|o| vec![*o; shape(b).len()])
                .collect(),
        ),
        Op::Table {
            op: TableOp::Right,
            a,
            b,
        } => Some((0..shape(a).len()).flat_map(|_| all[b.0].clone()).collect()),
        _ => None,
    }
}

/// Positions written in the program; none when the shader computes them.
fn positions(program: &Checked, items: &[Origin]) -> Option<Vec<usize>> {
    let written = |o: &Origin| match &program.program.value(o.root).op {
        Op::Const(Const::Int(v)) => usize::try_from(v[o.item]).ok(),
        _ => None,
    };
    items.iter().map(written).collect()
}

fn looked_up(shape: &Shape, axis: usize, positions: &[usize]) -> Vec<usize> {
    let (outer, len, inner) = axis_split(shape, axis);
    let mut items = Vec::new();
    for o in 0..outer {
        for p in positions {
            items.extend((0..inner).map(|i| (o * len + p - 1) * inner + i));
        }
    }
    items
}

/// One after the other along the axis; a single value is one item.
fn joined(axis: usize, parts: [(&Shape, &Vec<Origin>); 2]) -> Vec<Origin> {
    let block = |shape: &Shape| {
        if shape.is_scalar() {
            1
        } else {
            shape.0[axis - 1..].iter().product()
        }
    };
    let sizes = parts.map(|(shape, _)| block(shape));
    let outer = parts[0].1.len() / sizes[0];
    let mut items = Vec::new();
    for o in 0..outer {
        for ((_, from), size) in parts.iter().zip(sizes) {
            items.extend_from_slice(&from[o * size..(o + 1) * size]);
        }
    }
    items
}

impl Emitter<'_> {
    /// An item of a value written in the program.
    pub fn written(&self, root: ValueId, item: usize) -> Option<Expr> {
        match &self.program.program.value(root).op {
            Op::Const(items) => Some(literal(items, item)),
            _ => None,
        }
    }

    /// A written number or vector, as it is written at each use.
    pub fn constant(&self, id: ValueId) -> Option<Expr> {
        let ty = self.types[id.0];
        if !matches!(ty.form, Form::One | Form::Vector(_)) {
            return None;
        }
        let items: Option<Vec<Expr>> = self.origins[id.0]
            .iter()
            .map(|o| self.written(o.root, o.item))
            .collect();
        let items = items?;
        let same = items.iter().all(|item| *item == items[0]);
        Some(ty.build(if same { &items[..1] } else { &items }))
    }
}

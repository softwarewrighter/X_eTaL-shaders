//! Pieces of WGSL text, for the emitter (crates/shader-wgsl): names a
//! shader may use, the WGSL type of an array, and expressions written
//! with no more parentheses than they need.

mod expr;
mod literal;
mod names;
mod types;

pub use expr::Expr;
pub use literal::literal;
pub use names::Names;
pub use types::{Form, LETTERS, Type};

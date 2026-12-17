//! One X_eTaL function, lowered for given argument types: the front
//! half of the shader compiler (docs/plan.md S3, S4).
//!
//! X_eTaL-gpu's lowering does the work, through X_eTaL's own crates: the
//! function's library is loaded, its calls are inlined, and what is left
//! is an XIR program, every value with a scalar type and a shape. This
//! crate says which function of which file, for which parameters, and
//! makes every failure name the function. A value is f64 or i64 here, as
//! in X_eTaL; what a shader makes of that is for the next crate.
//!
//! Nothing a function computes is ever handed to the evaluator instead
//! (S8): that is X_eTaL-gpu's `lower_file_full`, which is not used. The
//! lowering may compute a constant of the program while compiling.

mod error;
mod function;
mod lower;
mod param;

mod source;
mod syntax;

pub use error::LowerError;
pub use lower::lower;
pub use param::Param;
pub use syntax::parameters;
pub use xetal_gpu_xir::Checked;
pub use xetal_gpu_xir::ir::{Op, Scalar, Shape, Ty};

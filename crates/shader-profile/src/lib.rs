//! The shader profile (docs/shader-profile.md): whether a lowered X_eTaL
//! function may become a shader, and its program in f32 and i32.
//!
//! X_eTaL computes in f64 and i64 and stops at an error. A shader has
//! f32 and i32 and cannot stop. So a program is refused here when its
//! numbers do not fit, when the evaluator would stop on what is already
//! known, or when it holds a check only a running program can decide;
//! nothing is dropped or altered to make it pass (docs/plan.md S6, S7).

mod edges;
mod fits;
mod known;
mod narrow;
mod refused;
mod walk;

pub use refused::{Reason, Refused};
pub use xetal_gpu_xir::Checked;

/// The program in f32 and i32, when it is in the profile; else every
/// reason it is not.
pub fn check(program: &Checked) -> Result<Checked, Refused> {
    let found = walk::reasons(program);
    if !found.is_empty() {
        return Err(Refused::new(found));
    }
    let narrowed = narrow::program(&program.program);
    xetal_gpu_xir::check(narrowed).map_err(|e| Refused::new(vec![Reason::whole(e.0)]))
}

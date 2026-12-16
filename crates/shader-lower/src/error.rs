//! Why a function was not lowered.

use std::fmt;

/// A message for the author of the function, printed as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError(String);

impl LowerError {
    pub(crate) fn new(message: impl Into<String>) -> LowerError {
        LowerError(message.into())
    }
}

impl fmt::Display for LowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LowerError {}

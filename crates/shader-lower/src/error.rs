//! Why a function was not lowered.

use std::fmt;

/// A message for the author of the function, printed as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError {
    message: String,
    request: bool,
}

impl LowerError {
    /// What was asked for makes no sense: a parameter, a name, a file.
    pub(crate) fn request(message: impl Into<String>) -> LowerError {
        LowerError {
            message: message.into(),
            request: true,
        }
    }

    /// The function itself cannot be lowered.
    pub(crate) fn program(message: String) -> LowerError {
        LowerError {
            message,
            request: false,
        }
    }

    /// Whether the request is at fault, not the X_eTaL.
    pub fn is_request(&self) -> bool {
        self.request
    }
}

impl fmt::Display for LowerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for LowerError {}

//! Why a program is not in the profile.

use std::fmt;

/// One reason, and the value of the lowered program it is about (as
/// `%sel`; empty when it is about the whole).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason {
    pub value: String,
    pub message: String,
}

impl Reason {
    pub(crate) fn whole(message: String) -> Reason {
        Reason {
            value: String::new(),
            message,
        }
    }
}

/// Every reason found, at least one; printed one a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub reasons: Vec<Reason>,
}

impl Refused {
    /// The reasons in order, one said of several values kept once.
    pub(crate) fn new(found: Vec<Reason>) -> Refused {
        let mut reasons: Vec<Reason> = Vec::new();
        for reason in found {
            if reasons.iter().all(|r| r.message != reason.message) {
                reasons.push(reason);
            }
        }
        Refused { reasons }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, Reason { value, message }) in self.reasons.iter().enumerate() {
            let line = if i == 0 { "" } else { "\n" };
            let place = if value.is_empty() {
                String::new()
            } else {
                format!("%{value}: ")
            };
            write!(f, "{line}{place}{message}")?;
        }
        Ok(())
    }
}

impl std::error::Error for Refused {}

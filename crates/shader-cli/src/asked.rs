//! The function a command is asked about.

use shader_lower::{LowerError, lower, parameters};
use shader_profile::Checked;

use crate::cli::Function;

/// A command that did not do what it was asked.
#[derive(Debug, Default)]
pub(crate) struct Failed {
    pub message: String,
    /// 1 when the X_eTaL is at fault, 2 when the command is.
    pub code: u8,
    /// What it printed before.
    pub so_far: String,
}

impl Failed {
    pub fn program(message: String) -> Failed {
        Failed {
            message,
            code: 1,
            ..Failed::default()
        }
    }

    pub fn command(message: String) -> Failed {
        Failed {
            message,
            code: 2,
            ..Failed::default()
        }
    }
}

impl From<LowerError> for Failed {
    fn from(e: LowerError) -> Failed {
        match e.is_request() {
            true => Failed::command(e.to_string()),
            false => Failed::program(e.to_string()),
        }
    }
}

impl Function {
    /// The function as a program of the shader profile. Each reason it
    /// is not one is a line beginning with the file and the function.
    pub fn program(&self) -> Result<Checked, Failed> {
        let lowered = lower(&self.file, &self.function, &parameters(&self.params)?)?;
        shader_profile::check(&lowered).map_err(|refused| {
            let reasons = refused.to_string();
            let lines: Vec<String> = reasons.lines().map(|line| self.says(line)).collect();
            Failed::program(lines.join("\n"))
        })
    }

    /// `text`, after the file and the function it is about.
    pub fn says(&self, text: impl std::fmt::Display) -> String {
        format!("{}: {}: {text}", self.file.display(), self.function)
    }
}

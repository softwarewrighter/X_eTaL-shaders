//! `xetal-shader`: whether an X_eTaL function can be a shader, the WGSL
//! it becomes, and how it got there. main.rs only prints.

mod asked;
mod cli;
mod commands;
mod table;
mod version;

pub use cli::Cli;

/// What a command prints, and its exit code: 0, 1 when the X_eTaL is at
/// fault, 2 when the command is.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub stdout: String,
    pub stderr: String,
    pub code: u8,
}

pub fn run(cli: &Cli) -> Outcome {
    commands::run(&cli.command).unwrap_or_else(|e| Outcome {
        stdout: e.so_far,
        stderr: format!("{}\n", e.message),
        code: e.code,
    })
}

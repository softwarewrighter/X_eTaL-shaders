//! The `xetal-shader` command.

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    // clap answers --help and --version, and exits 2 for a wrong command
    let outcome = shader_cli::run(&shader_cli::Cli::parse());
    // a closed pipe (`| head`) is not an error worth a message
    let _ = std::io::stdout().write_all(outcome.stdout.as_bytes());
    let _ = std::io::stderr().write_all(outcome.stderr.as_bytes());
    ExitCode::from(outcome.code)
}

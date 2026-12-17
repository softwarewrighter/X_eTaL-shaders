//! The command line.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::version::VERSION;

/// Shaders written in X_eTaL: check a function, compile it to WGSL, see
/// what it became.
#[derive(Debug, Parser)]
#[command(name = "xetal-shader", version = VERSION, long_version = VERSION, after_long_help = include_str!("cli_help.txt"))]
pub struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Say whether a function can be a shader, and every reason it cannot
    Check(Function),
    /// Write a function as a shader
    Compile {
        #[command(flatten)]
        function: Function,
        /// The shading language: wgsl
        #[arg(long, default_value = "wgsl")]
        target: String,
        /// The file to write (default: print it)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Show what a function became: its types, or with --ir every value
    Inspect {
        #[command(flatten)]
        function: Function,
        /// Each value of the lowered program beside its WGSL
        #[arg(long)]
        ir: bool,
    },
}

/// A function of a library, for parameters of these shapes.
#[derive(Debug, Args)]
pub(crate) struct Function {
    /// The X_eTaL library (.xtl) the function is in
    pub file: PathBuf,
    /// The function, as the library exports it: l_ambert or l:l_ambert
    #[arg(long, value_name = "NAME")]
    pub function: String,
    /// Its parameters in order, as "n:3 m:4x4 t: i:int b:bool"
    #[arg(long, value_name = "PARAMS")]
    pub params: String,
}

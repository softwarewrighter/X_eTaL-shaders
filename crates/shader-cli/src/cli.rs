//! The command line.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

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
    Check(Named),
    /// Write a function as a shader
    Compile {
        #[command(flatten)]
        function: Function,
        /// A whole module for this interface (flat-v1, or a .xtln file);
        /// --out is then a directory for its three files
        #[arg(long, value_name = "NAME")]
        interface: Option<String>,
        /// With --interface: the function of the fragment stage
        #[arg(long, value_name = "NAME")]
        fragment: Option<String>,
        /// With --interface: the function of the vertex stage (not yet)
        #[arg(long, value_name = "NAME")]
        vertex: Option<String>,
        /// The shading language: wgsl
        #[arg(long, default_value = "wgsl")]
        target: String,
        /// The file to write, or with --interface the directory (default: print it)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Show what a function became: its types, or with --ir every value
    Inspect {
        #[command(flatten)]
        function: Named,
        /// Each value of the lowered program beside its WGSL
        #[arg(long)]
        ir: bool,
    },
}

/// A function of a library, for parameters of these shapes.
#[derive(Debug, Clone, Args)]
pub(crate) struct Named {
    /// The X_eTaL library (.xtl) the function is in
    pub file: PathBuf,
    /// The function, as the library exports it: l_ambert or l:l_ambert
    #[arg(long, value_name = "NAME")]
    pub function: String,
    /// Its parameters in order, as "n:3 m:4x4 t: i:int b:bool"
    #[arg(long, value_name = "PARAMS")]
    pub params: String,
}

impl From<&Named> for Function {
    fn from(named: &Named) -> Function {
        Function {
            file: named.file.clone(),
            function: Some(named.function.clone()),
            params: Some(named.params.clone()),
        }
    }
}

/// As [`Named`], the function and its parameters given by --interface
/// and --fragment instead, when they are.
#[derive(Debug, Clone, Args)]
pub(crate) struct Function {
    /// The X_eTaL library (.xtl) the function is in
    pub file: PathBuf,
    /// The function, as the library exports it: l_ambert or l:l_ambert
    /// (not with --interface)
    #[arg(long, value_name = "NAME")]
    pub function: Option<String>,
    /// Its parameters in order, as "n:3 m:4x4 t: i:int b:bool" (not with
    /// --interface)
    #[arg(long, value_name = "PARAMS")]
    pub params: Option<String>,
}

/// What --version prints: version, copyright, license, repository, then
/// the build's host, commit and time (from build.rs).
pub(crate) const VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "\nCopyright (c) 2026 Michael A Wright\nMIT License\nRepository: ",
    env!("CARGO_PKG_REPOSITORY"),
    "\n\nBuild Information:\n  Host: ",
    env!("BUILD_HOST"),
    "\n  Commit: ",
    env!("GIT_HASH"),
    "\n  Timestamp: ",
    env!("BUILD_TIMESTAMP")
);

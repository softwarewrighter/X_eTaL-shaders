//! `shader-live LIBRARY TEMPLATE OUT BUILD`: write the live page.
//! scripts/build-pages.sh runs it.

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<String>>()) {
        Ok(said) => {
            println!("{said}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("shader-live: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, Box<dyn Error>> {
    let [library, template, out, build] = args else {
        return Err("usage: shader-live LIBRARY TEMPLATE OUT BUILD".into());
    };
    let demos = shader_live::demos(Path::new(library))?;
    let text = shader_live::page(&std::fs::read_to_string(template)?, &demos, build);
    std::fs::write(out, text)?;
    Ok(format!("{out}: {} shaders", demos.len()))
}

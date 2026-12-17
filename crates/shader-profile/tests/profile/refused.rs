//! Each file of tests/compile-fail holds one function, its parameters
//! (`params:`) and every reason it is refused for (`says:`), exactly.

use std::path::PathBuf;

use shader_lower::{Param, lower};

use crate::case::{Case, cases, root};
use crate::params::param;

pub fn files() -> Vec<PathBuf> {
    let found = std::fs::read_dir(root("tests/compile-fail")).expect("tests/compile-fail");
    let mut files: Vec<PathBuf> = found.map(|f| f.expect("a file").path()).collect();
    files.sort();
    files
}

#[test]
fn each_says_why() {
    let mut wrong = String::new();
    for file in files() {
        let case = cases(&file).remove(0);
        let (says, wanted) = (reasons(&case), case.notes("says"));
        assert!(!wanted.is_empty(), "{} has no `says:` line", file.display());
        if says != wanted {
            wrong += &format!(
                "{}\n  says   {says:#?}\n  wanted {wanted:#?}\n",
                file.display()
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

fn reasons(case: &Case) -> Vec<String> {
    let types: Vec<Param> = case.notes("params")[0].split(' ').map(param).collect();
    let before = format!("{}: {}: ", case.file.display(), case.function);
    let said = match lower(&case.file, &case.function, &types) {
        Err(e) => e.to_string().replace(&before, ""),
        Ok(program) => match shader_profile::check(&program) {
            Err(e) => e.to_string(),
            Ok(_) => return Vec::new(),
        },
    };
    said.lines().map(str::to_string).collect()
}

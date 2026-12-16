//! docs/shader-profile.md and the tests name each other: the last cell
//! of every table row is a test, and every test is in some row.

use std::collections::BTreeSet;

use crate::case::{cases, root};
use crate::refused;

#[test]
fn every_line_has_a_test_and_every_test_a_line() {
    let named = named_in_the_document();
    let mut tests: BTreeSet<String> = BTreeSet::new();
    tests.extend(
        cases(&root("tests/profile/Profile.xtl"))
            .into_iter()
            .map(|c| c.function),
    );
    for file in refused::files() {
        tests.insert(
            file.file_stem()
                .expect("a name")
                .to_string_lossy()
                .into_owned(),
        );
    }
    let unknown: Vec<_> = named.difference(&tests).collect();
    let missing: Vec<_> = tests.difference(&named).collect();
    assert!(
        unknown.is_empty(),
        "in the document, with no test: {unknown:?}"
    );
    assert!(missing.is_empty(), "tests no line names: {missing:?}");
}

/// The names in backquotes in each row's last cell; a row with none fails.
fn named_in_the_document() -> BTreeSet<String> {
    let text = std::fs::read_to_string(root("docs/shader-profile.md")).expect("the document");
    let mut named = BTreeSet::new();
    let mut header = true;
    for line in text.lines() {
        if !line.starts_with('|') {
            header = true;
        } else if line.starts_with("| -") {
            header = false;
        } else if !header {
            let cell = line
                .trim_end_matches([' ', '|'])
                .rsplit(" | ")
                .next()
                .expect("a cell");
            let names: Vec<&str> = cell.split('`').skip(1).step_by(2).collect();
            assert!(!names.is_empty(), "no test: {line}");
            named.extend(names.into_iter().map(str::to_string));
        }
    }
    assert!(!named.is_empty(), "the document has no tables");
    named
}

//! The X_eTaL files the tests read: tests/profile and tests/compile-fail.

use std::path::{Path, PathBuf};

/// One function to try: its name, and its notes `## KEY: TEXT`.
pub struct Case {
    pub file: PathBuf,
    pub function: String,
    notes: Vec<(String, String)>,
}

impl Case {
    pub fn notes(&self, key: &str) -> Vec<&str> {
        let wanted = self.notes.iter().filter(|(k, _)| k == key);
        wanted.map(|(_, text)| text.as_str()).collect()
    }
}

pub fn root(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path)
}

/// Each function a library file exports, with the notes above it.
pub fn cases(file: &Path) -> Vec<Case> {
    let text = std::fs::read_to_string(file).expect("a readable file");
    let (mut found, mut notes) = (Vec::new(), Vec::new());
    for line in text.lines() {
        if let Some((key, note)) = line.strip_prefix("## ").and_then(|l| l.split_once(": ")) {
            notes.push((key.to_string(), note.to_string()));
        } else if let Some((name, _)) = line.strip_prefix("l:").and_then(|l| l.split_once(" :=")) {
            found.push(Case {
                file: file.to_path_buf(),
                function: name.to_string(),
                notes: std::mem::take(&mut notes),
            });
        }
    }
    found
}

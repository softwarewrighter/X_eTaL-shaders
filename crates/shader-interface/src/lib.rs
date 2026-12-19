//! A versioned shader interface (docs/plan.md S10): what a pipeline
//! gives each stage and expects back, read from `interfaces/NAME.xtln`
//! by X_eTaL's own `.xtln` reader. The format is interfaces/README.md.

mod fields;
mod slot;

use std::fmt;
use std::path::Path;

pub use slot::{Slot, SlotType};

use fields::Object;

/// The interfaces this build knows by name.
const BUILT_IN: &[(&str, &str)] = &[("flat-v1", include_str!("../../../interfaces/flat-v1.xtln"))];

/// What is wrong with an interface, or with asking for one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceError(pub String);

impl fmt::Display for InterfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for InterfaceError {}

/// One interface: two stages, the values between them, the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub version: u32,
    pub vertex_entry: String,
    pub fragment_entry: String,
    /// What the vertex buffer gives the vertex stage.
    pub vertex_in: Vec<Slot>,
    /// The vertex input that is the position in clip space.
    pub position: String,
    /// What the vertex stage gives the fragment stage.
    pub varying: Vec<Slot>,
    /// What the fragment stage gives the color target.
    pub fragment_out: Slot,
}

/// `asked`: a file ending in `.xtln`, or the name of a built-in one.
pub fn load(asked: &str) -> Result<Interface, InterfaceError> {
    if asked.ends_with(".xtln") {
        let text = std::fs::read_to_string(Path::new(asked))
            .map_err(|e| InterfaceError(format!("cannot read {asked}: {e}")))?;
        return read(&text).map_err(|e| InterfaceError(format!("{asked}: {e}")));
    }
    match BUILT_IN.iter().find(|(name, _)| *name == asked) {
        Some((_, text)) => read(text),
        None => {
            let known: Vec<&str> = BUILT_IN.iter().map(|(name, _)| *name).collect();
            Err(InterfaceError(format!(
                "no interface `{asked}`: there is {}, or give a file ending in .xtln",
                known.join(", ")
            )))
        }
    }
}

/// An interface from the text of a `.xtln` file.
pub fn read(text: &str) -> Result<Interface, InterfaceError> {
    let document = xetal_xtln::read(text).map_err(|e| InterfaceError(e.to_string()))?;
    let top = Object::document(&document);
    let entries = top.object("entries")?;
    let fragment_out = top.object("fragmentOut")?;
    let interface = Interface {
        name: top.text("name")?,
        version: top.number("version")?,
        vertex_entry: entries.text("vertex")?,
        fragment_entry: entries.text("fragment")?,
        vertex_in: slot::table(&top, "vertexIn")?,
        position: top.text("position")?,
        varying: slot::table(&top, "varying")?,
        fragment_out: Slot {
            name: "color".to_string(),
            location: fragment_out.number("location")?,
            ty: SlotType::parse(&fragment_out.text("type")?)?,
        },
    };
    slot::consistent(&interface)?;
    Ok(interface)
}

/// A text: a vector of Chars.
fn text(data: &xetal_xtln::Data) -> Option<String> {
    let xetal_xtln::Data::Array(a) = data else {
        return None;
    };
    let chars = a.items.iter().map(|item| match item {
        xetal_xtln::Atom::Char(c) => Some(*c),
        _ => None,
    });
    chars
        .collect::<Option<String>>()
        .filter(|_| a.shape.len() == 1)
}

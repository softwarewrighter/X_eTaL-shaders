//! A value given to or by a stage, at a location, of a WGSL type.

use shader_lower::{Param, Scalar};

use xetal_xtln::Atom;

use crate::fields::Object;
use crate::{Interface, InterfaceError};

/// The types a location may have: one number, or a vector of 2 to 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotType {
    /// "f32" or "i32"
    pub scalar: &'static str,
    /// 1 for one number
    pub len: usize,
}

impl SlotType {
    pub fn parse(text: &str) -> Result<SlotType, InterfaceError> {
        let (len, scalar) = match text.strip_prefix("vec").and_then(|t| t.split_once('<')) {
            Some((n, rest)) => (n.parse().unwrap_or(0), rest.strip_suffix('>').unwrap_or("")),
            None => (1, text),
        };
        let scalar = ["f32", "i32"].into_iter().find(|s| *s == scalar);
        match scalar {
            Some(scalar) if (1..=4).contains(&len) && (len == 1) == !text.starts_with("vec") => {
                Ok(SlotType { scalar, len })
            }
            _ => Err(InterfaceError(format!(
                "`{text}` is not a type a location may have here: f32 or i32, or vec2 to vec4 of them"
            ))),
        }
    }

    /// As WGSL writes it.
    pub fn name(&self) -> String {
        match self.len {
            1 => self.scalar.to_string(),
            n => format!("vec{n}<{}>", self.scalar),
        }
    }

    /// The parameter an X_eTaL function is given for it.
    pub fn param(&self, name: &str) -> Param {
        let scalar = if self.scalar == "i32" {
            Scalar::I64
        } else {
            Scalar::F64
        };
        let shape: &[usize] = if self.len == 1 { &[] } else { &[self.len] };
        Param::new(name, scalar, shape)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub name: String,
    pub location: u32,
    pub ty: SlotType,
}

/// A table (XN8) of the columns name, location and type.
pub(crate) fn table(top: &Object, name: &str) -> Result<Vec<Slot>, InterfaceError> {
    let table = top.object(name)?;
    let texts = |column| table.column(column, boxed_text, "a column of texts");
    let numbers = table.column(
        "location",
        number,
        "a column of whole numbers of at least 0",
    );
    let (names, locations, types) = (texts("name")?, numbers?, texts("type")?);
    if names.len() != locations.len() || names.len() != types.len() {
        return Err(InterfaceError(format!(
            "the columns of `{name}` differ in length"
        )));
    }
    let slot = |((name, location), ty): ((String, u32), String)| {
        SlotType::parse(&ty).map(|ty| Slot { name, location, ty })
    };
    names
        .into_iter()
        .zip(locations)
        .zip(types)
        .map(slot)
        .collect()
}

/// Names and locations once each; the position a vector of Floats;
/// each value between the stages a vertex input of its name and type,
/// which the default vertex stage copies.
pub(crate) fn consistent(interface: &Interface) -> Result<(), InterfaceError> {
    for (what, slots) in [
        ("vertexIn", &interface.vertex_in),
        ("varying", &interface.varying),
    ] {
        for (i, slot) in slots.iter().enumerate() {
            let again = slots[..i]
                .iter()
                .find(|s| s.name == slot.name || s.location == slot.location);
            if let Some(other) = again {
                return Err(InterfaceError(format!(
                    "`{what}` has `{}` and `{}` with one name or location",
                    other.name, slot.name
                )));
            }
        }
    }
    let input = |name: &str| interface.vertex_in.iter().find(|s| s.name == name);
    match input(&interface.position) {
        Some(p) if p.ty.scalar == "f32" && p.ty.len > 1 => {}
        _ => {
            return Err(InterfaceError(format!(
                "the position `{}` is not a vertex input of vec2, vec3 or vec4 of f32",
                interface.position
            )));
        }
    }
    match interface
        .varying
        .iter()
        .find(|v| input(&v.name).is_none_or(|i| i.ty != v.ty))
    {
        Some(v) => Err(InterfaceError(format!(
            "`{}` between the stages is not a vertex input of that name and type, which the default vertex stage would copy",
            v.name
        ))),
        None => Ok(()),
    }
}

/// A text in a column: a box holding it.
fn boxed_text(item: &Atom) -> Option<String> {
    match item {
        Atom::Box(inside) => crate::text(inside),
        _ => None,
    }
}

fn number(item: &Atom) -> Option<u32> {
    match item {
        Atom::Int(n) => u32::try_from(*n).ok(),
        _ => None,
    }
}

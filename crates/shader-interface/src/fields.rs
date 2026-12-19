//! Named values of a `.xtln` document: its entries, or an object's
//! fields (a tuple of ("name", value) pairs, XN7).

use xetal_xtln::{Atom, Data, Document};

pub(crate) use crate::text;

use crate::InterfaceError;

/// Names and values, and what they are part of (for messages).
pub(crate) struct Object<'a> {
    within: String,
    fields: Vec<(String, &'a Data)>,
}

impl<'a> Object<'a> {
    pub fn document(document: &'a Document) -> Object<'a> {
        let fields = document.entries.iter().map(|e| (e.name.clone(), &e.value));
        Object {
            within: "the file".to_string(),
            fields: fields.collect(),
        }
    }

    fn get(&self, name: &str) -> Result<&'a Data, InterfaceError> {
        let found = self.fields.iter().find(|(n, _)| n == name);
        let missing = || InterfaceError(format!("{} has no `{name}`", self.within));
        found.map(|(_, value)| *value).ok_or_else(missing)
    }

    fn wrong(&self, name: &str, wanted: &str) -> InterfaceError {
        InterfaceError(format!("`{name}` of {} is not {wanted}", self.within))
    }

    pub fn object(&self, name: &str) -> Result<Object<'a>, InterfaceError> {
        let Data::Tuple(parts) = self.get(name)? else {
            return Err(self.wrong(name, "an object (a tuple of (\"name\", value) pairs)"));
        };
        let field = |part: &'a Data| match part {
            Data::Tuple(pair) if pair.len() == 2 => text(&pair[0]).map(|n| (n, &pair[1])),
            _ => None,
        };
        let fields: Option<Vec<(String, &Data)>> = parts.iter().map(field).collect();
        let fields = fields
            .ok_or_else(|| self.wrong(name, "an object (a tuple of (\"name\", value) pairs)"))?;
        Ok(Object {
            within: format!("`{name}`"),
            fields,
        })
    }

    pub fn text(&self, name: &str) -> Result<String, InterfaceError> {
        text(self.get(name)?).ok_or_else(|| self.wrong(name, "a text"))
    }

    pub fn number<N: TryFrom<i64>>(&self, name: &str) -> Result<N, InterfaceError> {
        let n = match self.get(name)? {
            Data::Scalar(Atom::Int(n)) => N::try_from(*n).ok(),
            _ => None,
        };
        n.ok_or_else(|| self.wrong(name, "a whole number of at least 0"))
    }

    /// A column: a vector, each item read by `item`.
    pub fn column<T>(
        &self,
        name: &str,
        item: impl Fn(&Atom) -> Option<T>,
        wanted: &str,
    ) -> Result<Vec<T>, InterfaceError> {
        let items = match self.get(name)? {
            Data::Array(a) if a.shape.len() == 1 => a.items.iter().map(item).collect(),
            _ => None,
        };
        items.ok_or_else(|| self.wrong(name, wanted))
    }
}

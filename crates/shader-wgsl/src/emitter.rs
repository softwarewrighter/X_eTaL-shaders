//! The function: which values are written once, which are named, and
//! in what order.

use std::collections::BTreeMap;

use wgsl_text::{Expr, Form, Names, Type};
use xetal_gpu_xir::Checked;
use xetal_gpu_xir::ir::{Op, ValueId};

use crate::origin::{Origin, origins};
use crate::{EmitError, Function};

/// The longest text written inside another expression.
const SHORT: usize = 40;

pub(crate) struct Emitter<'a> {
    pub program: &'a Checked,
    pub types: Vec<Type>,
    pub origins: Vec<Vec<Origin>>,
    pub helpers: BTreeMap<String, String>,
    names: Vec<String>,
    /// How often each value's text is asked for.
    uses: Vec<usize>,
    /// Whether an item of it is, so that it needs a name.
    parts: Vec<bool>,
    /// The values written where they are used.
    short: Vec<Option<Expr>>,
}

impl<'a> Emitter<'a> {
    pub fn new(program: &'a Checked) -> Emitter<'a> {
        let n = program.types.len();
        Emitter {
            program,
            types: program.types.iter().map(Type::of).collect(),
            origins: origins(program),
            helpers: BTreeMap::new(),
            names: vec!["unnamed".to_string(); n],
            uses: vec![0; n],
            parts: vec![false; n],
            short: vec![None; n],
        }
    }

    pub fn function(mut self, wanted: &str) -> Result<Function, EmitError> {
        let values = &self.program.program.values;
        let mut names = Names::default();
        let name = names.fresh(wanted);
        let inputs: Vec<usize> = (0..values.len())
            .filter(|i| values[*i].op == Op::Input)
            .collect();
        for i in &inputs {
            self.names[*i] = names.fresh(&values[*i].name);
        }
        let output = self.program.program.outputs[0];
        self.count(output)?;
        let mut written: Vec<(usize, String)> = inputs
            .iter()
            .map(|i| (*i, format!("{}: {}", self.names[*i], self.types[*i].name())))
            .collect();
        let mut body = String::new();
        for (i, value) in values.iter().enumerate() {
            if self.uses[i] == 0 || value.op == Op::Input {
                continue;
            }
            let text = self.render(ValueId(i))?;
            let once = self.uses[i] == 1 && !self.parts[i];
            if once && (text.text().len() <= SHORT || i == output.0) {
                written.push((i, text.text().to_string()));
                self.short[i] = Some(text);
            } else {
                self.names[i] = names.fresh(&value.name);
                let line = format!("let {} = {};", self.names[i], text.text());
                body += &format!("    {line}\n");
                written.push((i, line));
            }
        }
        body += &format!("    return {};\n", self.whole(output).text());
        let head = self.head(&name, &inputs, self.types[output.0]);
        Ok(Function {
            name,
            text: format!("{head} {{\n{body}}}\n"),
            helpers: self.helpers,
            written,
        })
    }

    /// Render once for the counts alone, each value after its users. The
    /// second rendering goes forward: what it counts again was decided.
    fn count(&mut self, output: ValueId) -> Result<(), EmitError> {
        self.whole(output);
        for i in (0..self.uses.len()).rev() {
            if self.uses[i] > 0 && self.program.program.values[i].op != Op::Input {
                self.render(ValueId(i))?;
            }
        }
        Ok(())
    }

    fn head(&self, name: &str, inputs: &[usize], result: Type) -> String {
        let params: Vec<String> = inputs
            .iter()
            .map(|i| format!("{}: {}", self.names[*i], self.types[*i].name()))
            .collect();
        let line = format!("fn {name}({}) -> {}", params.join(", "), result.name());
        if line.len() <= 96 {
            return line;
        }
        format!(
            "fn {name}(\n    {},\n) -> {}",
            params.join(",\n    "),
            result.name()
        )
    }

    /// The whole of a value: where it is used once, its text.
    pub fn whole(&mut self, id: ValueId) -> Expr {
        if let Some(text) = self.constant(id).or_else(|| self.swizzle(id)) {
            return text;
        }
        self.uses[id.0] += 1;
        self.short[id.0]
            .clone()
            .unwrap_or_else(|| Expr::primary(&self.names[id.0]))
    }

    /// Item `i` of a value, read from wherever it comes from.
    pub fn item(&mut self, id: ValueId, i: usize) -> Expr {
        let Origin { root, item } = self.origins[id.0][i];
        if let Some(number) = self.written(root, item) {
            return number;
        }
        match self.types[root.0].form {
            Form::One => self.whole(root),
            _ => self.types[root.0].item(&self.named(root), item),
        }
    }

    /// A value by its name, to take a part of.
    pub fn named(&mut self, id: ValueId) -> Expr {
        self.uses[id.0] += 1;
        self.parts[id.0] = true;
        Expr::primary(&self.names[id.0])
    }
}

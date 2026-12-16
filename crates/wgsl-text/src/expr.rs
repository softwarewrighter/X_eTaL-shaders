//! Expressions as text, and how tightly each binds (the WGSL
//! specification's section 8.19, Operator Precedence).

/// Loosest first. A mix of logical operators, or of comparisons, is
/// not WGSL without parentheses, so neither holds another of its kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Logic,
    Comparison,
    Sum,
    Product,
    Unary,
    Primary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    text: String,
    level: Level,
}

impl Expr {
    /// A name, a call, or anything else no operator can split.
    pub fn primary(text: impl Into<String>) -> Expr {
        Expr {
            text: text.into(),
            level: Level::Primary,
        }
    }

    /// A number as written: a negative one is a minus and a number.
    pub fn number(text: String) -> Expr {
        let level = if text.starts_with('-') {
            Level::Unary
        } else {
            Level::Primary
        };
        Expr { text, level }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// `-a` or `!a`.
    pub fn unary(op: &str, a: &Expr) -> Expr {
        Expr {
            text: format!("{op}{}", a.within(Level::Primary)),
            level: Level::Unary,
        }
    }

    /// `a op b`. `a - (b - c)` keeps its parentheses, and so does
    /// `a + (b + c)`: the order of X_eTaL's arithmetic is written out.
    pub fn binary(op: &str, a: &Expr, b: &Expr) -> Expr {
        let (level, left, right) = match op {
            "*" | "/" | "%" => (Level::Product, Level::Product, Level::Unary),
            "+" | "-" => (Level::Sum, Level::Sum, Level::Product),
            "&&" | "||" => (Level::Logic, Level::Comparison, Level::Comparison),
            "&" | "|" => (Level::Logic, Level::Unary, Level::Unary),
            _ => (Level::Comparison, Level::Sum, Level::Sum),
        };
        Expr {
            text: format!("{} {op} {}", a.within(left), b.within(right)),
            level,
        }
    }

    /// `function(args)`. A comparison before the last argument is put
    /// in parentheses: `f(a < b, c > d)` reads as a template.
    pub fn call(function: &str, args: &[Expr]) -> Expr {
        let last = args.len().saturating_sub(1);
        let level = |i: usize| if i == last { Level::Logic } else { Level::Sum };
        let args: Vec<String> = args
            .iter()
            .enumerate()
            .map(|(i, a)| a.within(level(i)))
            .collect();
        Expr::primary(format!("{function}({})", args.join(", ")))
    }

    fn within(&self, level: Level) -> String {
        if self.level < level {
            format!("({})", self.text)
        } else {
            self.text.clone()
        }
    }
}

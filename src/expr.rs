//! The parser. Parentheses, numbers and symbols; `;` begins a comment that runs to the end of its line.
//! A number is written `-12`, `0.25` or `1/3`, and is kept exactly.
//!
//!     (set name value)                      a variable
//!     (set name (lambda (args) body ...))   a function
//!     (name arg ...)                        a call
//!     'expr                                 (quote expr): the expression itself

use std::fmt;

use crate::number::Fraction;

/// An expression: a number, a symbol, or a list of expressions.
#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Number(Fraction),
    Symbol(String),
    List(Vec<Expr>),
}

/// On one line, as it would be written.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Number(number) => write!(f, "{number}"),
            Expr::Symbol(symbol) => write!(f, "{symbol}"),
            Expr::List(items) => {
                let items: Vec<String> = items.iter().map(Expr::to_string).collect();
                write!(f, "({})", items.join(" "))
            }
        }
    }
}

/// What a text says, parsed: its expressions, in the order they were written.
pub struct Program {
    pub forms: Vec<Expr>,
}

/// Where a text could not be read, and why.
#[derive(Debug)]
pub struct ParseError {
    line: usize,
    column: usize,
    what: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}, column {}: {}", self.line, self.column, self.what)
    }
}

/// A list still being read: its items so far, how many `'` wait for the next item, and where it was opened.
struct Open {
    items: Vec<Expr>,
    quotes: usize,
    line: usize,
    column: usize,
}

impl Open {
    fn at(line: usize, column: usize) -> Open {
        Open { items: Vec::new(), quotes: 0, line, column }
    }

    /// Add an item, inside a `(quote ...)` for each `'` that was waiting for it.
    fn push(&mut self, mut expr: Expr) {
        for _ in 0..std::mem::take(&mut self.quotes) {
            expr = Expr::List(vec![Expr::Symbol("quote".into()), expr]);
        }
        self.items.push(expr);
    }
}

/// A text, read as a program. `'x` is read as `(quote x)`: the expression itself, not what it comes to.
pub fn parse(text: &str) -> Result<Program, ParseError> {
    let error = |line, column, what| ParseError { line, column, what };
    // The lists still open, innermost last. The first is the program itself.
    let mut open = vec![Open::at(0, 0)];
    let mut chars = text.chars().peekable();
    let (mut line, mut column) = (1, 0);
    while let Some(c) = chars.next() {
        column += 1;
        let innermost = open.last_mut().expect("the program itself is always open");
        match c {
            '\n' => (line, column) = (line + 1, 0),
            c if c.is_whitespace() => {}
            ';' => while chars.next_if(|&c| c != '\n').is_some() {},
            '\'' => innermost.quotes += 1,
            '(' => open.push(Open::at(line, column)),
            ')' => {
                let closed = open.pop().expect("the program itself is always open");
                if closed.quotes > 0 {
                    return Err(error(line, column, "a `'` with nothing after it"));
                }
                let Some(outer) = open.last_mut() else {
                    return Err(error(line, column, "a `)` with no `(` before it"));
                };
                outer.push(Expr::List(closed.items));
            }
            c => {
                let mut atom = String::from(c);
                while let Some(c) = chars.next_if(|&c| !c.is_whitespace() && !matches!(c, '(' | ')' | ';')) {
                    atom.push(c);
                    column += 1;
                }
                // What begins as a number is one, or is a mistake: it is never taken for a name.
                let digit = |at: usize| atom.as_bytes().get(at).is_some_and(u8::is_ascii_digit);
                let numeric = digit(0) || (atom.starts_with('-') && digit(1));
                innermost.push(match Fraction::parse(&atom) {
                    Some(number) => Expr::Number(number),
                    None if numeric => {
                        return Err(error(line, column, "a number that cannot be read, or is too long to keep"));
                    }
                    None => Expr::Symbol(atom),
                });
            }
        }
    }
    let program = open.pop().expect("the program itself is always open");
    if !open.is_empty() {
        return Err(error(program.line, program.column, "a `(` that is never closed"));
    }
    if program.quotes > 0 {
        return Err(error(line, column, "a `'` with nothing after it"));
    }
    Ok(Program { forms: program.items })
}

/// Whether an expression sets a name to a function: `(set name (lambda ...))`.
pub fn is_function(form: &Expr) -> bool {
    let Expr::List(items) = form else {
        return false;
    };
    let [Expr::Symbol(set), Expr::Symbol(_), Expr::List(value)] = items.as_slice() else {
        return false;
    };
    set == "set" && matches!(value.first(), Some(Expr::Symbol(lambda)) if lambda == "lambda")
}

/// A program as a tree: functions first, then the rest in the order written. Each expression is the name of
/// what it applies, with its arguments under it, a row each.
pub fn graph(program: &Program) -> String {
    let (functions, rest): (Vec<&Expr>, Vec<&Expr>) = program.forms.iter().partition(|f| is_function(f));
    let mut text = String::new();
    for form in functions.into_iter().chain(rest) {
        tree(form, 0, &mut text);
    }
    text
}

pub fn tree(expr: &Expr, depth: usize, text: &mut String) {
    let indent = "  ".repeat(depth);
    let Expr::List(items) = expr else {
        *text += &format!("{indent}{expr}\n");
        return;
    };
    match items.split_first() {
        None => *text += &format!("{indent}()\n"),
        Some((Expr::Symbol(name), arguments)) => {
            *text += &format!("{indent}{name}\n");
            let mut arguments = arguments.iter();
            // A lambda's first argument is its list of parameters, and what is quoted is an expression kept as
            // it is. Neither is a call: each stays on one row.
            if (name == "lambda" || name == "quote")
                && let Some(parameters) = arguments.next()
            {
                *text += &format!("{indent}  {parameters}\n");
            }
            for argument in arguments {
                tree(argument, depth + 1, text);
            }
        }
        // What is applied is not a name: its parts are listed under a bare pair of parentheses.
        Some(_) => {
            *text += &format!("{indent}()\n");
            for item in items {
                tree(item, depth + 1, text);
            }
        }
    }
}

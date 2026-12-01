//! Bangscript said on a page, as a REPL says its lines: a session, its scope growing by what each form says; a text
//! cut into its forms as they are written; and what each came to: an answer, why it could not be said, or a picture.

use std::cell::RefCell;

use crate::expr::Expr;
use crate::lang::{self, Meaning, Scope};
use crate::read::ink::{self, Picture};
use crate::represent::Float32;

/// What is said in: a scope, growing by what each text says, on `Float32`; the forms that said something (`set`,
/// `use`), in order, so that a picture can be lowered after them; and what the last form came to, if anything.
pub struct Session {
    scope: Scope<Float32>,
    cell: RefCell<Float32>,
    said: Vec<Expr>,
    last: Option<Meaning<Float32>>,
}

impl Default for Session {
    /// A session where nothing is said yet: only what the language knows.
    fn default() -> Session {
        Session { scope: Scope::default(), cell: RefCell::new(Float32), said: Vec::new(), last: None }
    }
}

impl Session {
    /// Libraries of `BAG/` used, in order; where one cannot be, the scope as it was, and why.
    pub fn using(&mut self, libraries: &[&str]) -> Result<(), String> {
        self.scope = lang::using(self.scope.clone(), libraries, &self.cell)?;
        let names = libraries.iter().map(|name| Expr::Symbol(name.to_string()));
        self.said.push(Expr::List(std::iter::once(Expr::Symbol("use".into())).chain(names).collect()));
        Ok(())
    }

    /// A text said: each form of it in turn, the scope growing by what each says; the answer the last one's.
    pub fn say(&mut self, text: &str) -> Result<String, String> {
        let program = crate::expr::parse(text).map_err(|e| e.to_string())?;
        let mut answer = String::from("nothing said");
        self.last = None;
        for form in &program.forms {
            let (scope, meaning) = lang::line(form, &self.cell, self.scope.clone())?;
            self.scope = scope;
            answer = match &meaning {
                Some(meaning) => shown(meaning),
                None => {
                    self.said.push(form.clone());
                    said_what(form)
                }
            };
            self.last = meaning;
        }
        Ok(answer)
    }

    /// A form said on a page, and what it came to: where it came to a picture, the picture drawn.
    fn answer(&mut self, form: &str) -> Answer {
        let said = match self.say(form) {
            Ok(said) => said,
            Err(why) => return Answer::Refused(why),
        };
        let Some(meaning) = self.last.take().filter(ink::is_picture) else { return Answer::Said(said) };
        let drawn = crate::expr::parse(form)
            .map_err(|e| e.to_string())
            .and_then(|program| program.forms.last().cloned().ok_or_else(|| "nothing to draw".to_string()))
            .and_then(|expr| ink::drawn(&self.said, &expr, &meaning));
        drawn.map_or_else(Answer::Refused, Answer::Drawn)
    }

    /// What a `% bang:` line says, done: `use` and the libraries, or `fresh`.
    pub fn line(&mut self, said: &str) -> Result<(), String> {
        match said.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["fresh"] => {
                *self = Session::default();
                Ok(())
            }
            ["use", libraries @ ..] if !libraries.is_empty() => self.using(libraries),
            _ => Err("a bang line says `use` and the libraries, or `fresh`".into()),
        }
    }
}

/// A part of a text of bangscript, as it is written: a form, or a remark between forms (`;` to the end of its line).
#[derive(Clone, Debug, PartialEq)]
pub enum Written {
    Form(String),
    Remark(String),
}

/// What a form came to on a page: its answer, why it could not be said, or the picture it drew.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Said(String),
    Refused(String),
    Drawn(Picture),
}

/// A part of a bang block, as it is written, and, for a form, what it came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub written: Written,
    pub answer: Option<Answer>,
}

/// A text of bangscript said in a session, a part at a time.
pub fn said(text: &str, session: &mut Session) -> Vec<Part> {
    as_written(text)
        .into_iter()
        .map(|written| {
            let answer = match &written {
                Written::Form(form) => Some(session.answer(form)),
                Written::Remark(_) => None,
            };
            Part { written, answer }
        })
        .collect()
}

/// A text of bangscript cut into its forms and the remarks between them, each as it is written, its lines and the
/// remarks inside it kept. A form is a list from its `(` to the `)` that closes it, or an atom, with the `'`s before
/// it; one never closed runs to the text's end, and a `)` with no `(` is a form of its own, so that saying them says
/// why.
pub fn as_written(text: &str) -> Vec<Written> {
    let chars: Vec<char> = text.chars().collect();
    let line_end = |k: usize| (k..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len());
    let mut written = Vec::new();
    let mut k = 0;
    while k < chars.len() {
        let from = k;
        if chars[k].is_whitespace() {
            k += 1;
            continue;
        }
        if chars[k] == ';' {
            k = line_end(k);
            written.push(Written::Remark(chars[from..k].iter().collect::<String>().trim_end().into()));
            continue;
        }
        while chars.get(k) == Some(&'\'') {
            k += 1;
        }
        if chars.get(k) == Some(&'(') {
            let mut depth = 0usize;
            while k < chars.len() {
                match chars[k] {
                    ';' => k = line_end(k) - 1,
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                k += 1;
                if depth == 0 {
                    break;
                }
            }
        } else {
            k += chars[k..].iter().take_while(|c| !c.is_whitespace() && !matches!(c, '(' | ')' | ';')).count().max(1);
        }
        written.push(Written::Form(chars[from..k].iter().collect::<String>().trim_end().into()));
    }
    written
}

/// What a line that says something said: the name it set, or the libraries it used.
fn said_what(form: &Expr) -> String {
    match form {
        Expr::List(items) => match items.as_slice() {
            [Expr::Symbol(set), Expr::Symbol(name), _] if set == "set" => format!("{name} is said"),
            [_, libraries @ ..] => format!("{} used", libraries.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(" ")),
            _ => "said".into(),
        },
        _ => "said".into(),
    }
}

/// A meaning as it is answered: a number as said, exactly, or as the f32 it is; a truth yes or no; a list or a
/// record as it would be said; a function by what it takes.
pub fn shown(meaning: &Meaning<Float32>) -> String {
    match meaning {
        Meaning::Known(k) => k.to_string(),
        Meaning::Number(n) => n.to_string(),
        Meaning::Truth(t) | Meaning::Holds(t) => if *t { "yes" } else { "no" }.into(),
        Meaning::Nothing => "nothing".into(),
        Meaning::List(items) => format!("(list{})", items.iter().map(|m| format!(" {}", shown(m))).collect::<String>()),
        Meaning::Record(fields) => format!("(record{})", fields.iter().map(|(k, v)| format!(" ({k} {})", shown(v))).collect::<String>()),
        Meaning::Function(f) => format!("a function of ({})", f.names().join(" ")),
        Meaning::Refused(why) => format!("refused: {why}"),
        Meaning::Written(arrow) => format!("a function written, of {} numbers", arrow.inputs().len()),
    }
}

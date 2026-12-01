//! Bangscript, the language programs, rules and looks are said in: what its texts mean, and how a program
//! comes to be an arrow.
//!
//! A text is evaluated in a representation (`eval`). Lowering is evaluating in the writer: names and functions
//! are a program's way of saying an arrow, and none is left in one. A program may `use` a library (`library`),
//! which is a text of the language that says names.

mod eval;
mod forms;
mod held;
mod known;

mod library;
mod repeat;
mod written;

use std::cell::RefCell;

pub use eval::{Meaning, Scope, apply, function, meaning, number, said_back};

use crate::arrow::{Arrow, Representation, Value};
use crate::expr::{Expr, Program};
use crate::writer::Writer;

/// A program, lowered to an arrow. Names do not survive it: each `(set name value)` says what a name stands for
/// from there on, each `(use library)` says the names a library says, a function that is applied is its body
/// with its names standing for what it was applied to, and what is left is a line of operations on numbers.
///
/// If the program's one expression beside what it says at its top is a `lambda`, its names are the arrow's
/// inputs, and it may have several bodies: the arrow gives what each comes to. Otherwise the arrow takes
/// nothing, and gives what each expression comes to. A list comes to each of its values, in order.
pub fn lower(program: &Program) -> Result<Arrow, String> {
    let gives: Vec<&Expr> = program.forms.iter().filter(|form| !is_said(form)).collect();
    let function = match gives.as_slice() {
        [] => return Err("a program gives something: an expression beside its sets".into()),
        [one] => eval::lambda(one)?,
        _ => None,
    };
    let names = function.as_ref().map_or(Vec::new(), |(names, _)| names.clone());
    let writer = RefCell::new(writer(&names));
    let mut scope = said(&program.forms, &writer, Scope::default())?;
    let bodies: Vec<&Expr> = match function {
        Some((_, bodies)) => {
            scope = inputs(&names, &writer, scope);
            bodies.iter().collect()
        }
        None => gives,
    };
    let mut outputs = Vec::new();
    for body in bodies {
        give(body, eval::value(body, &writer, &scope)?, &writer, &mut outputs)?;
    }
    Ok(writer.into_inner().finish(&outputs))
}

/// An expression over some names, lowered to the arrow whose inputs are those names, in order.
pub fn over(names: &[String], body: &Expr) -> Result<Arrow, String> {
    over_all(names, std::slice::from_ref(body))
}

/// Some expressions over some names, lowered to the arrow from those names that gives what each comes to.
pub fn over_all(names: &[String], bodies: &[Expr]) -> Result<Arrow, String> {
    let writer = RefCell::new(writer(names));
    let scope = inputs(names, &writer, Scope::default());
    let mut outputs = Vec::new();
    for body in bodies {
        give(body, eval::value(body, &writer, &scope)?, &writer, &mut outputs)?;
    }
    Ok(writer.into_inner().finish(&outputs))
}

/// What some libraries say, in order, in a representation, after what a scope already says: the names a
/// function of theirs is called among. The scope may give names of its caller's, such as the engine's, for the
/// libraries to use.
pub fn using<R: Representation>(scope: Scope<R>, names: &[&str], r: &RefCell<R>) -> Result<Scope<R>, String> {
    let mut scope = scope;
    for name in names {
        scope = used(name, r, scope)?;
    }
    Ok(scope)
}

/// A function some names say, applied to what is given it, in a representation.
pub fn call<R: Representation>(scope: &Scope<R>, name: &str, given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    let function = scope.get(name).ok_or_else(|| format!("`{name}` is not said"))?;
    apply(&Expr::Symbol(name.to_string()), function, given, r)
}

/// The value a library says a name stands for, as it is written: `(set name value)`.
pub fn library_said(library: &str, name: &str) -> Option<String> {
    let program = library::parsed(library).ok()?;
    program.forms.iter().find_map(|form| match form {
        Expr::List(items) if matches!(&items[..], [Expr::Symbol(set), Expr::Symbol(said), _] if set == "set" && said == name) => {
            Some(items[2].to_string())
        }
        _ => None,
    })
}

/// One line of a text, said after a scope: where it says something (`(set name value)`, `(use library ...)`), the
/// scope it leaves and nothing; else the scope as it was, and what the line means. What a REPL says a line by.
pub fn line<R: Representation>(form: &Expr, r: &RefCell<R>, scope: Scope<R>) -> Result<(Scope<R>, Option<Meaning<R>>), String> {
    match is_said(form) {
        true => Ok((said(std::slice::from_ref(form), r, scope)?, None)),
        false => {
            let meaning = eval::meaning(form, r, &scope)?;
            Ok((scope, Some(meaning)))
        }
    }
}

/// Whether a form is said at the top of a text rather than given: `(set name value)` or `(use library ...)`.
fn is_said(form: &Expr) -> bool {
    matches!(form, Expr::List(items) if matches!(items.first(), Some(Expr::Symbol(head)) if head == "set" || head == "use"))
}

/// What the top of a text says, in order, after what a scope already says.
fn said<R: Representation>(forms: &[Expr], r: &RefCell<R>, mut scope: Scope<R>) -> Result<Scope<R>, String> {
    for form in forms.iter().filter(|form| is_said(form)) {
        let Expr::List(items) = form else { unreachable!("what is said is a list") };
        match items.as_slice() {
            [Expr::Symbol(head), Expr::Symbol(name), value] if head == "set" => {
                if scope.get(name).is_some() {
                    return Err(format!("`{form}`: `{name}` is said already, and a name is said once"));
                }
                let meaning = eval::meaning(value, r, &scope)?;
                scope = scope.with(name, meaning);
            }
            [Expr::Symbol(head), ..] if head == "set" => return Err(format!("`{form}` is not (set name value)")),
            [_, libraries @ ..] if !libraries.is_empty() => {
                for library in libraries {
                    let Expr::Symbol(name) = library else {
                        return Err(format!("`{library}` in `{form}` is not the name of a library"));
                    };
                    scope = used(name, r, scope)?;
                }
            }
            _ => return Err(format!("`{form}` is not (use library ...)")),
        }
    }
    Ok(scope)
}

/// What a library says, after what a scope already says; nothing more, where it was used already. A library's use
/// is kept in the scope under a name no text can say, `(use name)`.
fn used<R: Representation>(name: &str, r: &RefCell<R>, scope: Scope<R>) -> Result<Scope<R>, String> {
    let mark = format!("(use {name})");
    if scope.get(&mark).is_some() {
        return Ok(scope);
    }
    let scope = scope.with(&mark, Meaning::Holds(true));
    let program = library::parsed(name)?;
    if let Some(form) = program.forms.iter().find(|form| !is_said(form)) {
        return Err(format!("the library `{name}` gives `{form}`, and a library only says names"));
    }
    said(&program.forms, r, scope)
}

/// A writer of an arrow from these names.
fn writer(names: &[String]) -> Writer {
    Writer::new(&names.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Each name standing for its input of the arrow being written, after what a scope already says.
fn inputs(names: &[String], writer: &RefCell<Writer>, mut scope: Scope<Writer>) -> Scope<Writer> {
    for (k, name) in names.iter().enumerate() {
        scope = scope.with(name, Meaning::Number(writer.borrow().input(k)));
    }
    scope
}

/// What an expression came to, written, for the arrow to give: a number, or a list of what is to be given.
fn give(expr: &Expr, value: Meaning<Writer>, writer: &RefCell<Writer>, outputs: &mut Vec<Value>) -> Result<(), String> {
    match value {
        Meaning::Number(value) => outputs.push(value),
        Meaning::Known(k) => outputs.push(writer.borrow_mut().constant(k)),
        Meaning::List(items) => {
            for item in items.iter() {
                give(expr, item.clone(), writer, outputs)?;
            }
        }
        Meaning::Record(fields) => {
            for (_, value) in fields.iter() {
                give(expr, value.clone(), writer, outputs)?;
            }
        }
        Meaning::Refused(why) => return Err(format!("`{expr}` is refused: {why}")),
        Meaning::Truth(_) => return Err(format!("`{expr}` is a truth, and what an arrow gives is a number")),
        other => return Err(format!("`{expr}` is {}, and what an arrow gives is a number", other.what())),
    }
    Ok(())
}

#[cfg(test)]
mod tests;

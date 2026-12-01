//! The forms: what reads its arguments as they are written, not as what they come to. `let` names, `if`
//! chooses while writing, `record`, `get` and `has?` say and read values by key, and `exactly` reckons while
//! writing.

use std::cell::RefCell;

use super::eval::*;
use crate::arrow::Representation;
use crate::expr::Expr;
use crate::represent::{Exact, Unkept};

thread_local! {
    /// How many `exactly` the evaluation is within: inside one, an operation on numbers said is reckoned exactly.
    static EXACTLY: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether the evaluation is within an `exactly`.
pub(super) fn reckoning() -> bool {
    EXACTLY.get() > 0
}

/// What is written while within an `exactly`, as though without: a function written into an arrow of its own
/// (`in`, `enclosed`) is written, not reckoned, whatever is reckoning around it.
pub(super) fn writing<T>(write: impl FnOnce() -> T) -> T {
    let around = EXACTLY.replace(0);
    let written = write();
    EXACTLY.set(around);
    written
}

/// `(record (key value) ...)`: each value by its key, a key said once.
pub(super) fn recorded<R: Representation>(expr: &Expr, arguments: &[Expr], r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    let mut fields: Vec<(String, Meaning<R>)> = Vec::new();
    for field in arguments {
        let Expr::List(items) = field else {
            return Err(format!("`{field}` in `{expr}` is not (key value)"));
        };
        let [Expr::Symbol(key), said] = &items[..] else {
            return Err(format!("`{field}` in `{expr}` is not (key value)"));
        };
        if fields.iter().any(|(known, _)| known == key) {
            return Err(format!("`{expr}` says `{key}` twice"));
        }
        fields.push((key.clone(), meaning(said, r, scope)?));
    }
    Ok(Meaning::Record(fields.into()))
}

/// The keys of a record, said as a list.
pub(super) fn keys<R: Representation>(fields: &[(String, Meaning<R>)]) -> String {
    match fields.is_empty() {
        true => "nothing".into(),
        false => fields.iter().map(|(key, _)| format!("`{key}`")).collect::<Vec<_>>().join(", "),
    }
}

/// `(get record key)`: the value it says by its key; `(has? record key)`: whether it says one.
pub(super) fn got<R: Representation>(
    expr: &Expr, asking: bool, arguments: &[Expr], r: &RefCell<R>, scope: &Scope<R>,
) -> Result<Meaning<R>, String> {
    let [record, Expr::Symbol(key)] = arguments else {
        return Err(format!("`{expr}` is not ({} record key)", if asking { "has?" } else { "get" }));
    };
    let fields = match meaning(record, r, scope)? {
        Meaning::Record(fields) => fields,
        // A refusal is carried: what is asked of it is it.
        refused @ Meaning::Refused(_) => return Ok(refused),
        _ => return Err(format!("`{expr}`: `{record}` is not a record")),
    };
    let found = fields.iter().find(|(said, _)| said == key);
    match (asking, found) {
        (true, found) => Ok(Meaning::Holds(found.is_some())),
        (false, Some((_, value))) => Ok(value.clone()),
        (false, None) => Err(format!("`{expr}`: the record says no `{key}`; it says {}", keys(&fields))),
    }
}

/// `(exactly e)`: e, every operation on numbers said in it reckoned exactly, while writing, and nothing written.
/// What is only known as the text runs is refused in it: it is for counts and for what is known.
pub(super) fn exactly<R: Representation>(expr: &Expr, arguments: &[Expr], r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    let [body] = arguments else {
        return Err(format!("`{expr}` is not (exactly expression)"));
    };
    EXACTLY.set(EXACTLY.get() + 1);
    let reckoned = meaning(body, r, scope);
    EXACTLY.set(EXACTLY.get() - 1);
    reckoned
}

/// An operation reckoned exactly, on numbers said: the language's own operation, in `Exact`, a number said or a truth
/// known while writing given it as it is, and what it comes to given back as known. `choose` is the one taken apart: it
/// chooses between any two meanings, lists and all, by a truth known while writing, which no number holds.
pub(super) fn reckoned<R: Representation>(expr: &Expr, name: &str, values: &[Meaning<R>]) -> Result<Meaning<R>, String> {
    if let ("choose", [when, then, otherwise]) = (name, values) {
        return match when {
            Meaning::Holds(yes) => Ok(if *yes { then } else { otherwise }.clone()),
            other => Err(format!("`{expr}`: `exactly` chooses by a truth known while writing, and is given {}", other.what())),
        };
    }
    let given = values
        .iter()
        .map(|value| match value {
            Meaning::Known(number) => Ok(Meaning::Number(Ok(*number))),
            Meaning::Holds(yes) => Ok(Meaning::Truth(Ok(*yes))),
            other => Err(format!("`{expr}`: `exactly` reckons what is known while writing, and is given {}", other.what())),
        })
        .collect::<Result<Vec<Meaning<Exact>>, String>>()?;
    let unkept = |why: Unkept| format!("`{expr}`: {why}");
    match operation(expr, name, &given, &mut Exact { as_given: false })? {
        Meaning::Number(number) => number.map(Meaning::Known).map_err(unkept),
        Meaning::Truth(truth) => truth.map(Meaning::Holds).map_err(unkept),
        _ => unreachable!("an operation gives a number or a truth"),
    }
}

/// `(let ((name value) ...) body)`: the body, with each name standing for its value. Each value sees the names
/// said before it.
pub(super) fn bound<R: Representation>(expr: &Expr, arguments: &[Expr], r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    let [Expr::List(pairs), body] = arguments else {
        return Err(format!("`{expr}` is not (let ((name value) ...) body)"));
    };
    let mut within = scope.clone();
    for pair in pairs {
        let Expr::List(pair_items) = pair else {
            return Err(format!("`{pair}` in `{expr}` is not (name value)"));
        };
        let [Expr::Symbol(name), said] = pair_items.as_slice() else {
            return Err(format!("`{pair}` in `{expr}` is not (name value)"));
        };
        within = within.with(name, meaning(said, r, &within)?);
    }
    meaning(body, r, &within)
}

/// `(if test then otherwise)`: one of the two, by a truth known while writing. Only the one chosen is
/// evaluated, so only it is written.
pub(super) fn chosen<R: Representation>(expr: &Expr, arguments: &[Expr], r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    let [test, then, otherwise] = arguments else {
        return Err(format!("`{expr}` is not (if test then otherwise)"));
    };
    match meaning(test, r, scope)? {
        Meaning::Holds(true) => meaning(then, r, scope),
        Meaning::Holds(false) => meaning(otherwise, r, scope),
        // A refusal is carried: a choice by one is it.
        refused @ Meaning::Refused(_) => Ok(refused),
        Meaning::Truth(_) => {
            Err(format!("`{expr}`: `{test}` is a truth of the run, and `if` chooses as the text is written; `choose` chooses as it runs"))
        }
        other => Err(format!("`{expr}`: `{test}` is {}, and `if` chooses by a truth known while writing", other.what())),
    }
}

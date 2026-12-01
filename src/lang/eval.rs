//! What a text means: its names evaluated away, in any representation.
//!
//! `meaning` takes an expression to what it stands for, and does each operation in the representation it is
//! evaluated in as it comes to it. In the writer what is done is written, and a program comes out an arrow; in
//! any other representation the same text is taken that representation's way. So the language is a functor as
//! an arrow is: what two representations agree on for each operation, they agree on for every text.
//!
//! Some of what a text says is known while it is written, whatever the run is given: a number said, a list, how
//! long a list is, whether a term is nothing. That is had at once and never written; `if` chooses by it, and
//! `fold`, `range` and `iterate` go over it, so every loop is as long as something known and ends. What is only
//! known as it runs is a number or a truth of the representation, and `choose` chooses by that.

use std::cell::RefCell;
use std::rc::Rc;

use super::forms::*;
use super::known::*;
use crate::arrow::{Arith, Arrow, OPERATIONS, Representation};
use crate::expr::Expr;
use crate::number::Fraction;

/// What a name stands for while a text is evaluated.
pub enum Meaning<R: Representation> {
    /// A number of the run, in the representation evaluated in.
    Number(R::Number),
    /// A truth of the run, in the representation evaluated in.
    Truth(R::Truth),
    /// A number said, kept as it was said until an operation takes it.
    Known(Fraction),
    /// A truth known while the text is written.
    Holds(bool),
    /// A term that is nothing, as said: not written, and not to be taken for zero.
    Nothing,
    /// Some meanings, in order.
    List(Rc<[Meaning<R>]>),
    /// A function.
    Function(Rc<Closure<R>>),
    /// A function as it is written: an arrow. Its inputs are the numbers of what it is applied to, in order, and it
    /// gives a list of what the arrow gives. What a caller gives a text as a function, where it has one written (a
    /// door's chart): applied, it is run where the text is evaluated; and it is carried into another arrow as it is,
    /// so a function that applies one goes through `in` as any does.
    Written(Rc<Arrow>),
    /// A record: values by name, in the order they were said.
    Record(Rc<[(String, Meaning<R>)]>),
    /// A refusal: what cannot be, with its why. The why is known while writing and kept as it would be said, so it is
    /// the same in any representation; by custom a record whose key is the reason and whose value the evidence, for
    /// whoever shows it to word. It is carried: an operation, what the language knows, or a function applied to one
    /// gives it back, the first met, as `Exact` carries why a number is not kept. `let` names it, `(refused? x)` asks,
    /// and `(why x)` reads it. So a text says no as it says anything, and what cannot be is refused where it is said.
    Refused(Rc<Expr>),
}

/// The first refusal among some meanings, if one is.
pub fn refusal<R: Representation>(given: &[Meaning<R>]) -> Option<Meaning<R>> {
    given.iter().find(|each| matches!(each, Meaning::Refused(_))).cloned()
}

/// A meaning known while writing, as it would be said: a number, yes or no, nothing, and lists and records of these.
/// None for what is not: a number or truth of the run, a function, a refusal.
pub fn said_back<R: Representation>(meaning: &Meaning<R>) -> Option<Expr> {
    let word = |name: &str| Expr::Symbol(name.into());
    Some(match meaning {
        Meaning::Known(k) => Expr::Number(*k),
        Meaning::Holds(yes) => word(if *yes { "yes" } else { "no" }),
        Meaning::Nothing => word("nothing"),
        Meaning::List(items) => Expr::List(std::iter::once(Some(word("list"))).chain(items.iter().map(said_back)).collect::<Option<_>>()?),
        Meaning::Record(fields) => {
            let field = |(key, value): &(String, Meaning<R>)| Some(Expr::List(vec![word(key), said_back(value)?]));
            Expr::List(std::iter::once(Some(word("record"))).chain(fields.iter().map(field)).collect::<Option<_>>()?)
        }
        _ => return None,
    })
}

impl<R: Representation> Meaning<R> {
    /// A record's value by name, if it is a record that says it.
    pub fn field(&self, key: &str) -> Option<&Meaning<R>> {
        match self {
            Meaning::Record(fields) => fields.iter().find(|(said, _)| said == key).map(|(_, value)| value),
            _ => None,
        }
    }
}

/// A function: its names, its body, and what every other name in its body stood for where it was written. It can
/// be read, since it is its text; and it does not see itself, so applying one always ends.
pub struct Closure<R: Representation> {
    pub(super) names: Vec<String>,
    pub(super) body: Expr,
    pub(super) scope: Scope<R>,
}

impl<R: Representation> Closure<R> {
    /// The names it takes, in order.
    pub fn names(&self) -> &[String] {
        &self.names
    }
}

/// A function of some names, its body an expression, written among nothing: what a caller gives a text as a
/// function, made from what it read (a room's Hamiltonian, said in a maze).
pub fn function<R: Representation>(names: &[&str], body: Expr) -> Meaning<R> {
    Meaning::Function(Rc::new(Closure { names: names.iter().map(|n| n.to_string()).collect(), body, scope: Scope::default() }))
}

impl<R: Representation> Clone for Meaning<R> {
    fn clone(&self) -> Self {
        match self {
            Meaning::Number(n) => Meaning::Number(*n),
            Meaning::Truth(t) => Meaning::Truth(*t),
            Meaning::Known(k) => Meaning::Known(*k),
            Meaning::Holds(h) => Meaning::Holds(*h),
            Meaning::Nothing => Meaning::Nothing,
            Meaning::List(items) => Meaning::List(items.clone()),
            Meaning::Function(f) => Meaning::Function(f.clone()),
            Meaning::Written(arrow) => Meaning::Written(arrow.clone()),
            Meaning::Refused(why) => Meaning::Refused(why.clone()),
            Meaning::Record(record) => Meaning::Record(record.clone()),
        }
    }
}

impl<R: Representation> Meaning<R> {
    /// How many things a function said in the language takes; nothing for anything else.
    pub fn takes(&self) -> Option<usize> {
        match self {
            Meaning::Function(f) => Some(f.names.len()),
            _ => None,
        }
    }

    /// What kind of meaning it is, in words, for saying why it does not fit.
    pub fn what(&self) -> &'static str {
        match self {
            Meaning::Number(_) | Meaning::Known(_) => "a number",
            Meaning::Truth(_) => "a truth of the run",
            Meaning::Holds(_) => "a truth known while writing",
            Meaning::Nothing => "nothing, as said",
            Meaning::List(_) => "a list",
            Meaning::Function(_) | Meaning::Written(_) => "a function",
            Meaning::Record(_) => "a record",
            Meaning::Refused(_) => "a refusal",
        }
    }
}

/// What each name stands for, the latest said first. Shared, not copied: a function keeps the scope it was
/// written in at no cost.
pub struct Scope<R: Representation>(pub(super) Option<Rc<Said<R>>>);

pub(super) struct Said<R: Representation> {
    pub(super) name: String,
    pub(super) meaning: Meaning<R>,
    pub(super) before: Scope<R>,
}

impl<R: Representation> Clone for Scope<R> {
    fn clone(&self) -> Self {
        Scope(self.0.clone())
    }
}

impl<R: Representation> Default for Scope<R> {
    fn default() -> Self {
        Scope(None)
    }
}

impl<R: Representation> Scope<R> {
    /// This scope, with a name said to stand for a meaning.
    pub fn with(&self, name: &str, meaning: Meaning<R>) -> Scope<R> {
        Scope(Some(Rc::new(Said { name: name.to_string(), meaning, before: self.clone() })))
    }

    /// Every name said and what it stands for, the first said first.
    pub fn said(&self) -> Vec<(&str, &Meaning<R>)> {
        let mut all = Vec::new();
        let mut at = &self.0;
        while let Some(said) = at {
            all.push((said.name.as_str(), &said.meaning));
            at = &said.before.0;
        }
        all.reverse();
        all
    }

    /// What a name stands for, if it has been said.
    pub fn get(&self, name: &str) -> Option<&Meaning<R>> {
        let mut at = &self.0;
        while let Some(said) = at {
            if said.name == name {
                return Some(&said.meaning);
            }
            at = &said.before.0;
        }
        None
    }
}

/// A lambda, taken apart: its names and its bodies.
pub type Lambda<'a> = (Vec<String>, &'a [Expr]);

/// The names and the bodies of `(lambda (names) body ...)`, if an expression is one.
pub fn lambda(form: &Expr) -> Result<Option<Lambda<'_>>, String> {
    let Expr::List(items) = form else {
        return Ok(None);
    };
    if !matches!(items.first(), Some(Expr::Symbol(head)) if head == "lambda") {
        return Ok(None);
    }
    let [_, Expr::List(parameters), bodies @ ..] = items.as_slice() else {
        return Err(format!("`{form}` is not (lambda (names) body)"));
    };
    if bodies.is_empty() {
        return Err(format!("`{form}` has no body"));
    }
    let mut names = Vec::new();
    for parameter in parameters {
        match parameter {
            Expr::Symbol(name) if !names.contains(name) => names.push(name.clone()),
            other => return Err(format!("`{other}` cannot name an input of `{form}`: an input is a name, said once")),
        }
    }
    Ok(Some((names, bodies)))
}

/// The forms: what is not applied to what its arguments come to, but reads them as they are written.
const FORMS: [&str; 7] = ["let", "if", "record", "get", "has?", "exactly", "lambda"];

/// The value an expression comes to, where it comes to one: anything but a function.
pub fn value<R: Representation>(expr: &Expr, r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    match meaning(expr, r, scope)? {
        Meaning::Function(_) | Meaning::Written(_) => {
            Err(format!("`{expr}` is a function where a value is wanted: it is not applied to anything"))
        }
        value => Ok(value),
    }
}

/// What an expression stands for. Its operations are done in the representation as they are come to.
pub fn meaning<R: Representation>(expr: &Expr, r: &RefCell<R>, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    let items = match expr {
        Expr::Number(number) => return Ok(Meaning::Known(*number)),
        Expr::Symbol(name) => return named(name, scope),
        Expr::List(items) => items,
    };
    let Some((head, arguments)) = items.split_first() else {
        return Err("`()` applies nothing".into());
    };
    if let Some((names, bodies)) = lambda(expr)? {
        // A function comes to one value. Only the lambda a program gives may have several bodies.
        let [body] = bodies else {
            return Err(format!("`{expr}` is a function with {} bodies, and a function comes to one value", bodies.len()));
        };
        return Ok(Meaning::Function(Rc::new(Closure { names, body: body.clone(), scope: scope.clone() })));
    }
    // A form, an operation, or what the language knows, unless the text has said the name means something else.
    if let Expr::Symbol(name) = head
        && scope.get(name).is_none()
    {
        match name.as_str() {
            "set" | "use" => return Err(format!("`{expr}`: a {name} is said at the top of a program")),
            "let" => return bound(expr, arguments, r, scope),
            "if" => return chosen(expr, arguments, r, scope),
            "record" => return recorded(expr, arguments, r, scope),
            "get" | "has?" => return got(expr, name == "has?", arguments, r, scope),
            "exactly" => return exactly(expr, arguments, r, scope),
            _ => {}
        }
        if OPERATIONS.iter().any(|&(op, _)| op == name) && reckoning() {
            let mut values = Vec::new();
            for argument in arguments {
                values.push(value(argument, r, scope)?);
            }
            if let Some(refused) = refusal(&values) {
                return Ok(refused);
            }
            return reckoned(expr, name, &values);
        }
        if OPERATIONS.iter().any(|&(op, _)| op == name) {
            let mut operands = Vec::new();
            for (k, argument) in arguments.iter().enumerate() {
                let said = value(argument, r, scope)?;
                // A refusal is carried: the operation is not done, and comes to it.
                if matches!(said, Meaning::Refused(_)) {
                    return Ok(said);
                }
                // A choice by a truth known while writing is had at once, and nothing of it written: the one chosen,
                // as it is. So a truth's logic said of what is known stays known, and a fold's unit is no choice.
                if let (true, Meaning::Holds(yes)) = (k == 0 && name == "choose" && arguments.len() == 3, &said) {
                    let [then, otherwise] = [value(&arguments[1], r, scope)?, value(&arguments[2], r, scope)?];
                    return Ok(if *yes { then } else { otherwise });
                }
                operands.push(operand(argument, said, r)?);
            }
            return operation(expr, name, &operands, &mut r.borrow_mut());
        }
        if KNOWN.contains(&name.as_str()) {
            let mut given = Vec::new();
            for argument in arguments {
                given.push(meaning(argument, r, scope)?);
            }
            // A refusal is carried through what the language knows, but what asks of one.
            if let (false, Some(refused)) = (ASKS.contains(&name.as_str()), refusal(&given)) {
                return Ok(refused);
            }
            return known(expr, name, given, r);
        }
        if !["nothing", "yes", "no"].contains(&name.as_str()) {
            return Err(format!(
                "`{name}` is neither an operation ({}), nor a form ({}), nor what the language knows while writing ({}), nor a name the program has said",
                OPERATIONS.map(|(op, _)| format!("`{op}`")).join(", "),
                FORMS.map(|form| format!("`{form}`")).join(", "),
                KNOWN.map(|known| format!("`{known}`")).join(", ")
            ));
        }
    }
    // A function, applied: its body, with its names standing for what it is applied to.
    let function = meaning(head, r, scope)?;
    let mut given = Vec::new();
    for argument in arguments {
        given.push(meaning(argument, r, scope)?);
    }
    apply(expr, &function, given, r)
}

/// What a name alone stands for: what it was said to, or nothing as said, or an operation passed as a function.
pub(super) fn named<R: Representation>(name: &str, scope: &Scope<R>) -> Result<Meaning<R>, String> {
    if let Some(meaning) = scope.get(name) {
        return Ok(meaning.clone());
    }
    match name {
        "nothing" => return Ok(Meaning::Nothing),
        "yes" | "no" => return Ok(Meaning::Holds(name == "yes")),
        _ => {}
    }
    if let Some(&(_, takes)) = OPERATIONS.iter().find(|&&(op, _)| op == name) {
        let names: Vec<String> = ["a", "b", "c"][..takes].iter().map(|n| n.to_string()).collect();
        let body = Expr::List(std::iter::once(Expr::Symbol(name.to_string())).chain(names.iter().cloned().map(Expr::Symbol)).collect());
        return Ok(Meaning::Function(Rc::new(Closure { names, body, scope: Scope::default() })));
    }
    Err(format!("`{name}` is a name that nothing here gives a value to"))
}

/// A function applied to what is given it.
pub fn apply<R: Representation>(expr: &Expr, function: &Meaning<R>, given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    // A refusal is carried: applied, or applied to, it is what the application comes to.
    if let Some(refused) = refusal(std::slice::from_ref(function)).or_else(|| refusal(&given)) {
        return Ok(refused);
    }
    if let Meaning::Written(arrow) = function {
        return super::written::applied(expr, arrow, &given, r);
    }
    let Meaning::Function(f) = function else {
        return Err(format!("`{expr}` applies {}, which is not a function", function.what()));
    };
    if f.names.len() != given.len() {
        return Err(format!("`{expr}` gives {} arguments to a function of {}", given.len(), f.names.len()));
    }
    let mut within = f.scope.clone();
    for (name, meaning) in f.names.iter().zip(given) {
        within = within.with(name, meaning);
    }
    meaning(&f.body, r, &within)
}

/// A number of the run, from a value: a number said is made one in the representation.
pub fn number<R: Representation>(expr: &Expr, value: &Meaning<R>, r: &RefCell<R>) -> Result<R::Number, String> {
    match value {
        Meaning::Number(n) => Ok(*n),
        Meaning::Known(k) => Ok(r.borrow_mut().constant(*k)),
        Meaning::Refused(why) => Err(format!("`{expr}` is refused: {why}")),
        other => Err(format!("`{expr}` is {}, where a number is wanted", other.what())),
    }
}

/// A value as an operation takes it: a number or a truth of the run. A number said is made one here.
pub(super) fn operand<R: Representation>(argument: &Expr, value: Meaning<R>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    match value {
        Meaning::Known(k) => Ok(Meaning::Number(r.borrow_mut().constant(k))),
        Meaning::Number(_) | Meaning::Truth(_) => Ok(value),
        Meaning::Holds(yes) => Ok(Meaning::Truth(r.borrow_mut().holds(yes))),
        Meaning::Nothing => Err(format!("`{argument}` is nothing, as said: no operation takes it, and `nothing?` asks for it")),
        other => Err(format!("`{argument}` is {}, where an operation wants a number", other.what())),
    }
}

/// An operation on numbers and truths of the run, done in the representation. `choose` wants a truth and two
/// numbers; every other operation wants numbers.
pub(super) fn operation<R: Representation>(expr: &Expr, name: &str, values: &[Meaning<R>], r: &mut R) -> Result<Meaning<R>, String> {
    let number = |k: usize| match values[k] {
        Meaning::Number(n) => Ok(n),
        _ => Err(format!("`{expr}`: a truth where a number is wanted")),
    };
    let truth = |k: usize| match values[k] {
        Meaning::Truth(t) => Ok(t),
        _ => Err(format!("`{expr}`: a number where a truth is wanted")),
    };
    if let Some(arith) = Arith::named(name) {
        // One of two may be given several, joined from the left: each to what the ones before it came to.
        let (takes, given) = (arith.arity(), values.len());
        if given != takes && !(takes == 2 && given > 2) {
            return Err(format!("`{expr}` wants {}", ["one argument", "two or more arguments", "three arguments"][takes - 1]));
        }
        let numbers = (0..given).map(number).collect::<Result<Vec<_>, _>>()?;
        return Ok(Meaning::Number(match given == takes {
            true => r.arith(arith, &numbers),
            false => numbers[1..].iter().fold(numbers[0], |joined, next| r.arith(arith, &[joined, *next])),
        }));
    }
    Ok(match (name, values.len()) {
        ("above", 2) => Meaning::Truth(r.above(&number(0)?, &number(1)?)),
        ("choose", 3) => match (&values[1], &values[2]) {
            (Meaning::Truth(a), Meaning::Truth(b)) => Meaning::Truth(r.either(&truth(0)?, a, b)),
            _ => Meaning::Number(r.choose(&truth(0)?, &number(1)?, &number(2)?)),
        },
        ("above", _) => return Err(format!("`{expr}` wants two arguments")),
        _ => return Err(format!("`{expr}` wants a truth and two numbers")),
    })
}

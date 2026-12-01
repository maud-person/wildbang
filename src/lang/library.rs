//! The libraries a program may `use`: texts of the language, built in, each read once. A library is kept in `BAG/`,
//! or said in the book: the bang blocks of its chapters that provide it (`\begin{bang}[provides std]`), in the
//! book's order, are its text, so that what the book says is what every program uses. A library is said in the book
//! only where its definitions are the lesson, line by line (std, hamiltonians, algebras); the rest, plumbing between
//! the engine and the walk, stay in `BAG/`, and the book says their ideas.

use std::sync::OnceLock;

use crate::expr::{Program, parse};

/// The book's chapters that provide a library, in the book's order.
const CHAPTERS: [&str; 3] = [
    include_str!("../../BOOK/1-arrows.bangex.md"),
    include_str!("../../BOOK/4-spaces.bangex.md"),
    include_str!("../../BOOK/5-mazes.bangex.md"),
];

/// Each library, by name, and its text: its file of `BAG/`, or none where the book provides it.
const LIBRARIES: [(&str, Option<&str>); 18] = [
    ("std", None),
    ("tangent", Some(include_str!("../../BAG/tangent.bang"))),
    ("erring", Some(include_str!("../../BAG/erring.bang"))),
    ("polynomial", Some(include_str!("../../BAG/polynomial.bang"))),
    ("geometry", Some(include_str!("../../BAG/geometry.bang"))),
    ("doors", Some(include_str!("../../BAG/doors.bang"))),
    ("gluings", Some(include_str!("../../BAG/gluings.bang"))),
    ("steppers", Some(include_str!("../../BAG/steppers.bang"))),
    ("algebras", None),
    ("weaves", Some(include_str!("../../BAG/weaves.bang"))),
    ("walk", Some(include_str!("../../BAG/walk.bang"))),
    ("hamiltonians", None),
    ("bends", Some(include_str!("../../BAG/bends.bang"))),
    ("cover", Some(include_str!("../../BAG/cover.bang"))),
    ("linear", Some(include_str!("../../BAG/linear.bang"))),
    ("singular", Some(include_str!("../../BAG/singular.bang"))),
    ("danger", Some(include_str!("../../BAG/danger.bang"))),
    ("binding", Some(include_str!("../../BAG/binding.bang"))),
];

/// A library, read: by its name.
pub fn parsed(name: &str) -> Result<&'static Program, String> {
    static READ: OnceLock<Vec<Result<Program, String>>> = OnceLock::new();
    let read = READ.get_or_init(|| {
        LIBRARIES
            .iter()
            .map(|(name, text)| {
                let text = match text {
                    Some(text) => text.to_string(),
                    None => provided(name).ok_or_else(|| format!("the library `{name}`: no chapter of the book provides it"))?,
                };
                parse(&text).map_err(|e| format!("the library `{name}`: {e}"))
            })
            .collect()
    });
    let Some(k) = LIBRARIES.iter().position(|(known, _)| *known == name) else {
        let names = LIBRARIES.map(|(name, _)| format!("`{name}`")).join(", ");
        return Err(format!("`{name}` is not a library; the libraries are {names}"));
    };
    read[k].as_ref().map_err(Clone::clone)
}

/// The text the book says a library in: the bodies of the bang blocks that provide it, chapter by chapter, in order;
/// none where no block does.
fn provided(name: &str) -> Option<String> {
    let opening = format!("\\begin{{bang}}[provides {name}]");
    let mut said = Vec::new();
    for chapter in CHAPTERS {
        let mut rest = chapter;
        while let Some(at) = rest.find(&opening) {
            let body = &rest[at + opening.len()..];
            let end = body.find("\\end{bang}").unwrap_or(body.len());
            said.push(&body[..end]);
            rest = &body[end..];
        }
    }
    (!said.is_empty()).then(|| said.join("\n"))
}

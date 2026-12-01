//! The language's tests: siblings held together, and what is said wrongly refused. That is all, since the rest of
//! what the language promises holds by how it is made, and is held by no test:
//!
//! - a text is evaluated in a representation, each operation done there as it is come to (`eval`), and lowering is
//!   evaluating in the writer: so a text written and then run is the text evaluated where it is run, and the
//!   language is a functor as an arrow is;
//! - a repeat is handed to the representation as an arrow's is (`Representation::repeat`), its turn the text's: one
//!   meaning, the arrow's, held one way wherever it was said;
//! - `in` writes a function into an arrow and runs the arrow in the representation said, so running is a functor,
//!   and the chain rule, which is the tangent's being one, is not a thing to hold;
//! - std's logic is `choose` said three ways, and what it folds over is known while writing.
//!
//! - Erring is said once (`BAG/erring.bang`), and what Rust knows of f32 is its rules run on enclosures
//!   (`represent/erring.rs`): there is no second Erring to hold it to.
//!
//! A sibling is another way to the same answer. Where two are both said, a test holds them together: the rates derived
//! by the tangent and the rates said by hand, proved one polynomial at every state; elimination and the inverse,
//! exactly; and a choice by a number, as std's tree of chooses and as the line of them it was.

use std::cell::RefCell;

use super::eval::{self, Meaning};
use super::{Scope, lower, said};
use crate::arrow::Representation;
use crate::expr::parse;
use crate::represent::Exact;

/// What each expression a program gives comes to, evaluated in a representation: each a list of numbers of the run.
fn evaluated<R: Representation>(text: &str, r: &RefCell<R>) -> Vec<Vec<R::Number>> {
    let program = parse(text).expect("a test's text is parsed");
    let scope = said(&program.forms, r, Scope::default()).expect("a test's text says its names");
    let gives = program.forms.iter().filter(|form| !super::is_said(form));
    gives.map(|form| numbers(eval::value(form, r, &scope).expect("a test's text is evaluated"), r)).collect()
}

/// A meaning's numbers of the run, in order: a number said made one, a list each of its own.
fn numbers<R: Representation>(meaning: Meaning<R>, r: &RefCell<R>) -> Vec<R::Number> {
    match meaning {
        Meaning::Number(n) => vec![n],
        Meaning::Known(k) => vec![r.borrow_mut().constant(k)],
        Meaning::List(items) => items.iter().flat_map(|item| numbers(item.clone(), r)).collect(),
        Meaning::Record(fields) => fields.iter().flat_map(|(_, value)| numbers(value.clone(), r)).collect(),
        other => panic!("{} where numbers are wanted", other.what()),
    }
}

/// What is said wrongly is refused, and told why: a name said twice, by a program or over a library's; a record that
/// says a key twice, or is asked one it does not say; a function that reads a name its record does not say; a number
/// of the run inside `exactly`, a push reckoned at one, and what `exactly` cannot keep, by why it cannot; a
/// representation that is no record, or says no such operation; records that are not alike, taken apart; and a
/// refusal said, which is why its program is refused, its own why known while writing.
#[test]
fn what_is_said_wrongly_is_refused() {
    let degrees = "(set degrees (record (constant (lambda (c) 0)) (+ (lambda (a b) (exactly (max a b))))))";
    let reckons = "`exactly` reckons what is known while writing";
    let wrong = [
        ("(set a 1) (set a 2) a", "`a` is said already"),
        ("(use std) (set square (lambda (x) x)) (square 2)", "`square` is said already"),
        ("(record (a 1) (a 2))", "says `a` twice"),
        ("(get (record (a 1)) b)", "says no `b`; it says `a`"),
        ("(apply-named (lambda (b) b) (record (a 1)))", "reads `b`"),
        ("(lambda (x) (exactly (+ x 1)))", reckons),
        ("(use std tangent) (lambda (y) (exactly (pushed (lambda (x) (* x x)) y 1)))", reckons),
        ("(use std tangent) (lambda (y) (exactly (pushed (lambda (x) (* x y)) 2 1)))", reckons),
        ("(exactly (sqrt 2))", "its root is not a fraction"),
        ("(exactly (+ 1 (/ 2 0)))", "a quotient over nothing"),
        (&format!("(use std) {degrees} (in degrees (lambda (x) (sqrt x)) 1)"), "the representation says no `sqrt`; it says `constant`"),
        ("(in 3 (lambda (x) x) 1)", "a record of its operations"),
        ("(apart (list (record (v 1)) (record (w 1))))", "do not all say `v`"),
        ("(+ 1 (refused (record (too-far (record (by 3))))))", "is refused: (record (too-far (record (by 3))))"),
        ("(lambda (x) (refused (record (bad x))))", "a refusal's why is known while writing"),
        ("(why 3)", "reads a refusal's why"),
    ];
    for (text, why) in wrong {
        let refused = lower(&parse(text).unwrap()).err().unwrap_or_else(|| panic!("`{text}` is not refused"));
        assert!(refused.contains(why), "`{text}` is refused with `{refused}`, not `{why}`");
    }
    assert!(lower(&parse("(use std) (use std) (square 3)").unwrap()).is_ok(), "a library used twice is said once");
}

/// Maxwell's fisheye, H = |p|²(1 + |x|²)²/8, and its rates said by hand (ORRERY's M3): ẋ = (k²/4) p and
/// ṗ = −(|p|² k/2) x, with k = 1 + |x|².
const FISHEYE: &str = "(use std hamiltonians)
    (set fisheye (lambda (x p) (/ (* (dot p p) (square (+ 1 (dot x x)))) 8)))
    (set said-rates (lambda (s) (let ((x (nth s 0)) (p (nth s 1)) (k (+ 1 (dot x x))))
      (list (scale (/ (* k k) 4) p) (scale (neg (/ (* (dot p p) k) 2)) x)))))";

/// Hamilton's equations are the tangent functor: the rates derived from a Hamiltonian by pushing it are the rates said
/// by hand. Proved, not tried: each run in polynomials (`BAG/polynomial.bang`) at the six unknowns of a state
/// themselves, the two are one polynomial for each of the six rates, so they are equal at every state.
#[test]
fn derived_rates_are_said_rates() {
    let cell = RefCell::new(Exact { as_given: false });
    let text = format!(
        "{FISHEYE}
         (use polynomial)
         (set at-every-state (lambda (rates)
           (get (apart (in (polynomials-in 6)
                           (lambda (v) (rates (list (list (nth v 0) (nth v 1) (nth v 2)) (list (nth v 3) (nth v 4) (nth v 5)))))
                           (unknowns-of 6)))
                terms)))
         (at-every-state (rates-of fisheye)) (at-every-state said-rates)"
    );
    let program = parse(&text).unwrap();
    let scope = said(&program.forms, &cell, Scope::default()).unwrap();
    let everywhere = |form| super::said_back(&eval::value(form, &cell, &scope).unwrap()).expect("polynomials, said").to_string();
    let [derived, by_hand] = [1, 0].map(|back| everywhere(&program.forms[program.forms.len() - 1 - back]));
    assert_eq!(derived, by_hand);
    assert!(derived.contains("(list (list 0 0 0 1 0 0) 0.25)"), "at the middle a ray goes at a quarter of its momentum: {derived}");
}

/// Elimination (`BAG/linear.bang`), the inverse's sibling that knows n: where both answer they agree, exactly; its
/// pivots are Sylvester's, all below nothing for a negative definite matrix; and where a pivot is nothing it gives
/// nothing, though the matrix, a swap, has an inverse.
#[test]
fn elimination_is_the_inverse_where_both_answer() {
    let cell = RefCell::new(Exact { as_given: false });
    let text = "(use std linear)
        (set m (list (list 2 1/3 -1) (list 0 5 7/2) (list 1 -1 4)))
        (set v (list 1 -2 1/2))
        (exactly (sub (get (eliminated m v) solution) (times-vector (inverse m) v)))
        (exactly (get (eliminated (list (list -2 1) (list 1 -3)) (list 1 1)) pivots))
        (if (nothing? (exactly (eliminated (list (list 0 1) (list 1 0)) (list 1 1)))) 1 0)";
    let said: Vec<String> = evaluated(text, &cell).concat().iter().map(|n| n.map_or("none".into(), |f| f.to_string())).collect();
    assert_eq!(said, ["0", "0", "0", "-2", "-2.5", "1"]);
}

/// A choice by a number is a tree of chooses (std's `by`: the list halved, and each half again), and was a line of
/// them, one a choice. Two siblings: of every list of one to forty choices, each a tree of numbers, at every number
/// that chooses one of them and at the one below nothing, the tree gives what the line gives; and at a number that
/// chooses, that choice.
#[test]
fn a_choice_by_halves_is_the_line_it_was() {
    let cell = RefCell::new(crate::represent::Float32);
    let mut chosen = 0;
    for count in 1..=40 {
        let at: Vec<String> = (-1..count).map(|n: i32| n.to_string()).collect();
        let text = format!(
            "(use std)
             (set line (lambda (n choices)
               (fold (lambda (chosen k) (pick (is n k) (nth choices k) chosen)) (first choices) (rest (range (length choices))))))
             (set choices (map (lambda (k) (list (+ 100 k) (list k (* k k)))) (range {count})))
             (map (lambda (n) (by n choices)) (list {at}))
             (map (lambda (n) (line n choices)) (list {at}))",
            at = at.join(" ")
        );
        let [tree, line]: [Vec<f32>; 2] = evaluated(&text, &cell).try_into().expect("two lists");
        assert_eq!(tree, line, "of {count} choices");
        // Three numbers a choice, the first for the number below nothing: the choice is the one its number names.
        for (n, choice) in tree.chunks(3).skip(1).enumerate() {
            assert_eq!(choice, [100.0 + n as f32, n as f32, (n * n) as f32], "of {count} choices, the {n}th");
            chosen += 1;
        }
    }
    assert_eq!(chosen, 820);
}

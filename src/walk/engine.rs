//! The engine, given to bangscript: what a walk's texts ask of a space's atoms, each answered by the exact
//! polynomials (`poly.rs`) lowered into the representation the walk is in. An atom is named by its place, a whole
//! number known while writing, as a surface met is.
//!
//! - `atoms`: every atom, by place, in order.
//! - `polynomials`: each atom's polynomial, by place, as data: its terms, its slope's, exactly, and its square
//!   part's; a term its exponents of x, y, z and t, and its coefficient. `BAG/geometry.bang` says what a polynomial is at a point (`value`, `slope`, `square-part`), so a
//!   function of an atom is a function of the language, and goes through the tangent functor.
//! - `(look at room)`: the space's look, an arrow (`Meaning::Written`), sampled where it is applied.
//! - `far`, `hair`, `gauge-floor`: the walk's lengths (`FAR`, `HAIR`, `GAUGE_FLOOR`).
//! - `moment`: the moment a walk is of, a number of the run: given where the space says t and a walk is being
//!   written or run. Light takes no time, so it is one number a walk and none of a ray's.
//! - `f32-epsilon`: the gap between 1 and the next f32, 2⁻²³, exactly: f32's own, so that where a step of an f32
//!   passes a hair can be said from it (`past-f32`, the book's chapter 5).
//! - `rooms`: each room's atoms, by place.
//! - `alternatives`: each room's sentence, as its alternatives: each the atoms said together in it, by where they
//!   are among the room's own, counted from 0. One, of all its atoms, where the room says no `or`.
//!   `BAG/geometry.bang`'s `sentence` says a room's sentence of them.
//! - `said-hamiltonians`: each room's Hamiltonian as its maze said it, a function of the library's `hamiltonians`
//!   (said in `BOOK/4-spaces.bangex.md`) that gives it; or nothing, where the room is flat.
//! - `dangers`: each room's danger, as `BAG/danger.bang` covers it: boxes, each `(list low high)`; reckoned once for
//!   the space, while writing, and kept (`Space::dangers`).
//! - `doors`: what each door is made of (`BAG/doors.bang` says it): the places of its surface and of the surface
//!   it arrives on, the room it opens into, its patch's atoms, its chart and the chart's way back, each an arrow, and
//!   its patches' centred gauges. A door's way and its tangent map are the text's to say of these.
//!
//! Every number the engine gives is said: the language stages what it asks of them by what is known.

use std::rc::Rc;

use super::{FAR, GAUGE_FLOOR, HAIR};
use crate::arrow::Representation;
use crate::atom::Atom;
use crate::expr::Expr;
use crate::lang::{Meaning, Scope, said_back};
use crate::number::Fraction;
use crate::poly::{Poly, SPACE};
use crate::space::{Door, Space};

/// What the engine gives a walk's texts about a space, in a representation: with each room's danger, reckoned once
/// for the space (`super::dangers`); and the moment a walk is of, where one is given: a number of the run, which the
/// texts ask only of a polynomial that says t (`BAG/geometry.bang`, `coordinate`).
pub fn given<R: Representation + 'static>(space: &Space, moment: Option<R::Number>) -> Scope<R> {
    let point = |p: &[Fraction; 3]| Meaning::List(p.iter().map(|&v| Meaning::Known(v)).collect());
    let dangers = super::dangers(space)
        .iter()
        .map(|boxes| Meaning::List(boxes.iter().map(|[low, high]| Meaning::List([point(low), point(high)].into())).collect()))
        .collect();
    let scope = reckoning(space).with("dangers", Meaning::List(dangers));
    match moment {
        Some(moment) => scope.with("moment", Meaning::Number(moment)),
        None => scope,
    }
}

/// What the engine gives about a space but its dangers, which are reckoned from it.
pub fn reckoning<R: Representation + 'static>(space: &Space) -> Scope<R> {
    // The atoms the engine answers of, each by its place: the rooms' first, then what each door is made of.
    let mut registry: Vec<Atom> = space.atoms().map(|(_, _, atom)| atom.clone()).collect();
    let places = (0..registry.len()).map(known).collect();
    let rooms = (0..space.rooms().len()).map(|room| Meaning::List(space.atoms_of(room).map(|(place, _)| known(place)).collect())).collect();
    let alternatives = space
        .rooms()
        .iter()
        .map(|room| Meaning::List(room.pieces().iter().map(|piece| Meaning::List(piece.iter().map(|&k| known(k)).collect())).collect()));
    let alternatives = alternatives.collect();
    let doors = space.doors().iter().map(|door| door_said(door, &mut registry)).collect();
    let scope = Scope::default()
        .with("atoms", Meaning::List(places))
        .with("polynomials", polynomials(&registry.iter().map(|atom| atom.g().clone()).collect::<Vec<_>>()))
        .with("rooms", Meaning::List(rooms))
        .with("alternatives", Meaning::List(alternatives))
        .with("said-hamiltonians", Meaning::List(space.hamiltonians().iter().map(said_hamiltonian).collect()))
        .with("doors", Meaning::List(doors))
        .with("doors-under-rooms?", Meaning::Holds(space.doors_under_rooms()))
        .with("far", Meaning::Known(FAR))
        .with("hair", Meaning::Known(HAIR))
        .with("f32-epsilon", Meaning::Known(Fraction::of_f32(f32::EPSILON).expect("f32's epsilon is a fraction")))
        .with("gauge-floor", Meaning::Known(GAUGE_FLOOR));
    scope.with("look", Meaning::Written(Rc::new(space.look().clone())))
}

/// Polynomials, by place, as a text is given them: each atom's; what `BAG/geometry.bang`'s `value` reads.
fn polynomials<R: Representation>(polynomials: &[Poly]) -> Meaning<R> {
    Meaning::List(polynomials.iter().map(polynomial_said).collect())
}

/// An atom's polynomial, as a text is given it (`BAG/geometry.bang` says it at a point): its terms, its slope's three
/// polynomials, exactly, and its square part's terms; each polynomial its terms, greatest first, each `(list
/// exponents coefficient)`. What is not kept, a slope too large or a square part past a quadric, is a refusal in its
/// place, its why the reason and the polynomial: carried through whatever asks for it, and worded where it is shown
/// (`worded`).
fn polynomial_said<R: Representation>(g: &Poly) -> Meaning<R> {
    let slope = match g.gradient() {
        Some(slope) => Meaning::List(slope.iter().map(terms_said).collect()),
        None => refused("slope-not-kept", vec![("terms", terms_said(g))]),
    };
    let square = match g.in_space().unwrap_or(0) {
        0..=2 => terms_said(&g.part(2)),
        degree => refused("past-a-quadric", vec![("terms", terms_said(g)), ("degree", known(degree as usize))]),
    };
    record(vec![("terms", terms_said(g)), ("slope", slope), ("square", square)])
}

/// A polynomial alone, as a text is given it and as `BAG/polynomial.bang` holds one: a record of its terms.
pub fn polynomial_given<R: Representation>(p: &Poly) -> Meaning<R> {
    record(vec![("terms", terms_said(p))])
}

/// A polynomial's terms, as a text is given them: greatest first, each its exponents of x, y, z and t and its
/// coefficient, all said.
fn terms_said<R: Representation>(p: &Poly) -> Meaning<R> {
    let term = |(m, c): (crate::poly::Monomial, Fraction)| {
        Meaning::List([Meaning::List(m.0.iter().map(|&e| known(e as usize)).collect()), Meaning::Known(c)].into())
    };
    Meaning::List(p.terms().map(term).collect())
}

/// What is not kept, as a text is given it: a refusal, its why a record of the reason, its evidence under it.
fn refused<R: Representation>(reason: &str, evidence: Vec<(&str, Meaning<R>)>) -> Meaning<R> {
    let why = said_back(&record(vec![(reason, record(evidence))])).expect("a refusal's evidence is said");
    Meaning::Refused(Rc::new(why))
}

/// What a record as it is said, `(record (key value) ...)`, says by a key.
pub fn said_by<'e>(record: &'e Expr, key: &str) -> Option<&'e Expr> {
    let Expr::List(items) = record else { return None };
    items.iter().skip(1).find_map(|field| match field {
        Expr::List(pair) => match &pair[..] {
            [Expr::Symbol(said), value] if said == key => Some(value),
            _ => None,
        },
        _ => None,
    })
}

/// A polynomial from its terms as they are said, `(list (list (list i j k) c) ...)`: what `terms_said` gave, back.
pub fn polynomial_of(terms: &Expr) -> Option<Poly> {
    let Expr::List(terms) = terms else { return None };
    terms.iter().skip(1).try_fold(Poly::zero(), |sum, term| {
        let Expr::List(term) = term else { return None };
        let [_, Expr::List(exponents), Expr::Number(c)] = &term[..] else { return None };
        let exponent = |k: usize| match exponents.get(k + 1) {
            Some(Expr::Number(e)) => Some(e.about() as u8),
            _ => None,
        };
        sum.plus(&Poly::term(crate::poly::Monomial([exponent(0)?, exponent(1)?, exponent(2)?, exponent(SPACE).unwrap_or(0)]), *c))
    })
}

/// A refusal a walk's texts came to, in words: by its reason, where the engine or the walk's libraries gave it, its
/// evidence said as school maths says it; else as it is said.
pub fn worded(why: &Expr) -> String {
    let reason = |key: &str| said_by(why, key);
    let polynomial = |evidence: &Expr| said_by(evidence, "terms").and_then(polynomial_of).map_or("an atom".into(), |g| format!("`{g}`"));
    if let Some(evidence) = reason("past-a-quadric") {
        let degree = said_by(evidence, "degree").map_or("more than two".into(), Expr::to_string);
        return format!("a rising root meets quadrics alone: {} is of degree {degree}, and a quadric of two at most", polynomial(evidence));
    }
    if let Some(evidence) = reason("slope-not-kept") {
        return format!("the slope of {} is not kept: a coefficient of it is too large", polynomial(evidence));
    }
    if reason("no-sentence-of-alternatives").is_some() {
        return "a room's sentence is alternatives, each atoms said together, and a stepper is asked one that is not".into();
    }
    format!("refused: {why}")
}

/// A room's Hamiltonian, as a text is given it: `(lambda (hamiltonians) ((get hamiltonians name) n ...))`, or nothing.
fn said_hamiltonian<R: Representation>(hamiltonian: &Option<crate::maze::Hamiltonian>) -> Meaning<R> {
    let Some(hamiltonian) = hamiltonian else {
        return Meaning::Nothing;
    };
    let named = Expr::List(vec![Expr::Symbol("get".into()), Expr::Symbol("hamiltonians".into()), Expr::Symbol(hamiltonian.name().into())]);
    let body = Expr::List(std::iter::once(named).chain(hamiltonian.numbers().iter().map(|&n| Expr::Number(n))).collect());
    crate::lang::function(&["hamiltonians"], body)
}

/// A whole number, said.
fn known<R: Representation>(k: usize) -> Meaning<R> {
    Meaning::Known(Fraction::whole(k as i64))
}

/// What a door is made of, as a text is given it; its atoms entered among those the engine answers of.
fn door_said<R: Representation + 'static>(door: &Door, registry: &mut Vec<Atom>) -> Meaning<R> {
    let mut enter = |atom: &Atom| {
        registry.push(atom.clone());
        known(registry.len() - 1)
    };
    let mut fields: Vec<(&str, Meaning<R>)> = vec![
        ("surface", known(door.surface())),
        ("from", known(door.from())),
        ("to", known(door.to())),
        ("arrives", known(door.arrives())),
        ("within", Meaning::List(door.within().iter().map(&mut enter).collect())),
        ("chart", chart_said(door.chart())),
        ("back", chart_said(&door.chart().inverse())),
    ];
    if let Some((near, far)) = door.centred() {
        for (key, centred) in [("near", near), ("far", far)] {
            let atoms =
                centred.atoms().iter().map(|(atom, degree)| record(vec![("atom", enter(atom)), ("degree", known(*degree as usize))]));
            let atoms = Meaning::List(atoms.collect());
            fields.push((key, record(vec![("centre", Meaning::List(centred.centre().map(Meaning::Known).into())), ("atoms", atoms)])));
        }
    }
    record(fields)
}

/// A chart, as a text is given it: written, an arrow from a point to where it goes, where it is still; where it says
/// t, its three polynomials, which the text asks at a point and the walk's moment (`BAG/doors.bang`, `charted`).
fn chart_said<R: Representation + 'static>(chart: &crate::chart::Chart) -> Meaning<R> {
    match chart.moves() {
        true => Meaning::List(chart.to().iter().map(polynomial_given).collect()),
        false => Meaning::Written(Rc::new(chart.arrow())),
    }
}

/// A record, as a text is given it.
fn record<R: Representation>(fields: Vec<(&str, Meaning<R>)>) -> Meaning<R> {
    Meaning::Record(fields.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

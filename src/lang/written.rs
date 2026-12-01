//! A function of the language written into an arrow of its own, so that it can be run in another representation than
//! the one its text is evaluated in: what `in` runs by a representation said in the language (`held.rs`), and what
//! `enclosed` runs here, over boxes, in `Centred`.
//!
//! What f was written among is carried into its arrow: a number or a truth of the run becomes one more input,
//! given what it is; a function is the same text among what its names stood for, carried in turn; a function that
//! is already written, an arrow (`Meaning::Written`), is carried as it is, and so is a refusal. A function that
//! comes to a refusal as it is written is not written: its writing comes to the refusal. And an arrow applied
//! (`applied`).
//!
//! The arrow is written in the writer, whatever the text is evaluated in, so the language is never evaluated in a
//! representation made of another: the arrow is run in the other.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::eval::{Closure, Meaning, Said, Scope, apply};
use crate::arrow::{Arrow, Kind, Representation, Value};
use crate::expr::Expr;
use crate::number::Fraction;
use crate::writer::Writer;

/// A number or a truth of the run that f was written among, carried as an input.
pub(super) enum Captured<R: Representation> {
    Number(R::Number),
    Truth(R::Truth),
}

/// How what was evaluated is carried into the arrow: each thing captured becomes the next input after `first`.
struct Carrier<'w, R: Representation> {
    captured: Vec<Captured<R>>,
    first: usize,
    writer: Option<&'w RefCell<Writer>>,
    scopes: HashMap<*const Said<R>, Scope<Writer>>,
}

impl<R: Representation> Carrier<'_, R> {
    /// An input for what was captured: the writer's, where there is one; nothing yet, where inputs are counted.
    fn input(&mut self, captured: Captured<R>) -> Meaning<Writer> {
        let truth = matches!(captured, Captured::Truth(_));
        let k = self.first + self.captured.len();
        self.captured.push(captured);
        let Some(writer) = self.writer else {
            return Meaning::Nothing;
        };
        let value = writer.borrow().input(k);
        match truth {
            true => {
                let half = writer.borrow_mut().constant(Fraction::new(1, 2).expect("a half"));
                Meaning::Truth(writer.borrow_mut().above(&value, &half))
            }
            false => Meaning::Number(value),
        }
    }

    fn carry(&mut self, expr: &Expr, meaning: &Meaning<R>) -> Meaning<Writer> {
        match meaning {
            Meaning::Number(n) => self.input(Captured::Number(*n)),
            Meaning::Truth(t) => self.input(Captured::Truth(*t)),
            Meaning::Known(k) => Meaning::Known(*k),
            Meaning::Holds(h) => Meaning::Holds(*h),
            Meaning::Nothing => Meaning::Nothing,
            Meaning::List(items) => Meaning::List(items.iter().map(|item| self.carry(expr, item)).collect()),
            Meaning::Record(fields) => Meaning::Record(fields.iter().map(|(key, value)| (key.clone(), self.carry(expr, value))).collect()),
            Meaning::Function(f) => Meaning::Function(Rc::new(Closure {
                names: f.names.clone(),
                body: f.body.clone(),
                scope: self.carry_scope(expr, &f.scope),
            })),
            Meaning::Written(arrow) => Meaning::Written(arrow.clone()),
            Meaning::Refused(why) => Meaning::Refused(why.clone()),
        }
    }

    /// A scope carried, the oldest name first, each part once: a scope is shared by every function written in it.
    fn carry_scope(&mut self, expr: &Expr, scope: &Scope<R>) -> Scope<Writer> {
        let mut parts = Vec::new();
        let mut at = &scope.0;
        while let Some(said) = at {
            if self.scopes.contains_key(&Rc::as_ptr(said)) {
                break;
            }
            parts.push(said.clone());
            at = &said.before.0;
        }
        let mut built = match at {
            Some(said) => self.scopes[&Rc::as_ptr(said)].clone(),
            None => Scope::default(),
        };
        for said in parts.into_iter().rev() {
            let carried = self.carry(expr, &said.meaning);
            built = built.with(&said.name, carried);
            self.scopes.insert(Rc::as_ptr(&said), built.clone());
        }
        built
    }
}

/// The shape of a tree of numbers, so what is given flat can be given back as it was.
pub(super) enum Shape {
    Leaf,
    List(Vec<Shape>),
}

/// What f gave, written: its numbers and truths, in order, as the arrow's values, and their shape. A number said is
/// made one, and a truth known while writing a truth of the arrow's.
fn gives(expr: &Expr, tree: &Meaning<Writer>, writer: &RefCell<Writer>, outputs: &mut Vec<Value>) -> Result<Shape, String> {
    match tree {
        Meaning::Number(n) => outputs.push(*n),
        Meaning::Known(k) => outputs.push(writer.borrow_mut().constant(*k)),
        Meaning::Truth(t) => outputs.push(*t),
        Meaning::Holds(yes) => outputs.push(writer.borrow_mut().holds(*yes)),
        Meaning::List(items) => {
            return Ok(Shape::List(items.iter().map(|item| gives(expr, item, writer, outputs)).collect::<Result<_, _>>()?));
        }
        other => return Err(format!("`{expr}`: the function gives {}, where it is to give numbers and truths", other.what())),
    }
    Ok(Shape::Leaf)
}

/// A function written: its arrow, what it was written among and carried (each one more input after its tree's), and
/// the shape of what it gives; or, where it refused as it was written, its why.
pub(super) type Written<R> = Result<(Arrow, Vec<Captured<R>>, Shape), Rc<Expr>>;

/// f written into an arrow of its own, its input a tree of this shape holding n numbers: the arrow, what it was
/// written among and carried (each one more input after the tree's), and the shape of what it gives. Counted once, to
/// know the arrow's inputs; then carried into it. Written, not reckoned, inside an `exactly` too (`forms::writing`).
/// A function that comes to a refusal is not written: the refusal is what its writing comes to.
pub(super) fn written_of<R: Representation>(expr: &Expr, f: &Meaning<R>, shape: &Shape, n: usize) -> Result<Written<R>, String> {
    let mut counting = Carrier { captured: Vec::new(), first: n, writer: None, scopes: HashMap::new() };
    counting.carry(expr, f);
    let names: Vec<String> = (0..n + counting.captured.len()).map(|k| format!("i{k}")).collect();
    let writer = RefCell::new(Writer::new(&names.iter().map(String::as_str).collect::<Vec<_>>()));
    let mut carrier = Carrier { captured: Vec::new(), first: n, writer: Some(&writer), scopes: HashMap::new() };
    let f = carrier.carry(expr, f);
    let mut inputs = (0..n).map(|k| Meaning::Number(writer.borrow().input(k)));
    let tree = shaped_meaning(shape, &mut inputs);
    let gave = match super::known::carried(super::forms::writing(|| apply(expr, &f, vec![tree], &writer))?) {
        Meaning::Refused(why) => return Ok(Err(why)),
        gave => gave,
    };
    let mut outputs: Vec<Value> = Vec::new();
    let given_shape = gives(expr, &gave, &writer, &mut outputs)?;
    let captured = std::mem::take(&mut carrier.captured);
    drop(carrier);
    Ok(Ok((writer.into_inner().finish(&outputs), captured, given_shape)))
}

/// The numbers of what a written function is applied to, in order: lists gone through, a number said made one.
fn numbers<R: Representation>(expr: &Expr, given: &Meaning<R>, r: &RefCell<R>, found: &mut Vec<R::Number>) -> Result<(), String> {
    match given {
        Meaning::Number(n) => found.push(*n),
        Meaning::Known(k) => found.push(r.borrow_mut().constant(*k)),
        Meaning::List(items) => {
            for item in items.iter() {
                numbers(expr, item, r, found)?;
            }
        }
        other => return Err(format!("`{expr}` applies a function written, which takes numbers, to {}", other.what())),
    }
    Ok(())
}

/// A written function, applied: the arrow run where the text is evaluated, on the numbers of what it is given, in
/// order; a list of what it gives. In the writer, its operations are written in; to apply is to compose. Within an
/// `exactly`, given numbers said, it is reckoned (`Exact`), and what it gives is known.
pub(super) fn applied<R: Representation>(expr: &Expr, arrow: &Arrow, given: &[Meaning<R>], r: &RefCell<R>) -> Result<Meaning<R>, String> {
    let takes = |n: usize| match n == arrow.inputs().len() {
        true => Ok(()),
        false => Err(format!("`{expr}` gives {n} numbers to a function written of {}", arrow.inputs().len())),
    };
    if super::forms::reckoning() {
        let mut said = Vec::new();
        for each in given {
            let refused = || format!("`{expr}`: `exactly` reckons what is known while writing, and is given a number of the run");
            said_flat(each, &mut said).ok_or_else(refused)?;
        }
        takes(said.len())?;
        let said: Vec<_> = said.into_iter().map(Ok).collect();
        let gave = arrow.run(&mut crate::represent::Exact { as_given: false }, &said);
        let known = gave.into_iter().map(|n| n.map(Meaning::Known).map_err(|why| format!("`{expr}`: {why}")));
        return Ok(Meaning::List(known.collect::<Result<_, _>>()?));
    }
    let mut found = Vec::new();
    for each in given {
        numbers(expr, each, r, &mut found)?;
    }
    takes(found.len())?;
    let gave = arrow.run(&mut *r.borrow_mut(), &found);
    Ok(Meaning::List(gave.into_iter().map(Meaning::Number).collect()))
}

/// A tree of numbers said, flat, and its shape: none where any of it is not said.
fn said_flat<R: Representation>(tree: &Meaning<R>, out: &mut Vec<Fraction>) -> Option<Shape> {
    match tree {
        Meaning::Known(k) => {
            out.push(*k);
            Some(Shape::Leaf)
        }
        Meaning::List(items) => Some(Shape::List(items.iter().map(|item| said_flat(item, out)).collect::<Option<_>>()?)),
        _ => None,
    }
}

/// Meanings given flat, as a tree of a shape.
pub(super) fn shaped_meaning<R: Representation>(shape: &Shape, inputs: &mut impl Iterator<Item = Meaning<R>>) -> Meaning<R> {
    match shape {
        Shape::Leaf => inputs.next().expect("as many as the shape holds"),
        Shape::List(items) => Meaning::List(items.iter().map(|item| shaped_meaning(item, inputs)).collect()),
    }
}

/// An end of an enclosure as a number said: the f32 at or beyond it, outward (`down` for a low end), exactly; nothing
/// where it is unbounded, or beyond what a fraction keeps.
fn end_said<R: Representation>(end: f64, down: bool) -> Meaning<R> {
    let near = end as f32;
    let outward = match (down, near as f64) {
        (true, at) if at > end => near.next_down(),
        (false, at) if at < end => near.next_up(),
        _ => near,
    };
    Fraction::of_f32(outward).map_or(Meaning::Nothing, Meaning::Known)
}

/// `(enclosed f boxes)`, its arguments evaluated: f written into an arrow once (`written_of`), and run in
/// `Centred` (`Enclosure`, met with the mean-value form) over each box, `(list low high)`, low and high shaped as f's argument, all said. For each box, f's
/// answer with each number an enclosure of every value it takes over the box, `(record (lo l) (hi h) (broken b) (slope
/// s))`: its ends (nothing where unbounded), its slope along each axis of the box (each an enclosure; nothing where it
/// is not kept), and whether it may be no number (a root of what may be below 0, a quotient by
/// what may be 0). Reckoned while writing, and nothing written. What f was written among that is of the run may be
/// anything at all.
pub(super) fn enclosed<R: Representation>(expr: &Expr, given: Vec<Meaning<R>>) -> Result<Meaning<R>, String> {
    use crate::number::Interval;
    let [f, boxes] = <[Meaning<R>; 2]>::try_from(given).map_err(|_| format!("`{expr}` is (enclosed function boxes)"))?;
    if !matches!(f, Meaning::Function(_)) {
        return Err(format!("`{expr}` encloses a function said in the language, and is given {}", f.what()));
    }
    let Meaning::List(boxes) = boxes else { return Err(format!("`{expr}` encloses over a list of boxes, and is given {}", boxes.what())) };
    let Some(first) = boxes.first() else { return Ok(Meaning::List(boxes)) };
    // A box's ends, flat, each a fraction said; and the shape of the point they make.
    let ends = |b: &Meaning<R>| -> Result<(Vec<Fraction>, Vec<Fraction>, Shape), String> {
        let refused = || format!("`{expr}`: a box is (list low high), each of numbers said");
        let Meaning::List(pair) = b else { return Err(refused()) };
        let [low, high] = &pair[..] else { return Err(refused()) };
        let said = |tree: &Meaning<R>, out: &mut Vec<Fraction>| said_flat(tree, out).ok_or_else(refused);
        let (mut lo, mut hi) = (Vec::new(), Vec::new());
        let shape = said(low, &mut lo)?;
        said(high, &mut hi)?;
        if lo.len() != hi.len() {
            return Err(format!("`{expr}`: a box's low and high are of different shapes"));
        }
        Ok((lo, hi, shape))
    };
    let (point, _, shape) = ends(first)?;
    let (arrow, captured, given_shape) = match written_of(expr, &f, &shape, point.len())? {
        Ok(written) => written,
        Err(why) => return Ok(Meaning::Refused(why)),
    };
    if arrow.outputs().iter().any(|&gave| matches!(arrow.kind(gave), Kind::Truth)) {
        return Err(format!("`{expr}` encloses numbers, and the function gives a truth: `flag` makes one a number"));
    }
    let captured = captured.len();
    let mut enclosures = Vec::new();
    for b in boxes.iter() {
        let (lo, hi, _) = ends(b)?;
        if lo.len() != point.len() {
            return Err(format!("`{expr}`: the boxes are of different shapes"));
        }
        // How far the box reaches from its centre along each of its axes; what was captured does not move with it.
        let reach = |(&l, &h): (&Fraction, &Fraction)| {
            let centre = l.plus(h).and_then(|s| s.over(Fraction::whole(2)));
            let (down, up) =
                centre.and_then(|c| Some((l.minus(c)?, h.minus(c)?))).ok_or_else(|| format!("`{expr}`: a box too large to halve"))?;
            Ok::<Interval, String>(Interval::around(down).hull(Interval::around(up)))
        };
        if lo.len() > crate::represent::AXES {
            return Err(format!("`{expr}`: a box of {} numbers; a box has at most {}", lo.len(), crate::represent::AXES));
        }
        let mut centred = crate::represent::Centred { reach: lo.iter().zip(&hi).map(reach).collect::<Result<_, _>>()? };
        let mut given: Vec<crate::represent::Lies> = (0..lo.len())
            .map(|k| centred.input(k, lo[k], hi[k]).ok_or_else(|| format!("`{expr}`: a box too large to halve")))
            .collect::<Result<_, _>>()?;
        given.extend(std::iter::repeat_n(centred.anything(), captured));
        let axes = lo.len();
        let enclosure = |i: Interval| -> Vec<(String, Meaning<R>)> {
            vec![
                ("lo".to_string(), end_said(i.lo, true)),
                ("hi".to_string(), end_said(i.hi, false)),
                ("broken".to_string(), Meaning::Holds(i.broken)),
            ]
        };
        let mut each = arrow.run(&mut centred, &given).into_iter().map(|n| {
            // Its slope along each axis of the box, where it is kept and a number: what a Jacobian over the box is.
            let slope = match n.slope.filter(|s| !n.over.broken && s[..axes].iter().all(|d| !d.broken)) {
                Some(s) => Meaning::List(s[..axes].iter().map(|&d| Meaning::Record(enclosure(d).into())).collect()),
                None => Meaning::Nothing,
            };
            let mut fields = enclosure(centred.tight(&n));
            fields.push(("slope".to_string(), slope));
            Meaning::Record(fields.into())
        });
        enclosures.push(shaped_records(&given_shape, &mut each));
    }
    Ok(Meaning::List(enclosures.into()))
}

/// Records given flat, as a tree of a shape.
fn shaped_records<R: Representation>(shape: &Shape, records: &mut impl Iterator<Item = Meaning<R>>) -> Meaning<R> {
    match shape {
        Shape::Leaf => records.next().expect("as many enclosures as the shape holds"),
        Shape::List(items) => Meaning::List(items.iter().map(|item| shaped_records(item, records)).collect()),
    }
}

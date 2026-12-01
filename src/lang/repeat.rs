//! `(repeat n step done? state)`: a state taken through `step` at most n times, n a whole number known while
//! writing, each lane ending where `done?` holds of the state a turn is given; what it gives is the state then. A
//! state is numbers and truths, in lists and records, kept in its shape through every turn.
//!
//! The language hands the repeat to the representation it is said in (`Representation::repeat`), as an arrow being
//! run hands one of its own: its turn is the step said, on whatever state the representation gives it, among
//! everything the text was said among, the engine's queries too. So a text's repeat is held as every repeat is: the
//! writer writes the turn once, as a region; the reference stops a lane at its end; and where a representation holds
//! a repeat no way of its own it is its unrolling, each turn's state kept where the lane had ended. One meaning, the
//! arrow's, and nothing of it said here.

use std::cell::RefCell;

use super::eval::{Meaning, apply, operand};
use crate::arrow::{Held, Lent, Representation, Turn};
use crate::expr::Expr;

/// The most turns a repeat may say.
const MOST: usize = 1 << 16;

/// The shape of a state: a number or a truth, or a list or a record of shapes.
#[derive(Clone, PartialEq, Debug)]
enum Shape {
    Number,
    Truth,
    List(Vec<Shape>),
    Record(Vec<(String, Shape)>),
}

impl Shape {
    /// A state of this shape, its numbers and truths taken in order.
    fn take<R: Representation>(&self, from: &mut impl Iterator<Item = Held<R>>) -> Meaning<R> {
        match self {
            Shape::Number | Shape::Truth => match from.next().expect("as many as were put") {
                Held::Number(n) => Meaning::Number(n),
                Held::Truth(t) => Meaning::Truth(t),
            },
            Shape::List(shapes) => Meaning::List(shapes.iter().map(|shape| shape.take(from)).collect()),
            Shape::Record(fields) => Meaning::Record(fields.iter().map(|(key, shape)| (key.clone(), shape.take(from))).collect()),
        }
    }
}

/// A state's numbers and truths, put in order, through lists and records (a number or a truth said made one in the
/// representation), and its shape.
fn put<R: Representation>(expr: &Expr, state: &Meaning<R>, r: &RefCell<R>, into: &mut Vec<Held<R>>) -> Result<Shape, String> {
    Ok(match state {
        Meaning::List(items) => Shape::List(items.iter().map(|item| put(expr, item, r, into)).collect::<Result<_, _>>()?),
        Meaning::Record(fields) => {
            Shape::Record(fields.iter().map(|(key, value)| Ok((key.clone(), put(expr, value, r, into)?))).collect::<Result<_, String>>()?)
        }
        other => match operand(expr, other.clone(), r)? {
            Meaning::Number(n) => {
                into.push(Held::Number(n));
                Shape::Number
            }
            Meaning::Truth(t) => {
                into.push(Held::Truth(t));
                Shape::Truth
            }
            other => return Err(format!("`{expr}`: a state carries numbers and truths, in lists and records, and not {}", other.what())),
        },
    })
}

/// What `done?` gives, as a truth of the run.
fn truth<R: Representation>(expr: &Expr, said: Meaning<R>, r: &RefCell<R>) -> Result<R::Truth, String> {
    match operand(expr, said, r)? {
        Meaning::Truth(t) => Ok(t),
        other => Err(format!("`{expr}`: done? gives {}, where a truth is wanted", other.what())),
    }
}

/// A text's turn, as a representation is given one: the step and the end said, the shape of the state they are said
/// of, and the first why met where one could not be said.
struct Said<'a, R: Representation> {
    expr: &'a Expr,
    step: &'a Meaning<R>,
    done: &'a Meaning<R>,
    shape: &'a Shape,
    r: &'a RefCell<R>,
    refused: Option<String>,
}

impl<R: Representation> Said<'_, R> {
    /// Whether a lane given a state has ended: what `done?` gives of it.
    fn end(&self, state: &[Held<R>]) -> Result<R::Truth, String> {
        let state = self.shape.take(&mut state.iter().copied());
        truth(self.expr, apply(self.expr, self.done, vec![state], self.r)?, self.r)
    }

    /// The state after a turn, kept in its shape, and whether a lane given the state had ended. The step, and the
    /// state after it put in order, before the end: the order the unrolling writes them in.
    fn turn(&self, state: &[Held<R>]) -> Result<(R::Truth, Vec<Held<R>>), String> {
        let next = apply(self.expr, self.step, vec![self.shape.take(&mut state.iter().copied())], self.r)?;
        let mut after = Vec::new();
        if put(self.expr, &next, self.r, &mut after)? != *self.shape {
            return Err(format!("`{}`: a step is to give a state of the shape it was given", self.expr));
        }
        Ok((self.end(state)?, after))
    }

    /// A turn that could not be said: its why kept, the first met, and the lane taken as ended where it stands, so
    /// that the repeat comes to its end and the why is what it comes to.
    fn stopped(&mut self, why: String, lent: &dyn Lent<R>) -> R::Truth {
        self.refused.get_or_insert(why);
        lent.lent().holds(true)
    }
}

impl<R: Representation> Turn<R> for Said<'_, R> {
    fn ended(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> R::Truth {
        self.end(state).unwrap_or_else(|why| self.stopped(why, lent))
    }

    fn taken(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> (R::Truth, Vec<Held<R>>) {
        self.turn(state).unwrap_or_else(|why| (self.stopped(why, lent), state.to_vec()))
    }
}

/// `(repeat n step done? state)`, its arguments evaluated: the repeat handed to the representation, its turn the text's.
pub(super) fn repeated<R: Representation>(expr: &Expr, given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    let [n, step, done, state] = <[Meaning<R>; 4]>::try_from(given).map_err(|_| format!("`{expr}` is (repeat n step done? state)"))?;
    let bound = match n {
        Meaning::Known(k) if k == k.floor() && !k.is_below_zero() && k.about() <= MOST as f64 => k.about() as usize,
        _ => return Err(format!("`{expr}`: its turns are a whole number up to {MOST}, known while writing")),
    };
    let mut held = Vec::new();
    let shape = put(expr, &state, r, &mut held)?;
    let mut turn = Said { expr, step: &step, done: &done, shape: &shape, r, refused: None };
    let left = R::repeat(r, bound, held, &mut turn);
    match turn.refused {
        Some(why) => Err(why),
        None => Ok(shape.take(&mut left.into_iter())),
    }
}

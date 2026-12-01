//! An arrow narrowed: to where its inputs lie, before it runs, and the arrow that is left once that is used.
//!
//! This is a representation, `Narrowed`, like the others: the arrow is taken through it an operation at a time. What it
//! holds a number as is the value that number will be in the arrow that is left, with what is known of it: where
//! it lies, and how far the chip may be off. As it goes, it writes the arrow that is left.
//!
//! A comparison whose answer is known is not written, and a choice by a known truth is the number chosen, with
//! no choice left: what can never run is cut. That is partial evaluation, and here it is one more way of holding
//! a number. A truth counts as known only where the chip's own comparison must come out that way, however far
//! off its numbers are, so cutting never changes what a kernel gives.
//!
//! `folding` goes further, for a chip: an operation on numbers that are all known is done here and now, as the
//! reference does it, and the number it comes to is written in its place. The bits a kernel gives are the same.
//! But the number written is the rounded one, so an arrow that was folded no longer says what was said, and
//! is fit only to be compiled.

use crate::arrow::{Arith, Arrow, Held, Lent, Op, Representation, Turn, Value};
use crate::number::{Fraction, Interval, Truth};
use crate::represent::{Erred, Erring, Float32};

/// A number, as what is known of it: the value it is in the arrow that is left, where it lies and how far off
/// the chip may have it, and the f32 it is, where every number it was made from was said.
#[derive(Clone, Copy)]
pub struct Number {
    value: Value,
    lies: Erred,
    is: Option<f32>,
}

/// A truth: yes or no where that is known, and else the value it is in the arrow that is left.
#[derive(Clone, Copy)]
pub enum Whether {
    Known(bool),
    Left(Value),
}

/// The arrow that is left, as it is written.
struct Narrowed {
    left: Arrow,
    folding: bool,
}

impl Narrowed {
    /// A truth as a value of what is left: a known one said.
    fn truth_value(&mut self, truth: Whether) -> Value {
        match truth {
            Whether::Known(yes) => self.left.push(Op::Holds(yes)),
            Whether::Left(value) => value,
        }
    }

    /// A value of what is left, as held.
    fn value_of(&mut self, held: Held<Self>) -> Value {
        match held {
            Held::Number(number) => number.value,
            Held::Truth(truth) => self.truth_value(truth),
        }
    }

    /// A number or truth of what is left of which nothing is known: it may be any number, or none.
    fn unknown(was: &Held<Self>, value: Value) -> Held<Self> {
        match was {
            Held::Number(_) => {
                let lies = Erred::lowered(Interval::ANYWHERE.hull(Interval::NONE));
                Held::Number(Number { value, lies, is: None })
            }
            Held::Truth(_) => Held::Truth(Whether::Left(value)),
        }
    }

    /// A number an operation makes: the operation written into what is left, or, where folding, the number it
    /// comes to if that is known.
    fn made(&mut self, op: Op, lies: Erred, is: Option<f32>) -> Number {
        let said = is.filter(|_| self.folding).and_then(Fraction::of_f32).map(Op::Constant);
        Number { value: self.left.push(said.unwrap_or(op)), lies, is }
    }
}

impl Representation for Narrowed {
    type Number = Number;
    type Truth = Whether;

    fn constant(&mut self, value: Fraction) -> Number {
        Number { value: self.left.push(Op::Constant(value)), lies: Erring.constant(value), is: Some(Float32.constant(value)) }
    }

    /// Every operation one way: written into what is left, its error carried by `Erring`, and the f32 it is where
    /// every number it is made of was said.
    fn arith(&mut self, op: Arith, on: &[Number]) -> Number {
        let values: Vec<Value> = on.iter().map(|n| n.value).collect();
        let lies: Vec<Erred> = on.iter().map(|n| n.lies).collect();
        let is = on.iter().map(|n| n.is).collect::<Option<Vec<f32>>>().map(|is| Float32.arith(op, &is));
        self.made(Op::of(op, &values), Erring.arith(op, &lies), is)
    }

    fn above(&mut self, a: &Number, b: &Number) -> Whether {
        let known: Truth = Erring.above(&a.lies, &b.lies);
        let folded = a.is.zip(b.is).filter(|_| self.folding);
        match known.or(folded.map(|(a, b)| Float32.above(&a, &b))) {
            Some(yes) => Whether::Known(yes),
            None => Whether::Left(self.left.push(Op::Above(a.value, b.value))),
        }
    }

    fn choose(&mut self, when: &Whether, then: &Number, otherwise: &Number) -> Number {
        match *when {
            Whether::Known(true) => *then,
            Whether::Known(false) => *otherwise,
            Whether::Left(when) => Number {
                value: self.left.push(Op::Choose(when, then.value, otherwise.value)),
                lies: Erring.choose(&None, &then.lies, &otherwise.lies),
                is: None,
            },
        }
    }

    fn holds(&mut self, yes: bool) -> Whether {
        Whether::Known(yes)
    }

    /// Where it is known which, that one; where both are known and the same, that; where they are yes and no, the
    /// truth itself; else the choice, left.
    fn either(&mut self, when: &Whether, then: &Whether, otherwise: &Whether) -> Whether {
        match (*when, *then, *otherwise) {
            (Whether::Known(true), then, _) => then,
            (Whether::Known(false), _, otherwise) => otherwise,
            (_, Whether::Known(a), Whether::Known(b)) if a == b => Whether::Known(a),
            (when, Whether::Known(true), Whether::Known(false)) => when,
            (Whether::Left(when), then, otherwise) => {
                let mut left = |w: Whether| match w {
                    Whether::Known(yes) => self.left.push(Op::Holds(yes)),
                    Whether::Left(value) => value,
                };
                let (then, otherwise) = (left(then), left(otherwise));
                Whether::Left(self.left.push(Op::Choose(when, then, otherwise)))
            }
        }
    }

    /// A repeat held as one: where its end is known to hold at the start, nothing, since every turn keeps what it
    /// is given; else a repeat from a state of which nothing is known, its turn folded where it does not read the
    /// state. That is sound: what is decided of any state is decided at every turn. (Its first turn was once taken
    /// apart, unrolled, to fold what the start knows: on the card it made every walk's kernel 25 to 45% longer,
    /// and so twice as slow to make, and ran no faster, measured 2026-11-22.)
    fn repeat(lent: &dyn Lent<Self>, bound: usize, state: Vec<Held<Self>>, turn: &mut dyn Turn<Self>) -> Vec<Held<Self>> {
        if bound == 0 || matches!(turn.ended(lent, &state), Whether::Known(true)) {
            return state;
        }
        let (repeat, slots) = {
            let mut narrowed = lent.lent();
            let from: Vec<Value> = state.iter().map(|&held| narrowed.value_of(held)).collect();
            narrowed.left.open(&from, bound)
        };
        let slots: Vec<Held<Self>> = state.iter().zip(slots).map(|(was, value)| Self::unknown(was, value)).collect();
        let (end, next) = turn.taken(lent, &slots);
        let mut narrowed = lent.lent();
        let next: Vec<Value> = next.into_iter().map(|held| narrowed.value_of(held)).collect();
        let end = narrowed.truth_value(end);
        let left = narrowed.left.close(repeat, &next, end);
        state.iter().zip(left).map(|(was, value)| Self::unknown(was, value)).collect()
    }
}

/// An arrow narrowed to where its inputs lie, `within` an enclosure each: the arrow that is left. With `folding`, what is
/// left is also folded, for a chip.
pub fn narrowed(arrow: &Arrow, within: &[Interval], folding: bool) -> Arrow {
    let mut narrowed = Narrowed { left: Arrow::new(arrow.inputs().to_vec()), folding };
    let given: Vec<Number> = within
        .iter()
        .enumerate()
        .map(|(k, &lies)| Number { value: narrowed.left.input(k), lies: Erred::lowered(lies), is: None })
        .collect();
    for number in arrow.run(&mut narrowed, &given) {
        narrowed.left.output(number.value);
    }
    narrowed.left
}

/// Nothing known: an input may be any number at all.
pub const ANYWHERE: Interval = Interval::ANYWHERE;

/// An arrow folded for a chip: narrowed to anywhere, its inputs any number, and what was all said done now.
pub fn folded(arrow: &Arrow) -> Arrow {
    narrowed(arrow, &vec![ANYWHERE; arrow.inputs().len()], true)
}

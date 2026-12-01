//! Where each value lies, over a box of inputs: intervals.

use crate::arrow::{Arith, Representation};
use crate::number::{Fraction, Interval, Truth};

/// Where. A number is an enclosure of every value it could have, and an operation is itself on real numbers,
/// with nothing rounded: where an arrow's answer lies, in truth, when each input lies somewhere in an enclosure.
pub struct Enclosure;

impl Representation for Enclosure {
    type Number = Interval;
    type Truth = Truth;

    fn constant(&mut self, value: Fraction) -> Interval {
        Interval::around(value)
    }

    /// The arithmetic, an operation an arm.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        match (op, on) {
            (Arith::Add, [a, b]) => a.plus(*b),
            (Arith::Sub, [a, b]) => a.minus(*b),
            (Arith::Mul, [a, b]) => a.times(*b),
            (Arith::Div, [a, b]) => a.over(*b),
            (Arith::Sqrt, [a]) => a.root(),
            (Arith::Floor, [a]) => a.floor(),
            (Arith::Fma, [a, b, c]) => a.times(*b).plus(*c),
            _ => unreachable!("an operation is given as many as it takes"),
        }
    }

    /// A number times itself is never below 0, which the product of its enclosure with itself forgets where the
    /// number may lie on either side of 0.
    fn square(&mut self, a: &Interval) -> Interval {
        a.squared()
    }

    /// Yes where all of the first is above all of the second, no where none of it is, and neither otherwise; and
    /// neither where either may be no number, which is above nothing and below nothing.
    fn above(&mut self, a: &Interval, b: &Interval) -> Truth {
        if a.broken || b.broken {
            return None;
        }
        match (a.lo > b.hi, a.hi <= b.lo) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }

    /// Where the truth is neither, the answer may be either, and lies in the enclosure of both.
    fn choose(&mut self, when: &Truth, then: &Interval, otherwise: &Interval) -> Interval {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => then.hull(*otherwise),
        }
    }

    fn holds(&mut self, yes: bool) -> Truth {
        Some(yes)
    }

    /// Where it is not known which, it is known only where both are the same.
    fn either(&mut self, when: &Truth, then: &Truth, otherwise: &Truth) -> Truth {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => then.filter(|_| then == otherwise),
        }
    }
}

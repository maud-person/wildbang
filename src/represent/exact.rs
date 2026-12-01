//! Exactly: fractions, as said or as f32 holds what was said.

use std::fmt;

use crate::arrow::{Arith, Representation};
use crate::number::Fraction;

/// Exact. A number is a fraction and an operation is itself, with nothing rounded: what an arrow comes to in
/// truth. Where an operation makes no fraction that can be kept, the number is why (`Unkept`), and so is all that is
/// made of it: the first reason met is the one carried.
///
/// `as_given` asks a different question of the same arrow: every number that was said is first lowered to the
/// f32 a chip is given, and the arithmetic from there is exact. Between the two lies what rounding the numbers
/// cost, before any arithmetic was done.
pub struct Exact {
    pub as_given: bool,
}

/// Why a number is not kept exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unkept {
    /// A fraction too large to keep, or a number said that no f32 holds.
    TooLarge,
    /// A quotient over nothing.
    OverNothing,
    /// A root that is no fraction: of a number below nothing, or of one that is not a fraction's square.
    NoRoot,
}

impl fmt::Display for Unkept {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unkept::TooLarge => "too large to keep exactly",
            Unkept::OverNothing => "a quotient over nothing",
            Unkept::NoRoot => "its root is not a fraction",
        })
    }
}

impl Representation for Exact {
    type Number = Result<Fraction, Unkept>;
    type Truth = Result<bool, Unkept>;

    fn constant(&mut self, value: Fraction) -> Self::Number {
        if self.as_given { Fraction::of_f32(value.to_f32()).ok_or(Unkept::TooLarge) } else { Ok(value) }
    }

    /// The arithmetic, an operation an arm.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        match (op, on) {
            (Arith::Add, [a, b]) => (*a)?.plus((*b)?).ok_or(Unkept::TooLarge),
            (Arith::Sub, [a, b]) => (*a)?.minus((*b)?).ok_or(Unkept::TooLarge),
            (Arith::Mul, [a, b]) => (*a)?.times((*b)?).ok_or(Unkept::TooLarge),
            (Arith::Div, [a, b]) => match (*b)? {
                b if b.is_zero() => Err(Unkept::OverNothing),
                b => (*a)?.over(b).ok_or(Unkept::TooLarge),
            },
            (Arith::Sqrt, [a]) => (*a)?.root().ok_or(Unkept::NoRoot),
            (Arith::Floor, [a]) => Ok((*a)?.floor()),
            (Arith::Fma, [a, b, c]) => self.mul(a, b)?.plus((*c)?).ok_or(Unkept::TooLarge),
            _ => unreachable!("an operation is given as many as it takes"),
        }
    }

    /// Not known where either number is not kept.
    fn above(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Truth {
        Ok((*a)?.minus((*b)?).ok_or(Unkept::TooLarge)?.is_above_zero())
    }

    fn choose(&mut self, when: &Self::Truth, then: &Self::Number, otherwise: &Self::Number) -> Self::Number {
        if (*when)? { *then } else { *otherwise }
    }

    fn holds(&mut self, yes: bool) -> Self::Truth {
        Ok(yes)
    }

    fn either(&mut self, when: &Self::Truth, then: &Self::Truth, otherwise: &Self::Truth) -> Self::Truth {
        if (*when)? { *then } else { *otherwise }
    }
}

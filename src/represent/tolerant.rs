//! What a device may give, within a tolerance an operation: the spread of its answers.

use crate::arrow::{Arith, Representation};
use crate::number::{Fraction, Truth};
use std::fmt;

/// How many f32s each arithmetic operation of a device may be from IEEE's answer, counted along the line of f32s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tolerance([u32; Arith::ALL.len()]);

impl Tolerance {
    /// Every operation IEEE's.
    pub const IEEE: Tolerance = Tolerance([0; Arith::ALL.len()]);

    /// The same, but one operation within so many f32s.
    pub const fn within(self, op: Arith, f32s: u32) -> Tolerance {
        let mut each = self.0;
        each[op as usize] = f32s;
        Tolerance(each)
    }

    /// Each operation as far as the farther of the two allows.
    pub fn looser(self, other: Tolerance) -> Tolerance {
        Tolerance(std::array::from_fn(|k| self.0[k].max(other.0[k])))
    }

    /// How far an operation may be.
    fn of(self, op: Arith) -> u32 {
        self.0[op as usize]
    }

    /// Each operation, by its name as written, with how far it may be.
    fn each(self) -> [(&'static str, u32); 7] {
        Arith::ALL.map(|op| (op.name(), self.of(op)))
    }
}

/// The operations that may be off, and by how much: `sqrt within 1 f32 and / within 2 f32s, the rest IEEE's`.
impl fmt::Display for Tolerance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let off: Vec<String> = self
            .each()
            .into_iter()
            .filter(|&(_, f32s)| f32s > 0)
            .map(|(name, f32s)| format!("{name} within {}", crate::device::f32s(f32s as u64)))
            .collect();
        match off.as_slice() {
            [] => write!(f, "every operation IEEE's"),
            [one] => write!(f, "{one}, the rest IEEE's"),
            [first @ .., last] => write!(f, "{} and {last}, the rest IEEE's", first.join(", ")),
        }
    }
}

/// What a device may give whose every operation is held within so many f32s of IEEE's (`device::Holding`), as its
/// `Tolerance` says for each: a number is every f32 from `lo` to `hi`, the answers there could be. Each operation is taken at the corners of
/// what its operands may be, which, IEEE's rounding being monotone, are its least and greatest answers, and then
/// widened by the tolerance on each side. Such a device may take a number too small to be held in full as
/// nothing, so wherever a subnormal could be, nothing could be too. Where a NaN could come, anything could: the
/// card's arithmetic on a NaN is its own. A comparison is yes or no only where every answer agrees; where it
/// could go either way, a choice could take either number.
///
/// It is what a run on such a device is held to: what it gave must be one of the answers there could be. A
/// tolerance on each operation is not one on what an arrow gives, since it adds up through the arithmetic and
/// can turn a choice; this says what it adds up to.
pub struct Tolerant {
    pub tolerance: Tolerance,
}

/// The f32s an answer could be: from `lo` to `hi`, or anything at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spread {
    pub lo: f32,
    pub hi: f32,
    pub anything: bool,
}

impl Spread {
    /// One number, as it is given: and nothing too, where it is a subnormal.
    pub fn given(x: f32) -> Spread {
        Spread::between(x, x)
    }

    const ANYTHING: Spread = Spread { lo: f32::NEG_INFINITY, hi: f32::INFINITY, anything: true };

    /// Every f32 from the least of some answers to the greatest: anything, where one of them is a NaN.
    fn of(answers: &[f32]) -> Spread {
        if answers.iter().any(|x| x.is_nan()) {
            return Spread::ANYTHING;
        }
        let lo = answers.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = answers.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        Spread::between(lo, hi)
    }

    /// From one to the other, with nothing in it where it holds a subnormal.
    fn between(lo: f32, hi: f32) -> Spread {
        let small = lo < f32::MIN_POSITIVE && hi > -f32::MIN_POSITIVE;
        Spread { lo: if small { lo.min(0.0) } else { lo }, hi: if small { hi.max(0.0) } else { hi }, anything: false }
    }

    /// Whether an answer is one there could be. A NaN is one only where anything is.
    pub fn admits(&self, x: f32) -> bool {
        self.anything || (self.lo <= x && x <= self.hi)
    }

    fn hull(self, other: Spread) -> Spread {
        match self.anything || other.anything {
            true => Spread::ANYTHING,
            false => Spread::between(self.lo.min(other.lo), self.hi.max(other.hi)),
        }
    }
}

impl Tolerant {
    /// The answers there could be, at these corners, each so many f32s either way.
    fn widened(f32s: u32, corners: &[f32]) -> Spread {
        let mut spread = Spread::of(corners);
        if spread.anything {
            return spread;
        }
        for _ in 0..f32s {
            spread.lo = spread.lo.next_down();
            spread.hi = spread.hi.next_up();
        }
        Spread::between(spread.lo, spread.hi)
    }

    fn either(a: &Spread, b: &Spread) -> bool {
        a.anything || b.anything
    }
}

impl Representation for Tolerant {
    type Number = Spread;
    type Truth = Truth;

    /// A number that was said is given as its f32, exactly.
    fn constant(&mut self, value: Fraction) -> Spread {
        Spread::given(value.to_f32())
    }

    /// The arithmetic, an operation an arm.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        match (op, on) {
            (Arith::Add, [a, b]) => {
                if Tolerant::either(a, b) {
                    return Spread::ANYTHING;
                }
                Tolerant::widened(self.tolerance.of(Arith::Add), &[a.lo + b.lo, a.hi + b.hi])
            }
            (Arith::Sub, [a, b]) => {
                if Tolerant::either(a, b) {
                    return Spread::ANYTHING;
                }
                Tolerant::widened(self.tolerance.of(Arith::Sub), &[a.lo - b.hi, a.hi - b.lo])
            }
            (Arith::Mul, [a, b]) => {
                if Tolerant::either(a, b) {
                    return Spread::ANYTHING;
                }
                let corners = [a.lo * b.lo, a.lo * b.hi, a.hi * b.lo, a.hi * b.hi];
                Tolerant::widened(self.tolerance.of(Arith::Mul), &corners)
            }
            // Where what it divides by could be 0, the quotient could be an infinity or a NaN: anything. Elsewhere it is
            // monotone in each, and its corners are its ends.
            (Arith::Div, [a, b]) => {
                if Tolerant::either(a, b) || (b.lo <= 0.0 && b.hi >= 0.0) {
                    return Spread::ANYTHING;
                }
                let corners = [a.lo / b.lo, a.lo / b.hi, a.hi / b.lo, a.hi / b.hi];
                Tolerant::widened(self.tolerance.of(Arith::Div), &corners)
            }
            (Arith::Sqrt, [a]) => {
                if a.anything || a.lo < 0.0 {
                    return Spread::ANYTHING;
                }
                Tolerant::widened(self.tolerance.of(Arith::Sqrt), &[a.lo.sqrt(), a.hi.sqrt()])
            }
            (Arith::Floor, [a]) => {
                if a.anything {
                    return Spread::ANYTHING;
                }
                Tolerant::widened(self.tolerance.of(Arith::Floor), &[a.lo.floor(), a.hi.floor()])
            }
            // The product and sum are taken exactly and rounded once, so the answer is monotone in each operand, and the
            // corners of the three give the least and the greatest.
            (Arith::Fma, [a, b, c]) => {
                if Tolerant::either(a, b) || c.anything {
                    return Spread::ANYTHING;
                }
                let mut corners = Vec::with_capacity(8);
                for x in [a.lo, a.hi] {
                    for y in [b.lo, b.hi] {
                        for z in [c.lo, c.hi] {
                            corners.push(x.mul_add(y, z));
                        }
                    }
                }
                Tolerant::widened(self.tolerance.of(Arith::Fma), &corners)
            }
            _ => unreachable!("an operation is given as many as it takes"),
        }
    }

    fn above(&mut self, a: &Spread, b: &Spread) -> Truth {
        match (Tolerant::either(a, b), a.lo > b.hi, a.hi <= b.lo) {
            (true, _, _) => None,
            (_, true, _) => Some(true),
            (_, _, true) => Some(false),
            _ => None,
        }
    }

    fn choose(&mut self, when: &Truth, then: &Spread, otherwise: &Spread) -> Spread {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => then.hull(*otherwise),
        }
    }

    fn holds(&mut self, yes: bool) -> Truth {
        Some(yes)
    }

    /// Where the device may take either way, it may give either truth, unless both are the same.
    fn either(&mut self, when: &Truth, then: &Truth, otherwise: &Truth) -> Truth {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => then.filter(|_| then == otherwise),
        }
    }
}

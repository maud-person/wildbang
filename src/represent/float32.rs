//! The reference: IEEE 754 binary32, an operation at a time.

use crate::arrow::{Arith, Held, Lent, Representation, Turn};
use crate::number::Fraction;

/// The reference. A number is an f32, and an operation is IEEE 754's on binary32: the exact result, rounded to
/// the nearest f32, and to the even one of two equally near.
///
/// What an operation means on either chip is what it does here, bit for bit. This is where that is written, once,
/// and every run on a chip is held to it.
///
/// Rust does not fuse a product and a sum on its own, so `mul` and then `add` is two roundings here whatever the
/// machine it is built for. (Checked: the same bits as both chips' unfused kernels, and `fma` the same as their
/// fused ones.)
pub struct Float32;

impl Representation for Float32 {
    type Number = f32;
    type Truth = bool;

    /// The nearest f32 to what was said.
    fn constant(&mut self, value: Fraction) -> f32 {
        value.to_f32()
    }

    /// The arithmetic, an operation an arm.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        match (op, on) {
            // The sum, rounded.
            (Arith::Add, [a, b]) => a + b,
            // The difference, rounded.
            (Arith::Sub, [a, b]) => a - b,
            // The product, rounded.
            (Arith::Mul, [a, b]) => a * b,
            // The quotient, rounded. Over 0, an infinity, or NaN for 0 over 0.
            (Arith::Div, [a, b]) => a / b,
            // The root, rounded. Of a number below 0, NaN.
            (Arith::Sqrt, [a]) => a.sqrt(),
            // Exact: a whole number an f32 holds.
            (Arith::Floor, [a]) => a.floor(),
            // The product and the sum taken exactly, and rounded once.
            (Arith::Fma, [a, b, c]) => a.mul_add(*b, *c),
            _ => unreachable!("an operation is given as many as it takes"),
        }
    }

    /// Whether the first is greater. No, where either is a NaN.
    fn above(&mut self, a: &f32, b: &f32) -> bool {
        a > b
    }

    fn choose(&mut self, when: &bool, then: &f32, otherwise: &f32) -> f32 {
        if *when { *then } else { *otherwise }
    }

    fn holds(&mut self, yes: bool) -> bool {
        yes
    }

    fn either(&mut self, when: &bool, then: &bool, otherwise: &bool) -> bool {
        if *when { *then } else { *otherwise }
    }

    /// A repeat stopped where it has ended: exact, since the keep makes every turn after the end give what it was
    /// given (the end is of the state a turn is given, and the same state gives the same truth).
    fn repeat(lent: &dyn Lent<Self>, bound: usize, mut state: Vec<Held<Self>>, turn: &mut dyn Turn<Self>) -> Vec<Held<Self>> {
        for _ in 0..bound {
            if turn.ended(lent, &state) {
                break;
            }
            state = turn.taken(lent, &state).1;
        }
        state
    }
}

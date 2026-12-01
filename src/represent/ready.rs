//! When each value is ready, by the longest chain of its operations' latencies.

use crate::arrow::{Arith, Representation};
use crate::number::Fraction;

/// When. A number is the cycle at which a value is ready, and an operation is done its latency after the last
/// of its operands is: the latest of them, plus how long it takes. What an arrow comes to is the length of its
/// longest chain. Numbers that are said, and inputs, are taken to be there at the start.
///
/// The latencies are a chip's, in cycles. It is a lower bound on a run: it supposes a pipe is free for every
/// operation the moment its operands are ready.
#[derive(Clone, Copy, Debug)]
pub struct Ready {
    pub add: u32,
    pub sub: u32,
    pub mul: u32,
    pub div: u32,
    pub sqrt: u32,
    pub floor: u32,
    pub fma: u32,
    pub above: u32,
    pub choose: u32,
}

impl Representation for Ready {
    type Number = u32;
    type Truth = u32;

    fn constant(&mut self, _: Fraction) -> u32 {
        0
    }

    /// Ready its latency after the last of its operands.
    fn arith(&mut self, op: Arith, on: &[u32]) -> u32 {
        let latency = match op {
            Arith::Add => self.add,
            Arith::Sub => self.sub,
            Arith::Mul => self.mul,
            Arith::Div => self.div,
            Arith::Sqrt => self.sqrt,
            Arith::Floor => self.floor,
            Arith::Fma => self.fma,
        };
        on.iter().max().expect("an operation has operands") + latency
    }

    /// A truth is ready when its comparison is done.
    fn above(&mut self, a: &u32, b: &u32) -> u32 {
        a.max(b) + self.above
    }

    fn choose(&mut self, when: &u32, then: &u32, otherwise: &u32) -> u32 {
        when.max(then).max(otherwise) + self.choose
    }

    /// A truth said is ready at once, as a number said is.
    fn holds(&mut self, _: bool) -> u32 {
        0
    }

    /// A blend of masks, the same instruction as a blend of numbers.
    fn either(&mut self, when: &u32, then: &u32, otherwise: &u32) -> u32 {
        when.max(then).max(otherwise) + self.choose
    }
}

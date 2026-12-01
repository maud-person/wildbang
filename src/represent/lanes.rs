//! Lanes: N points at once, each in a lane of its own, as both chips run them.

use crate::arrow::{Arith, Arrow, Held, Lent, Representation, Turn, kept};
use crate::number::Fraction;

/// Lanes of a representation: a number is N of its numbers, a point's each, and an operation is its own in every
/// lane, the lanes never meeting; the N-th power of a model, which is a model. So what an arrow gives in a lane is
/// what it gives that point alone, bit for bit, by construction: each lane is the representation's own arithmetic.
///
/// What it buys is that the arrow is read once for N points: which operation comes next, and where its operands
/// lie, is decided once a lane's worth, and not again at every point.
///
/// A repeat goes until every lane has ended, a lane that has ended kept as it was, as the repeat's unrolling keeps
/// it; so a lane's turns after its end change nothing, and it gives what it would have stopping alone. A lane waits
/// on the slowest of its fellows, which is what a chip's group pays too (the census: `lanes`).
pub struct Lanes<R, const N: usize>(pub R);

impl<R: Representation<Truth = bool>, const N: usize> Representation for Lanes<R, N> {
    type Number = [R::Number; N];
    type Truth = [bool; N];

    fn constant(&mut self, value: Fraction) -> Self::Number {
        [self.0.constant(value); N]
    }

    /// The operation in every lane.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        let r = &mut self.0;
        match on {
            [a] => std::array::from_fn(|k| r.arith(op, &[a[k]])),
            [a, b] => std::array::from_fn(|k| r.arith(op, &[a[k], b[k]])),
            [a, b, c] => std::array::from_fn(|k| r.arith(op, &[a[k], b[k], c[k]])),
            _ => unreachable!("an operation takes one, two or three"),
        }
    }

    fn above(&mut self, a: &Self::Number, b: &Self::Number) -> [bool; N] {
        std::array::from_fn(|k| self.0.above(&a[k], &b[k]))
    }

    fn choose(&mut self, when: &[bool; N], then: &Self::Number, otherwise: &Self::Number) -> Self::Number {
        std::array::from_fn(|k| self.0.choose(&when[k], &then[k], &otherwise[k]))
    }

    fn holds(&mut self, yes: bool) -> [bool; N] {
        [yes; N]
    }

    fn either(&mut self, when: &[bool; N], then: &[bool; N], otherwise: &[bool; N]) -> [bool; N] {
        std::array::from_fn(|k| self.0.either(&when[k], &then[k], &otherwise[k]))
    }

    /// Until every lane has ended: each turn taken in every lane, and kept only where its lane had not ended.
    fn repeat(lent: &dyn Lent<Self>, bound: usize, mut state: Vec<Held<Self>>, turn: &mut dyn Turn<Self>) -> Vec<Held<Self>> {
        for _ in 0..bound {
            if turn.ended(lent, &state).iter().all(|&ended| ended) {
                break;
            }
            let (end, next) = turn.taken(lent, &state);
            state = kept(&mut *lent.lent(), &end, &state, next);
        }
        state
    }
}

/// How many points the reference takes at once: as many as a 5800 kernel's group.
pub const LANES: usize = 8;

/// The reference at many points, each point its inputs: what `Float32` gives at each alone, bit for bit, the points
/// taken `LANES` at a time. The last few are filled out with the last point again, and what it gives there dropped.
pub fn by_reference(arrow: &Arrow, points: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let mut gave = Vec::with_capacity(points.len());
    for batch in points.chunks(LANES) {
        let at = |k: usize| &batch[k.min(batch.len() - 1)];
        let inputs: Vec<[f32; LANES]> = (0..arrow.inputs().len()).map(|i| std::array::from_fn(|k| at(k)[i])).collect();
        let outputs = arrow.run(&mut Lanes::<_, LANES>(crate::represent::Float32), &inputs);
        gave.extend((0..batch.len()).map(|k| outputs.iter().map(|lane| lane[k]).collect()));
    }
    gave
}

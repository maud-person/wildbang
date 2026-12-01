//! Where each value lies over a box, tighter: the mean-value form beside the plain enclosure.
//!
//! It is two functors that were there, composed: the plain enclosure, and the tangent as bangscript says it
//! (`BAG/tangent.bang`). How a number's slope is made from its operands' is the tangent's rule for the operation,
//! lowered once into an arrow and run here on enclosures (`rule`); no slope's rule is said in Rust. What is said here
//! is only what the mean-value form adds: the meet, and where a slope is not sound to keep.

use std::sync::OnceLock;

use crate::arrow::{Arith, Arrow, Representation};
use crate::number::{Fraction, Interval, Truth};
use crate::represent::Enclosure;

/// Where, centred. A number over a box of inputs is held three ways: an enclosure of its value at the box's centre,
/// an enclosure of its values over the box, and an enclosure of its slope over the box along each input, where it has
/// one. By the mean-value theorem, a number that is smooth over the box lies within its value at the centre plus its
/// slope times how far the box reaches from the centre; that and the plain enclosure each hold every value, so it
/// lies in both, and an operation is taken on that meet (`tight`). Where intervals forget that two numbers move
/// together (r and z, in r + z), the slope remembers: a quotient by r + z is broken only where the meet may be 0.
///
/// The slope is kept where it is sound to: not where a number may be no number (it is no smooth function there), not
/// past a floor (which jumps), and not past a choice the box does not decide (its arms may jump apart). There the
/// number is held by its plain enclosure alone, which is what `Enclosure` would give: never looser than it.
pub struct Centred {
    /// How far the box reaches from its centre along each of its axes, at most `AXES`: an enclosure of the box less
    /// its centre.
    pub reach: Vec<Interval>,
}

/// The most axes a box has.
pub const AXES: usize = 8;

/// A slope: along each axis of the box, an enclosure; nothing past its axes.
type Slope = [Interval; AXES];

const FLAT: Slope = [Interval { lo: 0.0, hi: 0.0, broken: false }; AXES];

/// A number over a box: at its centre, over the box, and its slope along each axis (none, where it is not kept).
#[derive(Clone, Copy, Debug)]
pub struct Lies {
    pub at: Interval,
    pub over: Interval,
    pub slope: Option<Slope>,
}

impl Centred {
    /// The box's `k`-th axis, from `low` to `high`, its centre midway: it is itself, moving one along itself.
    pub fn input(&self, k: usize, low: Fraction, high: Fraction) -> Option<Lies> {
        let centre = low.plus(high)?.over(Fraction::whole(2))?;
        let mut slope = FLAT;
        slope[k] = Interval::point(1.0);
        Some(Lies { at: Interval::around(centre), over: Interval::around(low).hull(Interval::around(high)), slope: Some(slope) })
    }

    /// What reaches the box from outside it and does not move with it: anything, the same all over the box.
    pub fn anything(&self) -> Lies {
        Lies { at: Interval::ANYWHERE, over: Interval::ANYWHERE, slope: Some(FLAT) }
    }

    /// Where a number lies over the box, as tightly as is known: its plain enclosure, met with the mean-value form
    /// where its slope is kept and it is a number at the centre.
    pub fn tight(&self, n: &Lies) -> Interval {
        let Some(slope) = n.slope.filter(|s| !n.at.broken && s.iter().all(|d| !d.broken)) else { return n.over };
        let form = slope.iter().zip(&self.reach).fold(n.at, |sum, (d, r)| sum.plus(d.times(*r)));
        let (lo, hi) = (n.over.lo.max(form.lo), n.over.hi.min(form.hi));
        if lo > hi { n.over } else { Interval { lo, hi, broken: n.over.broken } }
    }

    /// A number made of others: at the centre, over the box, and its slope where each of theirs is kept; none where
    /// what it makes may be no number.
    fn made(&self, at: Interval, over: Interval, slope: Option<Slope>) -> Lies {
        Lies { at, over, slope: slope.filter(|_| !over.broken) }
    }
}

/// The tangent's rule for an operation, as `BAG/tangent.bang` says it, lowered once: an arrow from each operand's
/// value and motion, in turn, to the motion of what the operation makes. Of the operations a slope is kept through;
/// a floor has none here, since it jumps.
fn rule(op: Arith) -> &'static Arrow {
    static RULES: OnceLock<Vec<Option<Arrow>>> = OnceLock::new();
    let lowered = |op: Arith| {
        let operands: Vec<String> = (0..op.arity()).map(|k| format!("(record (v v{k}) (d d{k}))")).collect();
        let names: Vec<String> = (0..op.arity()).map(|k| format!("v{k} d{k}")).collect();
        let text = format!("(use std tangent) (lambda ({}) (get ((get tangent {}) {}) d))", names.join(" "), op.name(), operands.join(" "));
        let program = crate::expr::parse(&text).expect("a rule's text is read");
        crate::lang::lower(&program).unwrap_or_else(|why| panic!("the tangent's rule for `{}` is lowered: {why}", op.name()))
    };
    let rules = RULES.get_or_init(|| Arith::ALL.iter().map(|&op| (op != Arith::Floor).then(|| lowered(op))).collect());
    rules[op as usize].as_ref().expect("a slope is kept through this operation")
}

impl Centred {
    /// The slope of what an operation makes of some numbers, each given as where it lies over the box: along each
    /// axis of the box, the tangent's rule run on those enclosures and the numbers' slopes there. None where an
    /// operand's is not kept. Past the box's axes nothing moves.
    fn moved(&self, op: Arith, operands: &[(Interval, &Lies)]) -> Option<Slope> {
        let slopes: Vec<Slope> = operands.iter().map(|(_, n)| n.slope).collect::<Option<_>>()?;
        let mut moved = FLAT;
        for (k, along) in moved.iter_mut().enumerate().take(self.reach.len()) {
            let given: Vec<Interval> = operands.iter().zip(&slopes).flat_map(|(&(lies, _), slope)| [lies, slope[k]]).collect();
            *along = rule(op).run(&mut Enclosure, &given)[0];
        }
        Some(moved)
    }
}

impl Representation for Centred {
    type Number = Lies;
    type Truth = Truth;

    fn constant(&mut self, value: Fraction) -> Lies {
        Lies { at: Interval::around(value), over: Interval::around(value), slope: Some(FLAT) }
    }

    /// The arithmetic: at the centre and over the box, the plain enclosure's, of where each operand is known to lie
    /// (`tight`); the slope, the tangent's.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        // A floor jumps: no slope past it. And a fused product is a product and then a sum, each met as it is made.
        match (op, on) {
            (Arith::Floor, [a]) => return Lies { at: a.at.floor(), over: self.tight(a).floor(), slope: None },
            (Arith::Fma, [a, b, c]) => {
                let product = self.mul(a, b);
                return self.add(&product, c);
            }
            _ => {}
        }
        let at: Vec<Interval> = on.iter().map(|n| n.at).collect();
        let over: Vec<Interval> = on.iter().map(|n| self.tight(n)).collect();
        let operands: Vec<(Interval, &Lies)> = over.iter().copied().zip(on).collect();
        self.made(Enclosure.arith(op, &at), Enclosure.arith(op, &over), self.moved(op, &operands))
    }

    /// A square over the box is never below 0; its slope is a product's, of the number with itself.
    fn square(&mut self, a: &Lies) -> Lies {
        let over = self.tight(a);
        self.made(a.at.squared(), over.squared(), self.moved(Arith::Mul, &[(over, a), (over, a)]))
    }

    /// As `Enclosure` decides it, on the tight enclosures.
    fn above(&mut self, a: &Lies, b: &Lies) -> Truth {
        let (a, b) = (self.tight(a), self.tight(b));
        if a.broken || b.broken {
            return None;
        }
        match (a.lo > b.hi, a.hi <= b.lo) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }

    /// Where the box decides the truth, the arm it chooses; where it does not, either, with no slope, since the arms
    /// may jump apart where the truth turns.
    fn choose(&mut self, when: &Truth, then: &Lies, otherwise: &Lies) -> Lies {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => Lies { at: then.at.hull(otherwise.at), over: self.tight(then).hull(self.tight(otherwise)), slope: None },
        }
    }

    fn holds(&mut self, yes: bool) -> Truth {
        Some(yes)
    }

    fn either(&mut self, when: &Truth, then: &Truth, otherwise: &Truth) -> Truth {
        match when {
            Some(true) => *then,
            Some(false) => *otherwise,
            None => then.filter(|_| then == otherwise),
        }
    }
}

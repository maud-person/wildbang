//! The writer: a representation whose numbers are an arrow's own values, so that to say an operation on them is
//! to write it into the arrow. And arithmetic, written as arithmetic, on numbers in any representation.
//!
//! An arrow is the theory's own model: its operations, composed, and nothing else (Lawvere). Every other
//! representation is a functor out of it, and `Arrow::run` applies one. Code written once over any
//! representation is then every model at once: on `Float32` it is the reference; on `Tolerant`, what a device
//! may give; on the writer, the arrow itself, for a chip. That run on the writer and then on `Float32` gives the
//! bits run directly on `Float32` holds by construction, and is held by no test: each operation said here is pushed
//! as it is (below), and `Arrow::run` gives a representation each operation as it was pushed. Lowering keeps what
//! was said.
//!
//! The writer writes what it is told and nothing more: it simplifies nothing, since `x × 0` is not 0 where x is
//! an infinity, and a term that is not wanted is the saying code's to leave out. An operation said twice is made
//! once, as in any arrow.

use std::cell::RefCell;
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::arrow::{Arith, Arrow, Held, Lent, Op, Repeat, Representation, Turn, Value, unrolling};

/// A writer's value, a number or a truth.
fn held_value(held: &Held<Writer>) -> Value {
    match *held {
        Held::Number(v) | Held::Truth(v) => v,
    }
}

/// A value held as another of its kind was.
fn as_was(was: &Held<Writer>, v: Value) -> Held<Writer> {
    match was {
        Held::Number(_) => Held::Number(v),
        Held::Truth(_) => Held::Truth(v),
    }
}
use crate::number::Fraction;
use crate::poly::Poly;

/// The writer: an arrow being written. A repeat it is given it writes as a region, or, `unrolling`, as its
/// unrolling.
pub struct Writer {
    arrow: Arrow,
    unrolling: bool,
}

impl Writer {
    /// A writer of an arrow from these inputs.
    pub fn new(inputs: &[&str]) -> Writer {
        Writer { arrow: Arrow::new(inputs.iter().map(|&name| name.to_string()).collect()), unrolling: false }
    }

    /// A writer of an arrow from these inputs that writes each repeat as its unrolling: for a chip that does not loop.
    pub fn unrolling(inputs: &[&str]) -> Writer {
        Writer { unrolling: true, ..Writer::new(inputs) }
    }

    /// The value that is its k-th input.
    pub fn input(&self, k: usize) -> Value {
        self.arrow.input(k)
    }

    /// The arrow written, giving these values.
    pub fn finish(mut self, outputs: &[Value]) -> Arrow {
        for &output in outputs {
            self.arrow.output(output);
        }
        self.arrow
    }
}

impl Representation for Writer {
    type Number = Value;
    type Truth = Value;

    fn constant(&mut self, value: Fraction) -> Value {
        self.arrow.push(Op::Constant(value))
    }

    /// Every arithmetic operation, written.
    fn arith(&mut self, op: Arith, on: &[Value]) -> Value {
        self.arrow.push(Op::of(op, on))
    }

    fn above(&mut self, a: &Value, b: &Value) -> Value {
        self.arrow.push(Op::Above(*a, *b))
    }

    fn choose(&mut self, when: &Value, then: &Value, otherwise: &Value) -> Value {
        self.arrow.push(Op::Choose(*when, *then, *otherwise))
    }

    fn holds(&mut self, yes: bool) -> Value {
        self.arrow.push(Op::Holds(yes))
    }

    fn either(&mut self, when: &Value, then: &Value, otherwise: &Value) -> Value {
        self.arrow.push(Op::Choose(*when, *then, *otherwise))
    }

    /// A region: the turn written once, on the repeat's slots.
    fn repeat(lent: &dyn Lent<Self>, bound: usize, state: Vec<Held<Self>>, turn: &mut dyn Turn<Self>) -> Vec<Held<Self>> {
        if lent.lent().unrolling {
            return unrolling(lent, bound, state, turn);
        }
        let (repeat, slots) = lent.lent().opened(bound, &state);
        let (end, next) = turn.taken(lent, &slots);
        lent.lent().closed(repeat, &next, end)
    }
}

impl Writer {
    /// A region begun from a state: the repeat, and its slots, each held as the state's was.
    fn opened(&mut self, bound: usize, state: &[Held<Self>]) -> (Repeat, Vec<Held<Self>>) {
        let from: Vec<Value> = state.iter().map(held_value).collect();
        let (repeat, slots) = self.arrow.open(&from, bound);
        (repeat, state.iter().zip(slots).map(|(was, v)| as_was(was, v)).collect())
    }

    /// A region ended, with the state after a turn and its end: what the repeat leaves.
    fn closed(&mut self, repeat: Repeat, next: &[Held<Self>], end: Value) -> Vec<Held<Self>> {
        let after: Vec<Value> = next.iter().map(held_value).collect();
        let left = self.arrow.close(repeat, &after, end);
        next.iter().zip(left).map(|(was, v)| as_was(was, v)).collect()
    }
}

/// An arrow written by code over any representation: the code is given the writer and the arrow's inputs, and
/// says what the arrow gives.
pub fn written(inputs: &[&str], says: impl for<'r> FnOnce(&'r RefCell<Writer>, &[In<'r, Writer>]) -> Vec<In<'r, Writer>>) -> Arrow {
    tried(inputs, |writer, given| Ok(says(writer, given))).expect("what cannot fail does not")
}

/// An arrow written by code that may find it cannot say it: why not, where it cannot.
pub fn tried(
    inputs: &[&str], says: impl for<'r> FnOnce(&'r RefCell<Writer>, &[In<'r, Writer>]) -> Result<Vec<In<'r, Writer>>, String>,
) -> Result<Arrow, String> {
    let writer = RefCell::new(Writer::new(inputs));
    let given: Vec<In<Writer>> = (0..inputs.len())
        .map(|k| {
            let value = writer.borrow().input(k);
            In::of(&writer, value)
        })
        .collect();
    let gives: Vec<Value> = says(&writer, &given)?.iter().map(|n| n.n).collect();
    Ok(writer.into_inner().finish(&gives))
}

/// A number in a representation, beside the representation it is in, so that arithmetic on it is written as
/// arithmetic. A representation's numbers are copied freely, and so is this.
pub struct In<'r, R: Representation> {
    r: &'r RefCell<R>,
    n: R::Number,
}

impl<R: Representation> Clone for In<'_, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Representation> Copy for In<'_, R> {}

impl<'r, R: Representation> In<'r, R> {
    /// A number the representation already holds.
    pub fn of(r: &'r RefCell<R>, n: R::Number) -> In<'r, R> {
        In { r, n }
    }

    /// A number that is said, exactly.
    pub fn said(r: &'r RefCell<R>, value: Fraction) -> In<'r, R> {
        In::of(r, r.borrow_mut().constant(value))
    }

    /// A whole number.
    pub fn whole(r: &'r RefCell<R>, n: i64) -> In<'r, R> {
        In::said(r, Fraction::whole(n))
    }

    /// What the representation holds it as.
    pub fn held(self) -> R::Number {
        self.n
    }

    /// The representation it is in.
    pub fn within(self) -> &'r RefCell<R> {
        self.r
    }
}

/// Each arithmetic sign, as the representation's operation.
macro_rules! sign {
    ($trait:ident, $method:ident) => {
        impl<'r, R: Representation> $trait for In<'r, R> {
            type Output = In<'r, R>;

            fn $method(self, other: In<'r, R>) -> In<'r, R> {
                In::of(self.r, self.r.borrow_mut().$method(&self.n, &other.n))
            }
        }
    };
}

sign!(Add, add);
sign!(Sub, sub);
sign!(Mul, mul);
sign!(Div, div);

/// The other sign: times −1, which is exact, and is IEEE's negation but for the sign of a NaN.
impl<'r, R: Representation> Neg for In<'r, R> {
    type Output = In<'r, R>;

    fn neg(self) -> In<'r, R> {
        self * In::whole(self.r, -1)
    }
}

/// A polynomial's value at a point in a representation. Each term is written as its coefficient times its
/// powers, a coefficient of one not written and of minus one taken away; and nothing, where the polynomial is
/// nothing as said. So a term that is nothing is never written: that is decided here, from the exact polynomial.
/// [junction] At a point of space: of a polynomial that is still. One that mentions t is lowered at a moment, and
/// nothing that walks says one yet (a maze that says t is refused where it is read).
pub fn value<'r, R: Representation>(p: &Poly, at: [In<'r, R>; 3]) -> Option<In<'r, R>> {
    assert!(!p.mentions(crate::poly::SPACE), "`{p}` mentions t, and is lowered at a point of space alone");
    let r = at[0].r;
    let mut sum: Option<In<R>> = None;
    for (m, c) in p.terms() {
        let mut powers: Option<In<R>> = None;
        for (k, &e) in m.0.iter().take(crate::poly::SPACE).enumerate() {
            for _ in 0..e {
                powers = Some(match powers {
                    Some(p) => p * at[k],
                    None => at[k],
                });
            }
        }
        let size = match c.is_below_zero() {
            true => c.negated(),
            false => c,
        };
        let term = match (powers, size == Fraction::whole(1)) {
            (None, _) => In::said(r, size),
            (Some(p), true) => p,
            (Some(p), false) => In::said(r, size) * p,
        };
        sum = Some(match (sum, c.is_below_zero()) {
            (None, false) => term,
            (None, true) => -term,
            (Some(s), false) => s + term,
            (Some(s), true) => s - term,
        });
    }
    sum
}

/// Three polynomials at a point: where a chart takes it, or a slope. One that is nothing is nothing.
pub fn lowered<'r, R: Representation>(p: &[Poly; 3], at: [In<'r, R>; 3]) -> [In<'r, R>; 3] {
    let zero = In::whole(at[0].r, 0);
    std::array::from_fn(|k| value(&p[k], at).unwrap_or(zero))
}

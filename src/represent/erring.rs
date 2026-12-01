//! How far wrong f32 can be, proved from the arithmetic over a box of inputs.
//!
//! Erring is said in bangscript (`BAG/erring.bang`): a number is its value beside how far a chip may have it from
//! that, and each operation is itself on the values and, on the bounds, what its operands carry through it and one
//! rounding more. Here it is two functors that were there, composed: each of its rules, lowered once into an arrow,
//! run on enclosures (`Enclosure`). No rule of it is said in Rust. So what bangscript says of f32 is what is known
//! of an arrow before it runs: by `--over`, which shows it, and by `Narrowed`, which cuts by it.
//!
//! f32 parts from the numbers in four ways, and the text says each once, so that a bound holds of every arrow
//! because it holds of each operation: a result is rounded; one too small to be held in full is moved to a step; one
//! too large is an infinity, and has no bound; and what has no value, a root of what lies below 0 or a quotient by 0,
//! is no number (`Interval::broken`), of which no comparison is firm.

use std::sync::OnceLock;

use crate::arrow::{Arith, Arrow, Representation};
use crate::number::{Fraction, Interval, Truth};
use crate::represent::Enclosure;

/// A number as a chip's f32 arithmetic holds it: what it would be in truth lies in `ideal`, and rounding has
/// carried what was computed at most `off` from that. No bound at all is an `off` without end.
#[derive(Clone, Copy, Debug)]
pub struct Erred {
    pub ideal: Interval,
    pub off: f64,
}

/// Erring's rules as bangscript says them, each lowered once: an arrow on enclosures.
struct Rules {
    /// A number given, or said: from where it lies to how far lowering it to f32 may move it.
    given: Arrow,
    /// Each arithmetic operation: from each operand's value and bound, in turn, to the result's value and bound.
    arith: Vec<Arrow>,
    /// Whether the first is above the second: from each one's value and bound to the truth and whether it is firm,
    /// each a flag.
    above: Arrow,
    /// A choice, of numbers and of truths: from a truth and whether it is firm, each a flag, and each arm's two
    /// parts, to the chosen one's two parts.
    choose: Arrow,
    either: Arrow,
}

/// A text of bangscript among the libraries Erring is said in, lowered.
fn lowered(text: &str) -> Arrow {
    let program = crate::expr::parse(&format!("(use std erring) {text}")).expect("a rule's text is read");
    crate::lang::lower(&program).unwrap_or_else(|why| panic!("Erring's rule `{text}` is lowered: {why}"))
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let numbers = |n: usize| (0..n).map(|k| format!("v{k} o{k}")).collect::<Vec<_>>().join(" ");
        let held = |n: usize| (0..n).map(|k| format!("(record (v v{k}) (off o{k}))")).collect::<Vec<_>>().join(" ");
        let truth = |k: usize| format!("(record (t (holds t{k})) (firm (holds f{k})))");
        let arith = |op: Arith| {
            let made = format!("((get erring {}) {})", op.name(), held(op.arity()));
            lowered(&format!("(lambda ({}) (let ((made {made})) (list (get made v) (get made off))))", numbers(op.arity())))
        };
        let flags = "(list (flag (get made t)) (flag (get made firm)))";
        Rules {
            given: lowered("(lambda (x) (get (as-f32 x) off))"),
            arith: Arith::ALL.iter().map(|&op| arith(op)).collect(),
            above: lowered(&format!("(lambda ({}) (let ((made ((get erring above) {}))) {flags}))", numbers(2), held(2))),
            choose: lowered(&format!(
                "(lambda (t0 f0 {}) (let ((made ((get erring choose) {} {}))) (list (get made v) (get made off))))",
                numbers(2),
                truth(0),
                held(2)
            )),
            either: lowered(&format!(
                "(lambda (t0 f0 t1 f1 t2 f2) (let ((made ((get erring either) {} {} {}))) {flags}))",
                truth(0),
                truth(1),
                truth(2)
            )),
        }
    })
}

/// A bound as a rule is given it: itself, or, where there is none, what may be no number, which every rule carries
/// through whatever it is multiplied by. An end without end would not do: nothing times it is nothing.
fn bound_given(off: f64) -> Interval {
    match off.is_finite() {
        true => Interval::point(off),
        false => Interval::ANYWHERE.hull(Interval::NONE),
    }
}

/// A bound as a rule gives it: the most it may be; none, where it may be no number.
fn bound_made(off: Interval) -> f64 {
    match off.broken || off.hi.is_nan() {
        true => f64::INFINITY,
        false => off.hi.max(0.0),
    }
}

/// A truth as a rule is given it, and whether it is firm: each a flag, 1 or 0, or either where it is not known.
fn flags_given(truth: &Truth) -> [Interval; 2] {
    let flag = |yes: bool| Interval::point(if yes { 1.0 } else { 0.0 });
    match truth {
        Some(yes) => [flag(*yes), flag(true)],
        None => [flag(false).hull(flag(true)), flag(false)],
    }
}

/// A truth as a rule gives it, a flag and whether it is firm: known where it is firm, and then as the flag says.
fn truth_made(made: &[Interval]) -> Truth {
    let says = |flag: Interval| match (flag.broken, flag.lo >= 1.0, flag.hi <= 0.0) {
        (false, true, _) => Some(true),
        (false, _, true) => Some(false),
        _ => None,
    };
    says(made[1]).filter(|&firm| firm).and(says(made[0]))
}

impl Erred {
    /// A number that is said, or given, anywhere in an enclosure: lowering it to f32 is its one rounding.
    pub fn lowered(ideal: Interval) -> Erred {
        Erred { ideal, off: bound_made(rules().given.run(&mut Enclosure, &[ideal])[0]) }
    }

    /// As a rule is given it: where it lies, and its bound.
    fn given(&self) -> [Interval; 2] {
        [self.ideal, bound_given(self.off)]
    }
}

/// What a rule made of a number: where it lies, and its bound.
fn erred(made: &[Interval]) -> Erred {
    Erred { ideal: made[0], off: bound_made(made[1]) }
}

/// How far wrong. A number is an `Erred`, and each operation is Erring's rule for it, as bangscript says it, run on
/// enclosures: so an arrow comes to a bound on its error over a whole box of inputs, proved from the arithmetic and
/// not sampled. A truth is known only where it is firm: where the chip's comparison must come out so however far off
/// its numbers are, and then the true comparison comes out so too.
pub struct Erring;

impl Representation for Erring {
    type Number = Erred;
    type Truth = Truth;

    fn constant(&mut self, value: Fraction) -> Erred {
        Erred::lowered(Interval::around(value))
    }

    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number {
        let given: Vec<Interval> = on.iter().flat_map(Erred::given).collect();
        erred(&rules().arith[op as usize].run(&mut Enclosure, &given))
    }

    fn above(&mut self, a: &Erred, b: &Erred) -> Truth {
        truth_made(&rules().above.run(&mut Enclosure, &[a.given(), b.given()].concat()))
    }

    fn choose(&mut self, when: &Truth, then: &Erred, otherwise: &Erred) -> Erred {
        erred(&rules().choose.run(&mut Enclosure, &[flags_given(when), then.given(), otherwise.given()].concat()))
    }

    fn holds(&mut self, yes: bool) -> Truth {
        Some(yes)
    }

    fn either(&mut self, when: &Truth, then: &Truth, otherwise: &Truth) -> Truth {
        truth_made(&rules().either.run(&mut Enclosure, &[flags_given(when), flags_given(then), flags_given(otherwise)].concat()))
    }
}

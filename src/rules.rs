//! Rules: every rule, held to every way of taking it.
//!
//! A rule says two arrows from the same inputs are equal. Whether that is so depends on what a number is held
//! as. As numbers, exactly: it must be so, or the rule does not stand at all; and where each side is a polynomial
//! in the rule's holes (run in `BAG/polynomial.bang`, the holes its unknowns), it is proved so, everywhere, or
//! refused. As f32: it may fail by a rounding, and
//! a rule that admits it (`bits-may-differ`) is held to nothing there; one that does not is held to the bits.
//! On a chip: each side, compiled, must give what the reference gives.
//!
//! The operations themselves are held too, by `edges`: at every arrangement of the numbers at the edges of f32, what a
//! chip gives for one operation must be what the reference gives.
//!
//! Past that, each rule is tried at the same fixed points. That is evidence and not proof: a rule found equal at
//! every point tried may still differ at another. A rule found to differ is shown the point.

use std::cell::RefCell;
use std::rc::Rc;

use crate::arrow::{Arith, Arrow};
use crate::bound;
use crate::device::{self, Device, Kernel};
use crate::expr::{Expr, parse};
use crate::lang::{self, Meaning, Scope};
use crate::number::Fraction;
use crate::represent::{Exact, Float32};
use crate::solve::Rule;

/// How many points each rule is tried at.
const POINTS: usize = 64;

/// The points a rule with so many holes is tried at: tenths and eighths from -3 to 3, the same on every run.
/// Tenths are not f32s, so their sums and products round; eighths are, so some do not.
fn points(holes: usize) -> Vec<Vec<Fraction>> {
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        let bottom = if state >> 62 & 1 == 0 { 10 } else { 8 };
        let top = (state >> 33) % (6 * bottom + 1);
        Fraction::new(top as i128 - 3 * bottom as i128, bottom as i128).expect("a small fraction")
    };
    (0..POINTS).map(|_| (0..holes).map(|_| next()).collect()).collect()
}

/// Two f32s with the same bits, a NaN being any NaN.
fn same(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// A point, as it would be given: `a=0.3 b=-1.7`.
fn shown(holes: &[String], point: &[Fraction]) -> String {
    let given: Vec<String> = holes.iter().zip(point).map(|(hole, value)| format!("{hole}={value}")).collect();
    given.join(" ")
}

/// One place a chip and the reference give other bits: the point, by where it is among the points tried, what each
/// gave, and whether the chip's is held all the same, as its device is held (`Device::holding`).
struct Parted {
    at: usize,
    chip: f32,
    reference: f32,
    held: bool,
}

/// Compile an arrow for a chip and run it at every point, a lane a point: each place what it gives has other bits
/// than what the reference gives. `Err` where it could not be compiled or run.
fn against_reference(device: Device, arrow: &Arrow, points: &[Vec<f32>]) -> Result<Vec<Parted>, String> {
    device::start(device)?;
    let mut kernel = Kernel::new(device, arrow)?;
    let mut parted = Vec::new();
    // As many points at once as the kernel has lanes, the last of them repeated where they run out.
    for (batch, some) in points.chunks(kernel.lanes()).enumerate() {
        let lane = |at: usize, input: usize| some[at.min(some.len() - 1)][input];
        let inputs: Vec<Vec<f32>> =
            (0..arrow.inputs().len()).map(|input| (0..kernel.lanes()).map(|at| lane(at, input)).collect()).collect();
        let gave = kernel.run(&inputs)?.swap_remove(0);
        for (at, point) in some.iter().enumerate() {
            let reference = arrow.run(&mut Float32, point)[0];
            if !same(reference, gave[at]) {
                parted.push(Parted {
                    at: batch * kernel.lanes() + at,
                    chip: gave[at],
                    reference,
                    held: device.holding().allowed(arrow, point)[0].admits(gave[at]),
                });
            }
        }
    }
    Ok(parted)
}

/// What a chip gives for each side of a rule at every point, against the reference: `Err` with the first
/// difference, or with why a side could not be compiled.
fn on_chip(device: Device, sides: [&Arrow; 2], holes: &[String], points: &[Vec<Fraction>]) -> Result<(), String> {
    let given: Vec<Vec<f32>> = points.iter().map(|point| point.iter().map(|x| x.to_f32()).collect()).collect();
    for (side, arrow) in ["first", "second"].into_iter().zip(sides) {
        let parted = against_reference(device, arrow, &given)?;
        if let Some(parted) = parted.iter().find(|parted| !parted.held) {
            return Err(format!(
                "the {side} side differs at {}: the chip gives {:e} and the reference {:e}",
                shown(holes, &points[parted.at]),
                parted.chip,
                parted.reference
            ));
        }
    }
    Ok(())
}

/// Each side of a rule as the polynomial in its holes it is, where each is one: the arrow, given to a text as a
/// function written, run in polynomials said in bangscript (`BAG/polynomial.bang`) at its holes themselves, the
/// unknowns; as its terms are said. None where a side is no polynomial, which the text refuses.
fn polynomials(sides: [&Arrow; 2], holes: usize) -> Option<[Expr; 2]> {
    let cell = RefCell::new(Exact { as_given: false });
    let scope = lang::using(Scope::default(), &["std", "polynomial"], &cell).ok()?;
    let asked = parse(&format!("(get (apart (in (polynomials-in {holes}) side (unknowns-of {holes}))) terms)")).ok()?;
    let side = |arrow: &Arrow| {
        let scope = scope.with("side", Meaning::Written(Rc::new(arrow.clone())));
        lang::said_back(&lang::line(&asked.forms[0], &cell, scope).ok()?.1?)
    };
    Some([side(sides[0])?, side(sides[1])?])
}

/// A rule's two sides as numbers, exactly: what was found, as a line, and whether the rule stands by it. Where both
/// sides are polynomials in the holes, they are one polynomial or the rule does not stand: proved, everywhere. Else
/// they are tried at the points, which is evidence and not proof.
fn as_numbers(sides: [&Arrow; 2], holes: &[String], points: &[Vec<Fraction>]) -> (String, bool) {
    let exactly = |arrow: &Arrow, point: &[Fraction]| {
        let inputs: Vec<_> = point.iter().map(|&x| Ok(x)).collect();
        arrow.run(&mut Exact { as_given: false }, &inputs)[0]
    };
    let differ = points.iter().find_map(|point| {
        let (a, b) = (exactly(sides[0], point).ok()?, exactly(sides[1], point).ok()?);
        (a != b).then(|| format!("{}: {a} and {b}", shown(holes, point)))
    });
    match (polynomials(sides, holes.len()), differ) {
        (Some([a, b]), _) if a == b => ("  as numbers   equal everywhere: both sides are one polynomial in the holes\n".into(), true),
        (Some(_), None) => ("  as numbers   DIFFER: the sides are two polynomials in the holes. This rule does not stand\n".into(), false),
        (_, Some(at)) => (format!("  as numbers   DIFFER at {at}. This rule does not stand\n"), false),
        (None, None) => (format!("  as numbers   equal at {POINTS} points\n"), true),
    }
}

/// Hold each rule to every way of taking it: what was found, and whether every rule stands as it is written.
pub fn check(rules: &[Rule]) -> (String, bool) {
    let (mut text, mut stand) = (String::new(), true);
    for rule in rules {
        text += &format!("{}: {} = {}\n", rule.name, rule.from, rule.to);
        let (from, to) = match rule.arrows() {
            Ok(arrows) => arrows,
            Err(why) => {
                text += &format!("  cannot be taken as two arrows: {why}\n\n");
                stand = false;
                continue;
            }
        };
        let holes = rule.holes();
        let points = points(holes.len());

        let (said, stands) = as_numbers([&from, &to], &holes, &points);
        text += &said;
        stand &= stands;

        // As f32: by the bits.
        let differ = points.iter().find_map(|point| {
            let given: Vec<f32> = point.iter().map(|x| x.to_f32()).collect();
            let (a, b) = (from.run(&mut Float32, &given)[0], to.run(&mut Float32, &given)[0]);
            (!same(a, b)).then(|| format!("{}: {a} and {b}", shown(&holes, point)))
        });
        text += &match (differ, rule.same_bits) {
            (None, true) => format!("  as f32       the same bits at {POINTS} points\n"),
            (None, false) => format!("  as f32       the same bits at {POINTS} points, though the rule says bits-may-differ\n"),
            (Some(at), false) => {
                format!("  as f32       differ at {at}, as the rule says: bits-may-differ\n")
            }
            (Some(at), true) => {
                stand = false;
                format!("  as f32       DIFFER at {at}, and the rule does not say bits-may-differ\n")
            }
        };

        // As a bound: how far f32 can be from the truth on each side, with every hole anywhere from -3 to 3.
        let three = Fraction::new(3, 1).expect("three");
        let ends = vec![(Fraction::new(-3, 1).expect("minus three"), three); holes.len()];
        let (first, second) = (bound::over(&from, &ends).bound, bound::over(&to, &ends).bound);
        let wider = match (second <= first, second == first) {
            (_, true) => "the same on both sides",
            (true, _) => "the second side's is narrower",
            (false, _) => "the second side's is WIDER",
        };
        text += &format!("  as a bound   {wider}, each hole from -3 to 3: {first:.4e} and {second:.4e}\n");

        // On each chip: each side against the reference.
        for (device, name) in [(Device::Ryzen5800x, "5800"), (Device::Rtx3080, "3080")] {
            text += &match on_chip(device, [&from, &to], &holes, &points) {
                Ok(()) => format!("  on the {name}  both sides agree with the reference at {POINTS} points\n"),
                Err(why) => {
                    stand = false;
                    format!("  on the {name}  FAILS: {why}\n")
                }
            };
        }
        text += "\n";
    }
    (text, stand)
}

/// The numbers at the edges of f32: both zeros, the infinities, a NaN, the smallest and largest of the numbers
/// too small to be held in full (subnormals), the smallest and largest held in full, and a few plain ones.
const EDGES: [f32; 16] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    1.5,
    0.1,
    16_777_216.0,
    f32::EPSILON,
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::NAN,
    1e-45,
    -1.1754942e-38,
    f32::MIN_POSITIVE,
    f32::MAX,
    f32::MIN,
];

/// How many numbers spread over every f32 each operation is tried at, beside the edges.
const SPREAD: usize = 1 << 16;

/// Every operation, on each chip, at every arrangement of the edges, against the reference: what was found, and
/// whether each chip stands by the reference everywhere. (Nowhere do they part today. When one does and it is
/// meant, this is where a list of known differences goes, each held to still happening.)
pub fn edges() -> Vec<Edged> {
    let mut found = Vec::new();
    // Each arithmetic operation; and, since a truth is not something a kernel gives, `above` tried through a
    // `choose`, and the truths' logic through one more, a choice between truths: whether a and b are apart, either
    // above the other.
    let arithmetic = Arith::ALL.map(|arith| (arith.name().to_string(), arith.arity()));
    let truths = ["choose (above a b)", "choose (choose (above a b) yes (above b a))"].map(|said| (said.to_string(), 2));
    for (operation, takes) in arithmetic.into_iter().chain(truths) {
        let names: Vec<String> = ["a", "b", "c"][..takes].iter().map(|n| n.to_string()).collect();
        let body = parse(&format!("({operation} {})", names.join(" "))).expect("an operation");
        let arrow = lang::over(&names, &body.forms[0]).expect("an operation is lowered");
        // Every way of giving the inputs an edge each; then numbers spread over every f32 there is, their bits
        // taken one after another from a fixed sequence, so the tolerance a device is held to is tried away from
        // the edges too.
        let edges = EDGES.len().pow(names.len() as u32);
        let mut points: Vec<Vec<f32>> =
            (0..edges).map(|n| (0..names.len()).map(|k| EDGES[n / EDGES.len().pow(k as u32) % EDGES.len()]).collect()).collect();
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut bits = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            f32::from_bits((state >> 32) as u32)
        };
        for _ in 0..SPREAD {
            points.push((0..names.len()).map(|_| bits()).collect());
        }
        for (device, chip) in [(Device::Ryzen5800x, "5800"), (Device::Rtx3080, "3080")] {
            let tried = format!("{edges:>4} arrangements of the edges and {SPREAD} numbers");
            let edged = |held: bool, said: String| Edged { operation: operation.clone(), chip, tried: tried.clone(), held, said };
            let parted = match against_reference(device, &arrow, &points) {
                Ok(parted) => parted,
                Err(why) => {
                    found.push(edged(false, format!("FAILS: {why}")));
                    continue;
                }
            };
            // What it gives that has other bits than the reference, and is allowed all the same, is said: where a
            // subnormal or a NaN was given or is the answer (which the card may take as nothing, or as it makes
            // it), and how far the rest are. What is not allowed fails.
            let odd = |x: f32| x.is_nan() || (x != 0.0 && x.abs() < f32::MIN_POSITIVE);
            let flushed = |p: &&Parted| points[p.at].iter().any(|&x| odd(x)) || odd(p.reference);
            let (excused, rest): (Vec<&Parted>, Vec<&Parted>) = parted.iter().filter(|p| p.held).partition(flushed);
            let farthest = rest.iter().map(|p| device::f32s_apart(p.reference, p.chip)).max();
            let holding = device.holding();
            let mut said = match farthest {
                None => format!("each as the reference has it, {holding}"),
                Some(0) => format!("each as the reference has it, {holding}: where the bits differ it is a zero's sign"),
                Some(far) => format!("each as the reference has it, {holding}: the farthest {} from it", device::f32s(far)),
            };
            if !excused.is_empty() {
                said = format!("{said}; and other bits at {}, where a subnormal or a NaN was given or is the answer", excused.len());
            }
            let parted: Vec<&Parted> = parted.iter().filter(|p| !p.held).collect();
            found.push(match parted.first() {
                None => edged(true, said),
                Some(first) => edged(
                    false,
                    format!(
                        "{} PART from the reference, the first at {:?}: the chip gives {:e} ({:#010x}), the reference {:e} ({:#010x})",
                        parted.len(),
                        points[first.at],
                        first.chip,
                        first.chip.to_bits(),
                        first.reference,
                        first.reference.to_bits()
                    ),
                ),
            });
        }
    }
    // Both chips loop: a repeat, a truth among its state, and a repeat within a repeat (which the 5800 is given
    // unrolled), run at points across and past where every lane ends within its bounds, held to the reference bit
    // for bit.
    let points: Vec<Vec<f32>> =
        (-40..=20).map(|k| vec![k as f32 / 4.0]).chain([f32::NAN, f32::INFINITY, f32::NEG_INFINITY].map(|x| vec![x])).collect();
    for (name, arrow) in [("a repeat", nested_by(false)), ("a nested repeat", nested_by(true))] {
        for (device, chip) in [(Device::Ryzen5800x, "5800"), (Device::Rtx3080, "3080")] {
            let edged = |held: bool, said: String| Edged {
                operation: name.to_string(),
                chip,
                tried: format!("{:>4} points", points.len()),
                held,
                said,
            };
            found.push(match against_reference(device, &arrow, &points) {
                Ok(parted) if parted.is_empty() => edged(true, "each as the reference has it, bit for bit".into()),
                Ok(parted) => edged(false, format!("{} PART from the reference, the first at {:?}", parted.len(), points[parted[0].at])),
                Err(why) => edged(false, format!("FAILS: {why}")),
            });
        }
    }
    found
}

/// One operation on one chip, held to the reference at the edges of f32: what was tried, whether it held, and what
/// was found. The report says it as a line; the census keeps it as a row (`EDGED`).
pub struct Edged {
    pub operation: String,
    pub chip: &'static str,
    pub tried: String,
    pub held: bool,
    pub said: String,
}

/// The census's names for what `--edges` found, in the order a row gives them.
pub const EDGED: &str = "operation\tchip\theld\ttried\tsaid";

impl Edged {
    /// As the report says it.
    pub fn line(&self) -> String {
        format!("{:<18} on the {}  {}: {}\n", self.operation, self.chip, self.tried, self.said)
    }

    /// As the census keeps it, under `EDGED`.
    pub fn row(&self) -> String {
        let held = if self.held { "yes" } else { "no" };
        format!("{}\t{}\t{held}\t{}\t{}\n", self.operation, self.chip, self.tried.trim(), self.said)
    }
}

/// For i from x by one until i is above 3, at most 8 turns: t gains each j from 0 by one until j is above i, at most
/// 8 turns (or, not nested, gains i), and a truth turns over each turn of i. Gives t, or less t where the truth holds
/// at the end.
fn nested_by(within: bool) -> Arrow {
    use crate::arrow::Op;
    let mut a = Arrow::new(vec!["x".into()]);
    let said = |n| Op::Constant(Fraction::whole(n));
    let (x, zero, one, three) = (a.input(0), a.push(said(0)), a.push(said(1)), a.push(said(3)));
    let no = a.push(Op::Holds(false));
    let (outer, s) = a.open(&[x, zero, no], 8);
    let end = a.push(Op::Above(s[0], three));
    let left = match within {
        true => {
            let (inner, u) = a.open(&[zero, s[1]], 8);
            let stop = a.push(Op::Above(u[0], s[0]));
            let next = [a.push(Op::of(Arith::Add, &[u[0], one])), a.push(Op::of(Arith::Add, &[u[1], u[0]]))];
            a.close(inner, &next, stop)
        }
        false => vec![s[0], a.push(Op::of(Arith::Add, &[s[1], s[0]]))],
    };
    let yes = a.push(Op::Holds(true));
    let turned = a.push(Op::Choose(s[2], no, yes));
    let next = [a.push(Op::of(Arith::Add, &[s[0], one])), left[1], turned];
    let left = a.close(outer, &next, end);
    let negative = a.push(Op::of(Arith::Sub, &[zero, left[1]]));
    let gives = a.push(Op::Choose(left[2], negative, left[1]));
    a.output(gives);
    a
}

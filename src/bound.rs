//! Over a box: what can be said of an arrow when each input is known only to lie between two numbers.
//!
//! Where its answer lies, by `Enclosure`. How far the f32 answer can be from the true one anywhere in the box,
//! by `Erring`: a bound proved from the arithmetic. And, as a check on the proof, how far it was at some points
//! in the box, exactly: none may be farther than the bound. A point where the f32 answer is no number is held
//! too: there the enclosure must say the answer may be no number, or the bound must be no bound.

use crate::arrow::Arrow;
use crate::number::{Fraction, Interval};
use crate::represent::{Enclosure, Erred, Erring, Exact, Float32};

/// What was found of an arrow over a box.
pub struct Found {
    /// Where the true answer lies.
    pub lies: Interval,
    /// The most the f32 answer can be from the true one.
    pub bound: f64,
    /// The most it was, at the points tried.
    pub farthest: f64,
    /// At how many points it could be tried: those where the truth is a fraction that is kept.
    pub tried: usize,
    /// At how many points the f32 answer was no number, and at how many of them nothing said it might be.
    pub none: usize,
    pub unsaid: usize,
}

/// How many points in the box the bound is tried at, where the truth is a fraction there.
const POINTS: usize = 64;

/// The ends `--over` gives each input of an arrow, in the arrow's order: `a=0..1,b=-2..2`. One number is a box
/// of no width.
pub fn ends(text: &str, arrow: &Arrow) -> Result<Vec<(Fraction, Fraction)>, String> {
    let mut said: Vec<(&str, (Fraction, Fraction))> = Vec::new();
    for one in text.split(',').filter(|one| !one.trim().is_empty()) {
        let wrong = || format!("--over wants name=least..most, not \"{one}\"");
        let (name, range) = one.split_once('=').ok_or_else(wrong)?;
        let (least, most) = range.split_once("..").unwrap_or((range, range));
        let least = Fraction::parse(least.trim()).ok_or_else(wrong)?;
        let most = Fraction::parse(most.trim()).ok_or_else(wrong)?;
        if most.minus(least).is_none_or(|width| width.about() < 0.0) {
            return Err(format!("--over: \"{one}\" ends before it begins"));
        }
        said.push((name.trim(), (least, most)));
    }
    arrow
        .inputs()
        .iter()
        .map(|input| {
            let found = said.iter().rev().find(|(name, _)| name == input);
            found
                .map(|&(_, ends)| ends)
                .ok_or_else(|| format!("the program takes {}, and --over gives no ends for {input}", arrow.inputs().join(", ")))
        })
        .collect()
}

/// An arrow over a box.
pub fn over(arrow: &Arrow, ends: &[(Fraction, Fraction)]) -> Found {
    let boxes: Vec<Interval> = ends.iter().map(|&(least, most)| Interval::around(least).hull(Interval::around(most))).collect();
    let lies = arrow.run(&mut Enclosure, &boxes)[0];
    let lowered: Vec<Erred> = boxes.iter().map(|&each| Erred::lowered(each)).collect();
    let bound = arrow.run(&mut Erring, &lowered)[0].off;

    // Points in the box, the same on every run: each input some seventeenths of the way along. Seventeenths
    // are not f32s, so lowering them rounds, as most numbers do.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let (mut farthest, mut tried, mut none, mut unsaid): (f64, usize, usize, usize) = (0.0, 0, 0, 0);
    for _ in 0..POINTS {
        let point: Option<Vec<Fraction>> = ends
            .iter()
            .map(|&(least, most)| {
                state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                let along = Fraction::new((state >> 33) as i128 % 18, 17)?;
                least.plus(most.minus(least)?.times(along)?)
            })
            .collect();
        let Some(point) = point else { continue };
        let given: Vec<f32> = point.iter().map(|x| x.to_f32()).collect();
        let said: Vec<_> = point.iter().map(|&x| Ok(x)).collect();
        let f32_gave = arrow.run(&mut Float32, &given)[0];
        if f32_gave.is_nan() {
            none += 1;
            unsaid += usize::from(!lies.broken && bound.is_finite());
            continue;
        }
        let gave = Fraction::of_f32(f32_gave);
        let truth = arrow.run(&mut Exact { as_given: false }, &said)[0];
        if let Some(off) = gave.zip(truth.ok()).and_then(|(gave, truth)| gave.minus(truth)) {
            farthest = farthest.max(off.about().abs());
            tried += 1;
        }
    }
    Found { lies, bound, farthest, tried, none, unsaid }
}

/// What was found, in lines.
pub fn shown(found: &Found) -> String {
    let tried = match (found.tried, found.farthest <= found.bound) {
        (0, _) => "the truth is no fraction at the points tried, so the bound was not tried against it".into(),
        (tried, true) => format!("at {tried} points in it, the farthest was {:.4e}", found.farthest),
        (tried, false) => format!("at {tried} points in it, the farthest was {:.4e}: THE BOUND IS BROKEN", found.farthest),
    };
    let none = match (found.none, found.unsaid) {
        (0, _) => String::new(),
        (none, 0) => format!("           at {none} points the f32 answer was no number, as was said it might be\n"),
        (none, unsaid) => {
            format!("           at {none} points the f32 answer was no number, {unsaid} of them unsaid: THE ENCLOSURE IS BROKEN\n")
        }
    };
    format!(
        "  lies in  {}\n  as f32   within {:.4e} of the truth, anywhere in the box\n           {tried}\n{none}",
        found.lies, found.bound
    )
}

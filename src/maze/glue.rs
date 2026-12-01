//! The proofs of gluings: whether a chart carries one patch onto the other, and how it is crossed. The proof is a
//! text's (`BAG/gluings.bang`, `glued`), reckoned exactly in polynomials said in bangscript. Here a gluing is given
//! to it (each polynomial as its terms, each point as its numbers), what it comes to is read back (how the gluing is
//! crossed; for patches of two shapes, each centred with its gauges), and what it refuses is worded: its why is a
//! reason and the polynomials and points that show it, said here as school maths says them.

use std::cell::RefCell;

use super::*;
use crate::atom::Atom;
use crate::chart::Chart;
use crate::expr::Expr;
use crate::lang::{self, Meaning, Scope};
use crate::number::Fraction;
use crate::represent::Exact;
use crate::walk::{polynomial_given, polynomial_of, said_by};

impl Patch {
    /// What else a point of its surface must be within to be a point of it: what is said, or the room's other
    /// atoms.
    pub(super) fn bounded_by(&self, rooms: &[Room]) -> Result<Vec<Atom>, String> {
        match &self.within {
            Some(within) => within.atoms(),
            None => Ok(rooms[self.room].region.atoms().iter().filter(|&atom| *atom != self.surface).cloned().collect()),
        }
    }

    /// The patch, as the proof is given it: its surface, what bounds it, its centre where it is said about one; its
    /// cone where it is a cone's, and the cone's axis, from its point to where it is aimed; and, of a room said with
    /// `or`, the room's other alternatives, those that do not say the patch's surface, each its atoms.
    fn given(&self, rooms: &[Room]) -> Result<Meaning<Exact>, String> {
        let point = |p: &[Fraction; 3]| Meaning::List(p.map(Meaning::Known).into());
        let record = |fields: Vec<(&str, Meaning<Exact>)>| Meaning::Record(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
        let (cone, axis) = match &self.within {
            Some(cone @ Within::Cone { from, to, .. }) => {
                (polynomial_given(cone.atoms()?[0].g()), record(vec![("from", point(from)), ("to", point(to))]))
            }
            _ => (Meaning::Nothing, Meaning::Nothing),
        };
        let region = &rooms[self.room].region;
        let says = |piece: &&Vec<usize>| piece.iter().any(|&place| region.atoms()[place] == self.surface);
        let others = region
            .pieces()
            .iter()
            .filter(|piece| !says(piece))
            .map(|piece| Meaning::List(piece.iter().map(|&place| polynomial_given(region.atoms()[place].g())).collect()));
        let others = Meaning::List(others.collect());
        let centre = self.about.map_or(Meaning::Nothing, |c| Meaning::List(c.map(Meaning::Known).into()));
        let bounds = Meaning::List(self.bounded_by(rooms)?.iter().map(|atom| polynomial_given(atom.g())).collect());
        let surface = polynomial_given(self.surface.g());
        Ok(record(vec![("surface", surface), ("bounds", bounds), ("centre", centre), ("cone", cone), ("axis", axis), ("others", others)]))
    }
}

/// A point as it is said, `(list a b c)`.
fn point_of(said: &Expr) -> Option<[Fraction; 3]> {
    match said {
        Expr::List(items) => match &items[..] {
            [_, Expr::Number(a), Expr::Number(b), Expr::Number(c)] => Some([*a, *b, *c]),
            _ => None,
        },
        _ => None,
    }
}

/// What a list as it is said, `(list ...)`, holds.
fn listed(said: &Expr) -> &[Expr] {
    match said {
        Expr::List(items) if !items.is_empty() => &items[1..],
        _ => &[],
    }
}

/// A polynomial as it is said, `(record (terms ...))`, as school maths says it; and as the atom it is.
fn polynomial_said(said: &Expr) -> String {
    said_by(said, "terms").and_then(polynomial_of).map_or_else(|| said.to_string(), |g| g.to_string())
}

fn atom_of(said: &Expr) -> Result<Atom, String> {
    Atom::new(said_by(said, "terms").and_then(polynomial_of).ok_or_else(|| format!("`{said}` is no polynomial said"))?)
}

fn atom_said(said: &Expr) -> String {
    atom_of(said).map_or_else(|_| polynomial_said(said), |atom| atom.to_string())
}

/// A patch centred, as the proof gives it: `(record (centre point) (atoms (list (record (atom p) (degree k)) ...)))`.
fn centred_of(said: &Expr) -> Result<Centred, String> {
    let wrong = || format!("a patch centred came to `{said}`");
    let centre = said_by(said, "centre").and_then(point_of).ok_or_else(wrong)?;
    let gauged = |each: &Expr| -> Result<(Atom, u32), String> {
        let degree = match said_by(each, "degree") {
            Some(Expr::Number(k)) => k.about() as u32,
            _ => return Err(wrong()),
        };
        Ok((atom_of(said_by(each, "atom").ok_or_else(wrong)?)?, degree))
    };
    let atoms = listed(said_by(said, "atoms").ok_or_else(wrong)?).iter().map(gauged).collect::<Result<_, _>>()?;
    Ok(Centred { centre, atoms })
}

/// A refusal of the proof's, in words: by its reason, its evidence said as school maths says it.
fn worded(why: &Expr, a: &Patch, b: &Patch, chart: &Chart) -> String {
    let Some((reason, evidence)) = (match why {
        Expr::List(items) => match items.get(1) {
            Some(Expr::List(pair)) => match &pair[..] {
                [Expr::Symbol(reason), evidence] => Some((reason.as_str(), evidence)),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }) else {
        return format!("refused: {why}");
    };
    let atom = |key: &str| said_by(evidence, key).map_or("an atom".into(), atom_said);
    let polynomial = |key: &str| said_by(evidence, key).map_or("a polynomial".into(), polynomial_said);
    let point = |key: &str| said_by(evidence, key).and_then(point_of).map_or("a point".into(), |p| said_point(&p));
    let atoms = |key: &str| listed(said_by(evidence, key).unwrap_or(why)).iter().map(atom_said).collect::<Vec<_>>().join(", ");
    match reason {
        "not-carried-onto" => {
            format!("{chart} does not carry `{}` onto `{}`: through it, the second is `{}`", a.surface, b.surface, atom("seen"))
        }
        "patches-differ" => format!(
            "{chart} does not carry the second patch onto the first: on `{}`, the first is {} and the second, through the chart, {}",
            a.surface,
            atoms("ours"),
            atoms("theirs")
        ),
        "holds-nowhere" => format!("`{}` holds nowhere on `{}`: the patch is empty", atom("atom"), atom("surface")),
        "says-nothing" => format!("`{} ≤ 0` says nothing of x, y or z: it holds everywhere or nowhere", polynomial("of")),
        "one-centre" => "patches of two shapes are each said about a centre".into(),
        "cone-centre-unsaid" => "a cone's patch of a surface that is no plane is said about its centre, on the cone's axis".into(),
        "off-the-cones-axis" => {
            format!("the patch's centre {} is not on the axis of its cone, from {} to {}", point("said"), point("from"), point("to"))
        }
        "not-of-the-edge" => {
            "the patch is not proved to be of its room's edge: it may lie within another of the room's alternatives".into()
        }
        "cone-without-middle" => "the cone meets the plane in no conic with a middle: aim it more squarely".into(),
        "centre-said-apart" => format!("the patch's centre is {}, and it is said about {}", point("found"), point("said")),
        "not-on-surface" => format!("{} is not on `{}`", point("centre"), atom("surface")),
        "no-slope" => format!("`{}` has no slope at {}", atom("surface"), point("centre")),
        "not-inside" => format!("{} is not inside `{}`", point("centre"), atom("atom")),
        "no-gauge" => format!(
            "`{}` has no gauge about {}: on the plane touching `{}` there, it misses Euler's identity by {} as a plane and by {} as a \
             conic",
            atom("atom"),
            point("centre"),
            atom("surface"),
            polynomial("plane"),
            polynomial("conic")
        ),
        "centre-not-carried" => format!(
            "{chart} carries the first centre {} to {}, not to the second centre, {}",
            point("near"),
            point("carried"),
            point("far")
        ),
        "not-laid" => format!(
            "{chart} does not lay the plane touching `{}` at {} on the one touching `{}` at {}, out of the one room into the other",
            a.surface,
            point("near"),
            b.surface,
            point("far")
        ),
        _ => format!("refused: {why}"),
    }
}

/// What the proofs' text says (`BAG/gluings.bang`), reckoned exactly: it asks of polynomials it is given, and of none
/// by place; and how far a region may reach, where it covers one.
pub fn proofs(cell: &RefCell<Exact>) -> Result<Scope<Exact>, String> {
    proofs_in(None, cell)
}

/// The proofs' text for a maze that has a lap, or has every moment: what says t is asked over the lap alone.
fn proofs_in(lap: Option<Fraction>, cell: &RefCell<Exact>) -> Result<Scope<Exact>, String> {
    let given = Scope::default()
        .with("polynomials", Meaning::List([].into()))
        .with("far", Meaning::Known(crate::walk::FAR))
        .with("lap", lap.map_or(Meaning::Nothing, Meaning::Known));
    lang::using(given, &["std", "gluings"], cell)
}

/// A cone's two atoms, by the proofs' text (`BAG/gluings.bang`'s `cone-of`): a point is inside the cone where the
/// first holds, and ahead of the cone's point where the second does.
pub(super) fn coned(from: [Fraction; 3], to: [Fraction; 3], cos2: Fraction) -> Result<[Atom; 2], String> {
    let cell = RefCell::new(Exact { as_given: false });
    let point = |p: [Fraction; 3]| Meaning::List(p.map(Meaning::Known).into());
    let said = lang::call(&proofs(&cell)?, "cone-of", vec![point(from), point(to), Meaning::Known(cos2)], &cell)?;
    let said = lang::said_back(&said).ok_or("a cone came to what is not said")?;
    let atom = |terms: &Expr| Atom::new(polynomial_of(terms).ok_or("a coefficient too large to keep")?);
    match listed(&said) {
        [cone, ahead] => Ok([atom(cone)?, atom(ahead)?]),
        _ => Err(format!("a cone came to `{said}`")),
    }
}

/// The proofs' text, had once for the gluings of a maze.
pub(super) struct Proofs {
    cell: RefCell<Exact>,
    scope: Scope<Exact>,
}

impl Proofs {
    pub(super) fn had(lap: Option<Fraction>) -> Result<Proofs, String> {
        let cell = RefCell::new(Exact { as_given: false });
        let scope = proofs_in(lap, &cell)?;
        Ok(Proofs { cell, scope })
    }

    /// What the second patch's room is short of (`BAG/gluings.bang`, `short-of`): the atoms that bound the first
    /// patch on its surface, and are not among those that bound the second, seen through the chart. Of plain
    /// patches; of patches said about a centre, or a cone's, nothing.
    pub(super) fn short_of(&self, a: &Patch, b: &Patch, chart: &Chart, rooms: &[Room]) -> Result<Vec<Atom>, String> {
        let plain = |p: &Patch| p.about.is_none() && !matches!(p.within, Some(Within::Cone { .. }));
        if !(plain(a) && plain(b)) {
            return Ok(Vec::new());
        }
        let carries = Meaning::List(chart.to().iter().map(polynomial_given).collect());
        let said = lang::call(&self.scope, "short-of", vec![a.given(rooms)?, b.given(rooms)?, carries], &self.cell)?;
        let said = lang::said_back(&said).ok_or("what a gluing is short of came to what is not said")?;
        listed(&said).iter().map(atom_of).collect()
    }

    /// Whether an atom cuts a surface (`BAG/gluings.bang`, `cuts?`): whether it bounds a patch of it.
    pub(super) fn cuts(&self, atom: &Atom, surface: &Atom) -> Result<bool, String> {
        match lang::call(&self.scope, "cuts?", vec![polynomial_given(atom.g()), polynomial_given(surface.g())], &self.cell)? {
            Meaning::Holds(cuts) => Ok(cuts),
            _ => Err("whether an atom cuts a surface came to no truth known".into()),
        }
    }
}

impl Gluing {
    /// The gluing two patches and a chart make, where they make one: proved by the text (`BAG/gluings.bang`). A
    /// plain gluing's chart carries the second surface onto the first, inside to outside (through) or inside to
    /// inside (a fold), and the second patch onto the first, as is proved of them on the first surface. A gluing of
    /// two shapes, each said about a centre, lays the planes touching the surfaces at their centres on one another,
    /// each patch proved to have a gauge about its centre; it goes through.
    pub(super) fn proved(a: Patch, b: Patch, chart: Chart, rooms: &[Room], proofs: &Proofs) -> Result<Gluing, String> {
        let carries = Meaning::List(chart.to().iter().map(polynomial_given).collect());
        let said = match lang::call(&proofs.scope, "glued", vec![a.given(rooms)?, b.given(rooms)?, carries], &proofs.cell)? {
            Meaning::Refused(why) => return Err(worded(&why, &a, &b, &chart)),
            said => lang::said_back(&said).ok_or("a gluing's proof came to what is not said")?,
        };
        let crossing = match said_by(&said, "through") {
            Some(Expr::Symbol(yes)) if yes == "yes" => Crossing::Through,
            Some(Expr::Symbol(no)) if no == "no" => Crossing::Fold,
            _ => return Err(format!("a gluing's proof came to `{said}`")),
        };
        let centred = match said_by(&said, "centred").map(listed) {
            Some([near, far]) => Some((centred_of(near)?, centred_of(far)?)),
            _ => None,
        };
        Ok(Gluing { a, b, chart, crossing, centred })
    }
}

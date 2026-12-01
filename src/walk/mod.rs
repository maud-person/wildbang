//! The walk: a ray through a space, a step at a time, and what the walk is folded into, said in bangscript
//! (`BAG/walk.bang`) and written here into three arrows, `start ; stepⁿ ; finish`: from a point of the picture and
//! the eye to what the walk carries; from that to what it carries after a step; from that to a colour. They are
//! composed into one arrow with the step a repeat (`Arrows::whole`): n is its bound, known while writing, and the
//! repeat keeps a walk that has ended as it was. Each arrow is written by evaluating the walk's texts in the writer (`lang/`), so
//! the same saying is the reference on `Float32` and an arrow for a chip.
//!
//! What Rust says of a walk is only what bangscript cannot: the engine and the doors (`engine.rs`), which answer
//! from the exact polynomials and charts; and how what a walk carries is laid out among an arrow's numbers
//! (`carried.rs`). What is woven into a walk is a weave (`BAG/weaves.bang`): a stepper (`steppers.bang`), the
//! algebras it is folded into (`algebras`, said in the book, `BOOK/5-mazes.bangex.md`), and its turns.
//!
//! Every number the space says is a constant in the arrow, and a term that is nothing, as said, is not written:
//! that is what makes the arrows lean, and it is decided while writing, never while running.

mod carried;
mod engine;
mod eye;
#[cfg(test)]
mod tests;

use std::cell::RefCell;

use carried::Shape;
pub use engine::{polynomial_given, polynomial_of, said_by};
pub use eye::Mover;

use crate::arrow::{Arrow, Representation};
use crate::expr::{Expr, parse};
use crate::lang::{self, Meaning, Scope};
use crate::number::Fraction;
use crate::represent::Exact;
use crate::space::Space;
use crate::writer::{In, tried};

/// How far along a ray there is nothing: farther than any room or draw distance, so a ray that meets nothing goes
/// so far, and the haze has it.
pub const FAR: Fraction = Fraction::whole(1 << 20);

/// How far behind a ray a surface it rises through may be and still be met, at once: rounding can put a ray a
/// hair past a surface it is leaving. A length, along a heading that is a unit.
pub const HAIR: Fraction = Fraction::new(1, 4096).expect("a hair");

/// A gauge below this is nothing: at a patch's centre, where there is no ray to slide along.
pub const GAUGE_FLOOR: Fraction = Fraction::new(1, 1 << 20).expect("small");

/// Where the eye is, and how it looks: the room it is in, and the directions a picture's right and up edges and
/// its middle lie in from it, the first two as long as half the picture is wide and high at a distance of one.
#[derive(Clone, Copy)]
pub struct Eye<N> {
    pub at: [N; 3],
    pub room: N,
    pub right: [N; 3],
    pub up: [N; 3],
    pub forward: [N; 3],
}

/// The names of an eye's numbers, as an arrow takes them after a point of the picture.
pub const EYE: [&str; 13] =
    ["eye_x", "eye_y", "eye_z", "room", "right_x", "right_y", "right_z", "up_x", "up_y", "up_z", "forward_x", "forward_y", "forward_z"];

/// What a walk takes after the eye's numbers: the moment it is of, where its space says t; nothing, where the space
/// is still. Light takes no time, so a walk is of a slice, and its moment is one number a frame says.
pub fn frame(space: &Space) -> &'static [&'static str] {
    if space.moves() { &["moment"] } else { &[] }
}

impl<N: Copy> Eye<N> {
    /// Its numbers, in the order `EYE` names them.
    pub fn numbers(&self) -> Vec<N> {
        let mut numbers = self.at.to_vec();
        numbers.push(self.room);
        numbers.extend(self.right.iter().chain(&self.up).chain(&self.forward));
        numbers
    }
}

/// A walk's three arrows, how many times its step is taken, and where among a walk's numbers it says whether it
/// has ended and how many steps it took.
pub struct Arrows {
    /// From a point of the picture, x and y each from 0 to 1, and the eye's numbers (`EYE`), to a state.
    pub start: Arrow,
    /// From a state to the next.
    pub step: Arrow,
    /// From a state to a colour.
    pub finish: Arrow,
    pub turns: usize,
    pub ended: usize,
    pub taken: usize,
    /// What its space's own frame says after the eye (`frame`): the moment nothing, where the space says t. What a
    /// still of the maze is seen at.
    pub still: Vec<f32>,
    /// The ray whole as the language says it: start and the step repeated, one text (`rayed`).
    ray: Arrow,
    /// The walk whole as the language says it: its ray, and finish (`walked`).
    said: Arrow,
}

impl Arrows {
    /// Start, and then the step repeated, at most `turns` times: what a walk carries at its end, its numbers laid out
    /// as the start gives them. The repeat keeps a walk that has ended as it was, its end `(holds (ended-of state))`:
    /// said once, by the language (`BAG/walk.bang`'s `rayed`).
    pub fn ray(&self) -> Result<Arrow, String> {
        Ok(self.ray.clone())
    }

    /// The walk whole: start, the step repeated, and finish. One arrow from a point of the picture and the eye to
    /// a colour, as the language says it (`BAG/walk.bang`'s `walked`, which is `finish` of `rayed`); run on `Float32`,
    /// a ray's turns after its end are not taken. The three arrows are written from the same three texts, `started`,
    /// `step` and `finish`, so what is counted of the three (the census) is counted of the walk that is drawn.
    pub fn whole(&self) -> Result<Arrow, String> {
        Ok(self.said.clone())
    }

    /// The walk whole as a chip that loops is given it: what `Narrowed` leaves of it with the point and the eye
    /// anywhere, folded, its repeat held as one (a repeat from a state of which nothing is known).
    pub fn looped_for_a_chip(&self) -> Result<Arrow, String> {
        let whole = self.whole()?;
        Ok(crate::narrow::folded(&whole))
    }
}

/// The libraries a walk's texts are read among, after what the engine gives.
const LIBRARIES: [&str; 13] = [
    "std",
    "geometry",
    "doors",
    "hamiltonians",
    "bends",
    "cover",
    "linear",
    "singular",
    "danger",
    "steppers",
    "algebras",
    "weaves",
    "walk",
];

/// What a walk's texts say, in a representation: the engine's queries of a space, and the libraries; of no moment,
/// so of what is still.
#[cfg(test)]
fn said<R: Representation + 'static>(space: &Space, r: &RefCell<R>) -> Result<Scope<R>, String> {
    said_at(space, None, r)
}

/// What a walk's texts say at a moment, where one is given: of a space that says t, its slice then.
fn said_at<R: Representation + 'static>(space: &Space, moment: Option<In<'_, R>>, r: &RefCell<R>) -> Result<Scope<R>, String> {
    // Of a space that has a lap, the moment is taken modulo it, from half a lap before nothing to half a lap after:
    // m − lap · floor(m / lap + 1/2). Once a walk, before any point of it: a normal form that asks nothing of x, y, z.
    let moment = moment.map(|moment| match space.lap() {
        Some(lap) => {
            let (lap, half) = (In::said(r, lap), In::said(r, Fraction::parse("1/2").expect("a half is a fraction")));
            let laps = (moment / lap + half).held();
            let whole = r.borrow_mut().floor(&laps);
            moment - lap * In::of(r, whole)
        }
        None => moment,
    });
    lang::using(engine::given(space, moment.map(In::held)), &LIBRARIES, r)
}

/// The keys a weave says.
const WEAVE: [&str; 3] = ["steps", "folds", "turns"];

/// Whether a meaning is a weave: a record of a stepper, its folds and its turns.
fn is_weave<R: Representation>(meaning: &Meaning<R>) -> bool {
    WEAVE.iter().all(|key| meaning.field(key).is_some())
}

/// A room's own box (`BAG/cover.bang`'s `seek-box`): a low point and a high one, no point of the room outside them;
/// nothing, of a room with no end on some side.
pub fn own_box(space: &Space, room: usize) -> Result<Option<[[Fraction; 3]; 2]>, String> {
    let r = RefCell::new(Exact { as_given: false });
    let scope =
        lang::using(engine::reckoning(space), &["std", "geometry", "hamiltonians", "bends", "cover", "linear", "singular", "danger"], &r)?;
    let sought = lang::call(&scope, "seek-box", vec![Meaning::Known(Fraction::whole(room as i64))], &r)?;
    let point = |m: &Meaning<Exact>| match m {
        Meaning::List(v) => match &v[..] {
            [Meaning::Known(x), Meaning::Known(y), Meaning::Known(z)] => Ok([*x, *y, *z]),
            _ => Err("a room's box is two points said".to_string()),
        },
        _ => Err("a room's box is two points said".to_string()),
    };
    match (sought.field("box"), sought.field("endless")) {
        (_, Some(Meaning::Holds(true))) => Ok(None),
        (Some(Meaning::List(ends)), _) if ends.len() == 2 => Ok(Some([point(&ends[0])?, point(&ends[1])?])),
        _ => Err("a room's box is two points said".into()),
    }
}

/// Each room's danger (`BAG/danger.bang`'s `danger-reckoned`): reckoned once for a space, exactly, with what the
/// engine gives but the dangers themselves, and kept with it.
fn dangers(space: &Space) -> &[Vec<[[Fraction; 3]; 2]>] {
    space.dangers.get_or_init(|| {
        // [junction] A space that says t has a danger at each moment, and none is reckoned yet: a danger is boxes of
        // space, found once, while writing.
        if space.moves() {
            return vec![Vec::new(); space.rooms().len()];
        }
        let r = RefCell::new(Exact { as_given: false });
        let scope = lang::using(
            engine::reckoning(space),
            &["std", "geometry", "hamiltonians", "bends", "cover", "linear", "singular", "danger"],
            &r,
        )
        .expect("the danger's libraries are said");
        let point = |m: &Meaning<Exact>| match m {
            Meaning::List(v) => match &v[..] {
                [Meaning::Known(x), Meaning::Known(y), Meaning::Known(z)] => [*x, *y, *z],
                _ => panic!("a danger's box is two points said"),
            },
            _ => panic!("a danger's box is two points said"),
        };
        (0..space.rooms().len())
            .map(|room| match lang::call(&scope, "danger-reckoned", vec![Meaning::Known(Fraction::whole(room as i64))], &r) {
                Ok(Meaning::List(boxes)) => boxes
                    .iter()
                    .map(|b| match b {
                        Meaning::List(ends) => [point(&ends[0]), point(&ends[1])],
                        _ => panic!("a danger's box is two points said"),
                    })
                    .collect(),
                other => panic!("a room's danger is reckoned: {}", other.map_or_else(|e| e, |m| m.what().to_string())),
            })
            .collect()
    })
}

/// A singularity of a room, as `BAG/singular.bang` finds it: a point where a wall is singular (proved in a box,
/// and exactly where the simplest point in it is), or a box where the room's Hamiltonian may break.
pub struct Singularity {
    pub room: usize,
    pub kind: Broken,
    pub proved: bool,
    pub point: Option<[Fraction; 3]>,
    pub low: [Fraction; 3],
    pub high: [Fraction; 3],
}

/// What a singularity is: a point where a wall is singular, a box where a Hamiltonian may break, or, for a room with
/// no end, the box it was sought within.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broken {
    Wall,
    Hamiltonian,
    Sought,
}

/// As the census and the gate's page say it.
impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Broken::Wall => "a singular point of its wall",
            Broken::Hamiltonian => "where its Hamiltonian may break",
            Broken::Sought => "sought only within this box: the room has no end",
        })
    }
}

/// Every singularity of each room of a space (`BAG/singular.bang`'s `singularities-of`), reckoned exactly.
pub fn singularities(space: &Space) -> Result<Vec<Singularity>, String> {
    // [junction] Of a space that is still: one that says t has its singularities a moment each, not sought yet.
    if space.moves() {
        return Ok(Vec::new());
    }
    let r = RefCell::new(Exact { as_given: false });
    let scope =
        lang::using(engine::reckoning(space), &["std", "geometry", "hamiltonians", "bends", "cover", "linear", "singular", "danger"], &r)?;
    let point = |m: &Meaning<Exact>| -> Option<[Fraction; 3]> {
        match m {
            Meaning::List(v) => match &v[..] {
                [Meaning::Known(x), Meaning::Known(y), Meaning::Known(z)] => Some([*x, *y, *z]),
                _ => None,
            },
            _ => None,
        }
    };
    let ends = |m: &Meaning<Exact>| -> Result<([Fraction; 3], [Fraction; 3]), String> {
        match m {
            Meaning::List(v) if v.len() == 2 => Ok((point(&v[0]).ok_or("a box's low")?, point(&v[1]).ok_or("a box's high")?)),
            _ => Err("a singularity's box is two points said".into()),
        }
    };
    let mut found = Vec::new();
    for room in 0..space.rooms().len() {
        let said = lang::call(&scope, "singularities-of", vec![Meaning::Known(Fraction::whole(room as i64))], &r)?;
        if let Some(Meaning::List(points)) = said.field("points") {
            for p in points.iter() {
                let (low, high) = ends(p.field("box").ok_or("a singular point's box")?)?;
                let proved = matches!(p.field("proved"), Some(Meaning::Holds(true)));
                let point = p.field("point").and_then(point);
                found.push(Singularity { room, kind: Broken::Wall, proved, point, low, high });
            }
        }
        if let Some(Meaning::List(breaks)) = said.field("breaks") {
            for b in breaks.iter() {
                let (low, high) = ends(b)?;
                found.push(Singularity { room, kind: Broken::Hamiltonian, proved: false, point: None, low, high });
            }
        }
        // A room with no end is sought only so far, and that is said, not left unsaid.
        if let Some(sought @ Meaning::List(_)) = said.field("sought") {
            let (low, high) = ends(sought)?;
            found.push(Singularity { room, kind: Broken::Sought, proved: false, point: None, low, high });
        }
    }
    Ok(found)
}

/// How far from the middle, each way, a hair is proved enough (`BAG/steppers.bang`'s `enough-within`): f32 puts the
/// point a step comes to within a hair of where the step says, all over the cube so far about the middle. Reckoned
/// exactly, of no space: it is of f32 and the hair alone.
pub fn hair_reach() -> Result<Fraction, String> {
    let r = RefCell::new(Exact { as_given: false });
    let scope = Scope::default().with("far", Meaning::Known(FAR)).with("hair", Meaning::Known(HAIR));
    let scope = lang::using(scope, &["std", "geometry", "steppers"], &r)?;
    match lang::call(&scope, "enough-within", vec![Meaning::Known(HAIR)], &r)? {
        Meaning::Known(reach) => Ok(reach),
        other => Err(format!("how far a hair is enough is a number said, not {}", other.what())),
    }
}

/// The ways of walking `BAG/weaves.bang` says, by name, in the order it says them.
pub fn weaves() -> Vec<String> {
    let r = RefCell::new(Exact { as_given: false });
    // With no space, no room says a Hamiltonian, and none has a danger.
    let scope =
        Scope::default().with("said-hamiltonians", Meaning::List(Vec::new().into())).with("dangers", Meaning::List(Vec::new().into()));
    let scope = lang::using(scope, &LIBRARIES, &r).expect("the walk's libraries are said");
    scope.said().into_iter().filter(|(_, meaning)| is_weave(meaning)).map(|(name, _)| name.to_string()).collect()
}

/// The Hamiltonians a room may say (the library `hamiltonians`, said in `BOOK/4-spaces.bangex.md`), by name, in the order
/// it says them, each with how many numbers it takes. Read once a run.
pub fn hamiltonians() -> &'static [(String, usize)] {
    static READ: std::sync::OnceLock<Vec<(String, usize)>> = std::sync::OnceLock::new();
    READ.get_or_init(|| {
        let r = RefCell::new(Exact { as_given: false });
        let scope = lang::using(Scope::default(), &["std", "hamiltonians"], &r).expect("the Hamiltonians' library is said");
        match scope.get("hamiltonians") {
            Some(Meaning::Record(fields)) => {
                fields.iter().map(|(name, hamiltonian)| (name.clone(), hamiltonian.takes().unwrap_or(0))).collect()
            }
            _ => Vec::new(),
        }
    })
}

/// A room's Hamiltonian as its maths: the Hamiltonians' library run in the maths (`represent::Latex`), on symbols, so
/// that what is said is what the walk runs. A Hamiltonian is said `H` of a position (x, y, z) and a momentum (p_x, p_y,
/// p_z); a family, each member `H_s`, and the member s that holds at a position. Each an equation, as LaTeX's maths:
/// the Hamiltonian's, then where it is so, its member and each part it says more than once, named.
pub fn hamiltonian_said(name: &str, numbers: &[Fraction]) -> Result<(String, Vec<String>), String> {
    use crate::expr::parse;
    let r = RefCell::new(crate::represent::Latex::default());
    let symbols = |names: &[&str]| -> Meaning<crate::represent::Latex> {
        Meaning::List(names.iter().map(|n| Meaning::Number(r.borrow_mut().symbol(n))).collect::<Vec<_>>().into())
    };
    let scope = lang::using(Scope::default(), &["std", "hamiltonians"], &r)?
        .with("x", symbols(&["x", "y", "z"]))
        .with("p", symbols(&["p_x", "p_y", "p_z"]))
        .with("s", Meaning::Number(r.borrow_mut().symbol("s")));
    let given: Vec<String> = numbers.iter().map(ToString::to_string).collect();
    let made = format!("((get hamiltonians {name}) {})", given.join(" "));
    let said = |text: &str| -> Result<usize, String> {
        let form = &parse(text).map_err(|e| e.to_string())?.forms[0];
        match lang::line(form, &r, scope.clone())?.1 {
            Some(Meaning::Number(k)) => Ok(k),
            other => Err(format!("`{text}` is not a number: {}", other.map_or("nothing", |m| m.what()))),
        }
    };
    let has = |key: &str| {
        let form = &parse(&format!("(has? {made} {key})")).expect("a question").forms[0];
        matches!(lang::line(form, &r, scope.clone()).map(|(_, m)| m), Ok(Some(Meaning::Holds(true))))
    };
    let (lefts, roots) = match has("H") {
        true => (vec!["H"], vec![said(&format!("((get {made} H) x p)"))?]),
        false => (vec!["H_s", "s"], vec![said(&format!("(((get {made} family) s) x p)"))?, said(&format!("((get {made} member) x)"))?]),
    };
    let (terms, named) = r.borrow().said(&roots);
    let mut equations = lefts.iter().zip(terms).map(|(left, term)| format!("{left} = {term}"));
    let first = equations.next().expect("a Hamiltonian");
    Ok((first, equations.chain(named.into_iter().map(|(name, term)| format!("{name} = {term}"))).collect()))
}

/// The most steps a walk may take: each is written into the walk's arrow, so they are kept few.
const MOST_TURNS: usize = 1 << 12;

/// A walk: a way of walking, said in bangscript, over a space.
pub struct Walk<'s> {
    space: &'s Space,
    /// The weave as said: a name `BAG/weaves.bang` says, or a weave's text.
    weave: Expr,
    /// The most steps it takes.
    pub turns: usize,
}

/// The walk's texts, read in a representation, and its weave.
struct Read<R: Representation> {
    scope: Scope<R>,
    weave: Meaning<R>,
}

impl<'s> Walk<'s> {
    /// A walk of a space, by a weave: one `BAG/weaves.bang` names, or one said, `(record (steps ...) (folds (list
    /// ...)) (turns n))`, among its names.
    pub fn new(space: &'s Space, said: &str) -> Result<Walk<'s>, String> {
        let program = parse(said).map_err(|e| format!("the weave `{said}`: {e}"))?;
        let [said] = &program.forms[..] else {
            return Err(format!("`{said}` is not one weave"));
        };
        let walk = Walk { space, weave: said.clone(), turns: 0 };
        let read = walk.read(&RefCell::new(Exact { as_given: false }))?;
        let count = |turns: Option<&Meaning<Exact>>| match turns {
            Some(Meaning::Known(n)) if *n == n.floor() && !n.is_below_zero() && n.about() <= MOST_TURNS as f64 => Ok(n.about() as usize),
            _ => Err(format!("`{said}`: its turns are to be a whole number of steps up to {MOST_TURNS}, known while writing")),
        };
        let mut turns = count(read.weave.field("turns"))?;
        // Where light bends, a ray marches by short steps: as many turns as the march says, if the weave has fewer.
        if space.curved() {
            let march = read.weave.field("march").or_else(|| read.scope.get("march"));
            turns = turns.max(count(march.and_then(|m| m.field("turns")))?);
        }
        Ok(Walk { turns, ..walk })
    }

    /// What it is, in words: its weave, as said.
    pub fn said(&self) -> String {
        let Expr::Symbol(name) = &self.weave else {
            return self.weave.to_string();
        };
        let said = lang::library_said("weaves", name);
        said.map_or(name.clone(), |value| format!("{name} = {value}"))
    }

    /// The walk's texts and its weave, read in a representation, of no moment.
    fn read<R: Representation + 'static>(&self, r: &RefCell<R>) -> Result<Read<R>, String> {
        self.read_at(r, None)
    }

    /// The walk's texts and its weave, read in a representation at a moment, where one is given.
    fn read_at<R: Representation + 'static>(&self, r: &RefCell<R>, moment: Option<In<'_, R>>) -> Result<Read<R>, String> {
        let scope = said_at(self.space, moment, r)?;
        if let Expr::Symbol(name) = &self.weave
            && scope.get(name).is_none()
        {
            return Err(format!("no weave is named \"{name}\"; there are: {}", weaves().join(", ")));
        }
        let weave = lang::meaning(&self.weave, r, &scope)?;
        if !is_weave(&weave) {
            return Err(format!("`{}` is {}, where a weave, a record of {}, is wanted", self.weave, weave.what(), WEAVE.join(", ")));
        }
        Ok(Read { scope, weave })
    }

    /// A function the walk's texts say, applied to the weave and what is given it.
    fn call<R: Representation + 'static>(read: &Read<R>, name: &str, given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
        match lang::call(&read.scope, name, std::iter::once(read.weave.clone()).chain(given).collect(), r)? {
            // What the walk's texts refuse is why the walk is not written, in words.
            Meaning::Refused(why) => Err(engine::worded(&why)),
            said => Ok(said),
        }
    }

    /// What a walk carries before its first step, from a point of the picture and the eye.
    fn start<'r, R: Representation + 'static>(
        &self, read: &Read<R>, point: [In<'r, R>; 2], eye: &Eye<In<'r, R>>,
    ) -> Result<Meaning<R>, String> {
        let r = eye.room.within();
        let [x, y] = point.map(once);
        Self::call(read, "started", vec![x, y, three(eye.at), once(eye.room), three(eye.right), three(eye.up), three(eye.forward)], r)
    }

    /// The walk interpreted: its text (`walked`) evaluated on `Float32` at each point, the language run directly
    /// with no arrow written, its repeat handed to the reference as an arrow's is, so a ray's turns after its end are
    /// not taken. A colour a point, the reference's to the bit.
    pub fn interpreted(&self, eye: &Eye<f32>, frame: &[f32], points: &[[f32; 2]]) -> Result<Vec<[f32; 3]>, String> {
        let cell = RefCell::new(crate::represent::Float32);
        let read = self.read_at(&cell, frame.first().map(|&moment| In::of(&cell, moment)))?;
        let n = |v: f32| Meaning::Number(v);
        let three = |v: [f32; 3]| Meaning::List(v.map(n).to_vec().into());
        points
            .iter()
            .map(|&[x, y]| {
                let turns = Meaning::Known(Fraction::whole(self.turns as i64));
                let given = vec![turns, n(x), n(y), three(eye.at), n(eye.room), three(eye.right), three(eye.up), three(eye.forward)];
                let colour = carried::numbers(&Self::call(&read, "walked", given, &cell)?, &cell)?;
                Ok([colour[0].held(), colour[1].held(), colour[2].held()])
            })
            .collect()
    }

    /// The walk's three arrows, each written by evaluating the walk's texts in the writer. The start and the step
    /// take, last, what a frame says after the eye (`frame`): the moment, where the space says t.
    pub fn arrows(&self) -> Result<Arrows, String> {
        let mut inputs = vec!["x", "y"];
        inputs.extend(EYE);
        let seen = inputs.len();
        inputs.extend(frame(self.space));
        let shape: RefCell<Option<Shape>> = RefCell::new(None);
        let start = tried(&inputs, |r, given| {
            let read = self.read_at(r, given.get(seen).copied())?;
            let at = |k: usize| [given[k], given[k + 1], given[k + 2]];
            let eye = Eye { at: at(2), room: given[5], right: at(6), up: at(9), forward: at(12) };
            let state = self.start(&read, [given[0], given[1]], &eye)?;
            *shape.borrow_mut() = Some(Shape::of(&state)?);
            carried::numbers(&state, r)
        })?;
        let shape = shape.into_inner().expect("the start says what a walk carries");
        let names: Vec<String> = (0..start.outputs().len()).map(|k| format!("s{k}")).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let stepped: Vec<&str> = names.iter().chain(frame(self.space)).copied().collect();
        let step = tried(&stepped, |r, given| {
            let read = self.read_at(r, given.get(names.len()).copied())?;
            let state = shape.take(&mut given.iter().copied());
            let next = Self::call(&read, "step", vec![state], r)?;
            match Shape::of(&next)? == shape {
                true => carried::numbers(&next, r),
                false => Err("a step is to carry what the start carries, in the same shape".into()),
            }
        })?;
        let finish = tried(&names, |r, given| {
            let read = self.read(r)?;
            let state = shape.take(&mut given.iter().copied());
            carried::numbers(&Self::call(&read, "finish", vec![state], r)?, r)
        })?;
        let [ended, taken] = ["ended-of", "taken-of"].map(|name| self.place(&shape, name));
        let whole = |name: &str| {
            tried(&inputs, |r, given| {
                let read = self.read_at(r, given.get(seen).copied())?;
                let at = |k: usize| [given[k], given[k + 1], given[k + 2]];
                let turns = Meaning::Known(Fraction::whole(self.turns as i64));
                let [x, y] = [given[0], given[1]].map(once);
                let eye = [three(at(2)), once(given[5]), three(at(6)), three(at(9)), three(at(12))];
                let gave = Self::call(&read, name, [turns, x, y].into_iter().chain(eye).collect(), given[0].within())?;
                carried::numbers(&gave, r)
            })
        };
        // The ray whole, and the walk whole, as the language says them (`BAG/walk.bang`): each one text, its repeat a
        // region.
        let (ray, said) = (whole("rayed")?, whole("walked")?);
        let still = vec![0.0; frame(self.space).len()];
        Ok(Arrows { start, step, finish, turns: self.turns, ended: ended?, taken: taken?, still, ray, said })
    }

    /// The eye's first leap alone, in a room said: as one arrow, what the leap meets there, `[length, surface]`
    /// (`BAG/walk.bang`, `leap-from-eye`); and for each atom of the room, by its place, what the leap takes of it
    /// alone, `[length]` (`rise-from-eye`). Each from what the walk's start takes: a point of the picture, the eye,
    /// and what the frame says. What `window/raster.rs` holds the card's rasterizer to.
    pub fn first_leap(&self, room: usize) -> Result<(Arrow, Vec<(usize, Arrow)>), String> {
        let mut inputs = vec!["x", "y"];
        inputs.extend(EYE);
        let seen = inputs.len();
        inputs.extend(frame(self.space));
        let written = |name: &str, first: usize| {
            tried(&inputs, |r, given| {
                let read = self.read_at(r, given.get(seen).copied())?;
                let at = |k: usize| three([given[k], given[k + 1], given[k + 2]]);
                let said = vec![
                    Meaning::Known(Fraction::whole(first as i64)),
                    once(given[0]),
                    once(given[1]),
                    at(2),
                    once(given[5]),
                    at(6),
                    at(9),
                    at(12),
                ];
                carried::numbers(&Self::call(&read, name, said, r)?, r)
            })
        };
        let met = written("leap-from-eye", room)?;
        let rises =
            self.space.atoms_of(room).map(|(place, _)| Ok((place, written("rise-from-eye", place)?))).collect::<Result<_, String>>()?;
        Ok((met, rises))
    }

    /// Where among a walk's numbers a function of what it carries finds what it gives: asked of a state whose every
    /// number is its own place, so that it cannot be said wrongly.
    fn place(&self, shape: &Shape, name: &str) -> Result<usize, String> {
        let r = RefCell::new(Exact { as_given: false });
        let read = self.read(&r)?;
        let marked = shape.marked();
        match lang::call(&read.scope, name, vec![marked], &r)? {
            Meaning::Known(k) => Ok(k.about() as usize),
            other => Err(format!("`{name}` gives {}, where a number of what a walk carries is wanted", other.what())),
        }
    }
}

/// Where a ray that meets a door at a point goes through it, and its heading there, on `Float32`, as
/// `BAG/doors.bang` says.
#[cfg(test)]
pub fn through(space: &Space, door: usize, on: [f32; 3], heading: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let cell = RefCell::new(crate::represent::Float32);
    let scope = said(space, &cell).expect("the walk's libraries are said");
    let [on, heading] = [on, heading].map(|v| three(v.map(|x| In::of(&cell, x))));
    let gone = lang::call(&scope, "through", vec![door_of(&scope, door).expect("a door of the space"), on, heading], &cell);
    let gone = carried::numbers(&gone.expect("a door is gone through"), &cell).expect("a point and a heading");
    let held: Vec<f32> = gone.iter().map(|n| n.held()).collect();
    ([held[0], held[1], held[2]], [held[3], held[4], held[5]])
}

/// The k-th door, as the walk's texts are given it.
fn door_of<R: Representation>(scope: &Scope<R>, k: usize) -> Result<Meaning<R>, String> {
    match scope.get("doors") {
        Some(Meaning::List(doors)) if k < doors.len() => Ok(doors[k].clone()),
        _ => Err(format!("the space has no door {k}")),
    }
}

/// A number, as a text is given it.
fn once<R: Representation>(n: In<'_, R>) -> Meaning<R> {
    Meaning::Number(n.held())
}

/// Three numbers, as a text is given them: a list.
fn three<R: Representation>(v: [In<'_, R>; 3]) -> Meaning<R> {
    Meaning::List(v.iter().map(|&n| once(n)).collect())
}

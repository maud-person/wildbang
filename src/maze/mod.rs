//! A maze, as it is said: a statement a line.
//!
//!     maze inside a ball                                  its name
//!     room ball: x² + y² + z² ≤ 4                         a room: a name, and a sentence of atoms
//!     glue cube x ≤ 1 ~ cube x ≥ −1 by shift (−2, 0, 0)   a gluing: two patches, and a chart
//!     eye in ball at (0, 0, −1) facing (1, 1/2, 0)        where the eye is, and a point it looks at
//!     hamiltonian ball: bump 3                            a room's Hamiltonian: one of `hamiltonians`
//!                                                         (`BOOK/4-spaces.bangex.md`) by its name, and its numbers
//!
//! A room that says no Hamiltonian is flat: light goes straight in it. One that says one bends light by it.
//!
//! A gluing joins a patch of one room's surface to a patch of another's, or of its own: a room, the surface by
//! the relation the room says it with, and what of it, `within` a sentence, or the whole of it as the room bounds
//! it; or `within` the room it is glued to, by that room's name: what that room is, seen through the chart. The chart carries the first patch onto the second. How a gluing is crossed is found, never said: seen
//! through the chart, the second surface's atom is the first's (what crosses is turned back, a fold: a mirror)
//! or its negative (it goes through). A gluing the chart is not proved to make is refused.
//!
//! `#` begins a remark, to the end of its line. A maze is read into what it declares, and said back as one way
//! of writing it: read again, it is the same maze.
//!
//! What cannot be is refused, and the refusal says why: two rooms of one name; an eye in a room there is none
//! of; an eye that is not in its room, which is proved of the exact atoms, not sampled. A room's sentence may say
//! `or` (`atom.rs`): the room is where any of its alternatives holds. A patch of such a room says what it is within,
//! and is proved to be of the room's edge; its light is not bent yet, which is refused, and says so.

use std::fmt;

use crate::atom::{Atom, Region, constant};
use crate::chart::Chart;
use crate::number::Fraction;

mod glue;

pub use glue::proofs;
use glue::*;

/// A room: its name, the region it is, and its Hamiltonian, if it says one.
#[derive(Clone, Debug, PartialEq)]
pub struct Room {
    name: String,
    region: Region,
    hamiltonian: Option<Hamiltonian>,
}

/// A room's Hamiltonian, as said: one of `hamiltonians` (`BOOK/4-spaces.bangex.md`) by its name, and the numbers it is given.
#[derive(Clone, Debug, PartialEq)]
pub struct Hamiltonian {
    name: String,
    numbers: Vec<Fraction>,
}

impl Hamiltonian {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn numbers(&self) -> &[Fraction] {
        &self.numbers
    }

    /// A Hamiltonian said, `name n ...`: one `hamiltonians` (`BOOK/4-spaces.bangex.md`) names, given as many numbers as it takes.
    fn parse(text: &str) -> Result<Hamiltonian, String> {
        let mut words = text.split_whitespace();
        let name = words.next().ok_or("a Hamiltonian is `hamiltonian room: name numbers`")?.to_string();
        let numbers = words.map(constant).collect::<Result<Vec<_>, _>>()?;
        let hamiltonians = crate::walk::hamiltonians();
        match hamiltonians.iter().find(|(said, _)| *said == name) {
            None => {
                let names: Vec<String> = hamiltonians.iter().map(|(n, _)| format!("`{n}`")).collect();
                Err(format!("no Hamiltonian is named `{name}`; the Hamiltonians are {}", names.join(", ")))
            }
            Some((_, takes)) if *takes != numbers.len() => {
                Err(format!("the Hamiltonian `{name}` takes {takes} numbers, and is given {}", numbers.len()))
            }
            Some(_) => Ok(Hamiltonian { name, numbers }),
        }
    }
}

/// Where the eye is: in a room, at a point, looking at another.
#[derive(Clone, Debug, PartialEq)]
pub struct Sight {
    room: usize,
    at: [Fraction; 3],
    facing: [Fraction; 3],
}

/// A patch: a surface of a room, and what of it. With nothing said `within`, the whole of it, as the room bounds it.
/// Said `about` a point, it is star-shaped about it, and may be glued to a patch of another shape.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    room: usize,
    surface: Atom,
    within: Option<Within>,
    about: Option<[Fraction; 3]>,
}

/// What a patch is within: a sentence; or what a patcher makes.
#[derive(Clone, Debug, PartialEq)]
pub enum Within {
    Said(Region),
    /// The conical patcher: the cone from a point, aimed at another, of half-angle α, said by cos²α. On a surface it
    /// cuts the patch the cone meets it in: on a plane, a conic about its own centre, which is found. Had with the
    /// atoms it is, made where it is read (`BAG/gluings.bang`'s `cone-of`): the cone, and the half of it that is aimed.
    Cone {
        from: [Fraction; 3],
        to: [Fraction; 3],
        cos2: Fraction,
        atoms: Box<[Atom; 2]>,
    },
    /// What the room across the gluing is, said by its name: that room's atoms other than the surface glued, seen
    /// through the chart. So a body's edge is glued to a hole within where the hole's room is, and the rest of it is
    /// its edge still. Had with the atoms it is, made where the gluings are proved, of the room as it then is.
    Room {
        room: usize,
        name: String,
        atoms: Vec<Atom>,
    },
}

impl Within {
    /// The atoms it is: for a cone, the cone and the half of it that is aimed.
    pub fn atoms(&self) -> Result<Vec<Atom>, String> {
        match self {
            Within::Said(region) => Ok(region.atoms().to_vec()),
            Within::Cone { atoms, .. } => Ok(atoms.to_vec()),
            Within::Room { atoms, .. } => Ok(atoms.clone()),
        }
    }
}

impl fmt::Display for Within {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Within::Said(region) => write!(f, "{region}"),
            Within::Cone { from, to, cos2, .. } => {
                write!(f, "cone from {} to {} at cos² {cos2}", said_point(from), said_point(to))
            }
            Within::Room { name, .. } => write!(f, "{name}"),
        }
    }
}

/// A patch star-shaped about a centre, with how far out a point of it is: its gauge, 0 at the centre and 1 on its
/// edge, the largest of its atoms' (`Patch::centred`).
#[derive(Clone, Debug, PartialEq)]
pub struct Centred {
    centre: [Fraction; 3],
    /// Each atom the patch is bounded by, as it is on its surface where that is a plane, with the degree of
    /// h − h(c) on the plane touching the surface at the centre: 1 or 2.
    atoms: Vec<(Atom, u32)>,
}

/// How a gluing is crossed: found from its terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crossing {
    /// The chart carries one room's inside to the other's outside: what leaves the one goes into the other.
    Through,
    /// The chart carries inside to inside: what crosses is turned back in the surface it arrives on.
    Fold,
}

/// Two patches, and the chart that carries the first onto the second; and how it is crossed, as found. Where the
/// patches are of two shapes, each centred, and what crosses is set as far out in the one as it was in the other.
#[derive(Clone, Debug, PartialEq)]
pub struct Gluing {
    a: Patch,
    b: Patch,
    chart: Chart,
    crossing: Crossing,
    centred: Option<(Centred, Centred)>,
}

/// A maze, as declared.
#[derive(Clone, Debug, PartialEq)]
pub struct Maze {
    name: String,
    rooms: Vec<Room>,
    gluings: Vec<Gluing>,
    eye: Sight,
    /// The maze's lap, where it has one: what goes round a ring of it comes back to itself a lap later, and its
    /// moments are taken modulo it (`gone_on`). Found, never said.
    lap: Option<Fraction>,
}

/// What is read of a maze's parts. Each is made only by reading and proving (`Maze::parse`), so none can hold what
/// was not proved; what is read of them is all there is to say of them.
impl Room {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn region(&self) -> &Region {
        &self.region
    }
    pub fn hamiltonian(&self) -> Option<&Hamiltonian> {
        self.hamiltonian.as_ref()
    }
}

impl Sight {
    pub fn room(&self) -> usize {
        self.room
    }
    pub fn at(&self) -> [Fraction; 3] {
        self.at
    }
    pub fn facing(&self) -> [Fraction; 3] {
        self.facing
    }
}

impl Patch {
    pub fn room(&self) -> usize {
        self.room
    }
    pub fn surface(&self) -> &Atom {
        &self.surface
    }
    pub fn within(&self) -> Option<&Within> {
        self.within.as_ref()
    }
}

impl Centred {
    pub fn centre(&self) -> [Fraction; 3] {
        self.centre
    }
    pub fn atoms(&self) -> &[(Atom, u32)] {
        &self.atoms
    }
}

impl Gluing {
    pub fn a(&self) -> &Patch {
        &self.a
    }
    pub fn b(&self) -> &Patch {
        &self.b
    }
    pub fn chart(&self) -> &Chart {
        &self.chart
    }
    pub fn crossing(&self) -> Crossing {
        self.crossing
    }
    /// The two patches' centred gauges, where they are of two shapes.
    pub fn centred(&self) -> Option<(&Centred, &Centred)> {
        self.centred.as_ref().map(|(near, far)| (near, far))
    }
}

impl Maze {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn rooms(&self) -> &[Room] {
        &self.rooms
    }
    pub fn gluings(&self) -> &[Gluing] {
        &self.gluings
    }
    pub fn eye(&self) -> &Sight {
        &self.eye
    }
    /// The maze's lap, where it has one: its moments are taken modulo it.
    pub fn lap(&self) -> Option<Fraction> {
        self.lap
    }
}

/// A point said in brackets: `(1/4, 0, −1)`.
fn point(text: &str) -> Result<[Fraction; 3], String> {
    let inner = text
        .trim()
        .strip_prefix('(')
        .and_then(|rest| rest.strip_suffix(')'))
        .ok_or_else(|| format!("`{text}` is not a point: (x, y, z)"))?;
    let parts: Vec<&str> = inner.split(',').collect();
    let [x, y, z] = parts.as_slice() else {
        return Err(format!("`{text}` is not a point: three numbers, (x, y, z)"));
    };
    Ok([constant(x)?, constant(y)?, constant(z)?])
}

/// A patch said: a room, its surface by the relation the room says, and what of it, `within` a sentence.
fn patch(text: &str, rooms: &[Room]) -> Result<Patch, String> {
    let text = text.trim();
    let (room, rest) = text.split_once(' ').ok_or_else(|| format!("`{text}`: a patch is a room and a surface of it"))?;
    let place = rooms.iter().position(|r| r.name == room).ok_or_else(|| format!("there is no room `{room}`"))?;
    let (rest, about) = match rest.rsplit_once(" about ") {
        Some((rest, about)) => (rest, Some(point(about)?)),
        None => (rest, None),
    };
    let (relation, within) = match rest.split_once(" within ") {
        Some((relation, within)) => (relation, Some(within_said(within, rooms)?)),
        None => (rest, None),
    };
    let said = Region::parse(relation)?;
    let [surface] = said.atoms() else {
        return Err(format!("`{relation}`: a surface is one atom's"));
    };
    if !rooms[place].region.atoms().contains(surface) {
        return Err(format!("the room `{room}` has no surface `{surface}`"));
    }
    // [junction] A patch said within nothing is what of its surface the room's other atoms bound. Of a room said with
    // `or` they do not bound it: what of a surface is the room's edge is what no other alternative holds. Such a
    // patch says what it is within, and is proved to be of the room's edge (`BAG/gluings.bang`, `of-the-edge`).
    if rooms[place].region.pieces().len() > 1 && within.is_none() {
        return Err(format!("the room `{room}` is said with `or`, and a patch of such a room says what it is within"));
    }
    Ok(Patch { room: place, surface: surface.clone(), within, about })
}

/// What a patch is said to be within: `cone from (a, b, c) to (d, e, f) at cos² q`, a room by its name, or a sentence.
fn within_said(text: &str, rooms: &[Room]) -> Result<Within, String> {
    let text = text.trim();
    // A room's name: what that room is. Its atoms are made where the gluings are proved (`within_rooms`).
    if let Some(room) = rooms.iter().position(|r| r.name == text) {
        return Ok(Within::Room { room, name: text.to_string(), atoms: Vec::new() });
    }
    let Some(rest) = text.strip_prefix("cone from ") else {
        let within = Region::parse(text)?;
        return match within.pieces() {
            [_] => Ok(Within::Said(within)),
            _ => Err(format!("`{text}`: a patch is within atoms said together, and this says `or`")),
        };
    };
    let wrong = || format!("`{text}`: a cone is `cone from (a, b, c) to (d, e, f) at cos² q`");
    let (from, rest) = rest.split_once(" to ").ok_or_else(wrong)?;
    let (to, cos2) = rest.split_once(" at ").ok_or_else(wrong)?;
    let cos2 = cos2.trim().strip_prefix("cos²").or_else(|| cos2.trim().strip_prefix("cos^2")).ok_or_else(wrong)?;
    let cos2 = constant(cos2)?;
    let below_one = cos2.minus(Fraction::whole(1)).is_some_and(|d| d.is_below_zero());
    if !cos2.is_above_zero() || !below_one {
        return Err(format!("cos² {cos2}: a cone's half-angle has its cos² between 0 and 1"));
    }
    let (from, to) = (point(from)?, point(to)?);
    if from == to {
        return Err("a cone is aimed at a point other than its own".into());
    }
    Ok(Within::Cone { from, to, cos2, atoms: Box::new(coned(from, to, cos2)?) })
}

/// A number as a maze says it: `−1/4`, `0.5`.
fn number(value: Fraction) -> String {
    match value.is_below_zero() {
        true => format!("−{}", value.negated()),
        false => value.to_string(),
    }
}

fn said_point(p: &[Fraction; 3]) -> String {
    format!("({}, {}, {})", number(p[0]), number(p[1]), number(p[2]))
}

/// A gluing as read, not yet proved: the line it is said on, its patches and its chart.
#[derive(Clone)]
struct Read {
    line: usize,
    a: Patch,
    b: Patch,
    chart: Chart,
}

/// What going on through a gluing came to: nothing; some gluing more; or a lap, where what went round came back to
/// a room by a chart it had come by, later.
enum Went {
    Nowhere,
    On,
    Round(Fraction),
}

/// How many gluings a maze's may come to, going on through one another, before the maze is refused.
const GLUINGS_AT_MOST: usize = 64;

/// The atoms of each patch said within a room: the room's atoms other than the surface the patch is glued to, seen
/// through the gluing's chart from the patch's own room. The room is the one across the gluing, and says no `or`.
fn within_rooms(rooms: &[Room], read: &mut [Read]) -> Result<(), String> {
    for Read { line, a, b, chart } in read.iter_mut() {
        let at = |e: String| format!("line {line}: {e}");
        // Each patch with the room and surface across the gluing, and the chart from its own room to that one.
        let across = [(b.room, b.surface.clone(), chart.clone()), (a.room, a.surface.clone(), chart.inverse())];
        for (patch, (far, surface, through)) in [a, b].into_iter().zip(across) {
            let Some(Within::Room { room, name, atoms }) = &mut patch.within else { continue };
            if *room != far {
                return Err(at(format!("a patch is within the room it is glued to, and `{name}` is not the room of `{surface}`")));
            }
            let region = &rooms[far].region;
            if region.pieces().len() > 1 {
                return Err(at(format!("the room `{name}` is said with `or`, and a patch is not within such a room yet")));
            }
            let seen = |atom: &Atom| Atom::new(atom.g().compose(through.to()).ok_or("a coefficient too large to keep")?);
            *atoms = region.atoms().iter().filter(|atom| **atom != surface).map(seen).collect::<Result<_, _>>().map_err(at)?;
        }
    }
    Ok(())
}

/// [junction] That no gluing of two shapes has its patch cut by what it is not yet proved with. A seam goes on through
/// plain gluings, where it is an atom seen through a chart; through a gluing of two shapes it would be no polynomial.
/// And such a gluing is proved at its centre, a point said, and not yet for every moment. So a patch said about a
/// centre, or a cone's, that is cut by a seam or by an atom that says t, is refused, and says which.
fn two_shapes_uncut(rooms: &[Room], read: &[Read], proofs: &Proofs) -> Result<(), String> {
    let plain = |p: &Patch| p.about.is_none() && !matches!(p.within, Some(Within::Cone { .. }));
    for (door, g) in read.iter().enumerate().filter(|(_, g)| !(plain(&g.a) && plain(&g.b))) {
        for patch in [&g.a, &g.b] {
            let whole = |p: &Patch, seam: &Atom| p.room == patch.room && p.surface == *seam && p.within.is_none() && p.about.is_none();
            let seam =
                |atom: &Atom| read.iter().enumerate().any(|(k, other)| k != door && (whole(&other.a, atom) || whole(&other.b, atom)));
            for atom in rooms[patch.room].region.atoms().iter().filter(|atom| **atom != patch.surface) {
                let why = match (seam(atom), atom.g().mentions(crate::poly::SPACE)) {
                    (true, _) => "is glued, and a seam does not go on through a gluing of two shapes yet",
                    (_, true) => "says t, and a gluing of two shapes is not proved for every moment yet",
                    _ => continue,
                };
                if proofs.cuts(atom, &patch.surface)? {
                    return Err(format!(
                        "line {}: `{atom}` of the room `{}` cuts the patch of `{}`; it {why}",
                        g.line, rooms[patch.room].name, patch.surface
                    ));
                }
            }
        }
    }
    Ok(())
}

/// A gluing goes on through another where their patches meet (`BAG/gluings.bang`, `short-of`); here, through the
/// `door`-th, either way round, and whether any did. Where a surface
/// that bounds a gluing's patch in one room is not among what bounds it in the other, and that surface is itself
/// glued, whole as its room bounds it, to a patch of some room B, it is no edge of the space but a seam, and B lies
/// astride the gluing. So the room past the gluing has the surface too, seen through the chart, and is glued along it
/// to the same patch of B, within that room, by the two charts one after the other. What they come to are
/// atoms of rooms and gluings as any, said back with the rest; a maze that says them already comes to nothing more.
///
/// Round a ring a gluing comes back to the room it set out from, by another chart. Where that chart is the first
/// one at a later moment, a thing thrown round the ring, going round is waiting: the maze has a lap, and its moments
/// are taken modulo it, from half a lap before the moment nothing to half a lap after. The gluings are then proved of
/// that lap alone (`BAG/gluings.bang`, `greatest-in-lap`), where what never comes to a door cuts no patch of it, and
/// going on ends.
fn gone_on(rooms: &mut [Room], read: &mut Vec<Read>, door: usize, lap: Option<Fraction>, proofs: &Proofs) -> Result<Went, String> {
    let composed = |first: &Chart, then: &Chart| -> Result<Chart, String> {
        let [Some(x), Some(y), Some(z)] = [0, 1, 2].map(|k| then.to()[k].compose(first.to())) else {
            return Err("a coefficient too large to keep".into());
        };
        Chart::of([x, y, z])
    };
    let seen = |atom: &Atom, through: &Chart| Atom::new(atom.g().compose(through.to()).ok_or("a coefficient too large to keep")?);
    let mut went = Went::Nowhere;
    // Each way round: from the gluing's first patch to its second, and from its second to its first.
    for turned in [false, true] {
        let Read { line, a, b, chart } = &read[door];
        let (line, near, far, chart) = match turned {
            false => (*line, a.clone(), b.clone(), chart.clone()),
            true => (*line, b.clone(), a.clone(), chart.inverse()),
        };
        for surface in proofs.short_of(&near, &far, &chart, rooms).map_err(|e| format!("line {line}: {e}"))? {
            // The gluing whose patch the surface is, whole as the room bounds it; with its other patch, and
            // its chart from the surface's room.
            let whole = |p: &Patch| p.room == near.room && p.surface == surface && p.within.is_none() && p.about.is_none();
            let glued = read.iter().enumerate().filter(|(k, _)| *k != door).find_map(|(_, g)| match (whole(&g.a), whole(&g.b)) {
                (true, _) => Some((g.b.clone(), g.chart.clone())),
                (_, true) => Some((g.a.clone(), g.chart.inverse())),
                _ => None,
            });
            let Some((onto, by)) = glued else { continue };
            // Past the door: the surface seen through the door's chart, and the two charts one after the other.
            let back = chart.inverse();
            let (surface, by) = (seen(&surface, &back)?, composed(&back, &by)?);
            // The gluings of the room past the door to that patch already: the same one is nothing new.
            let joins = |here: &Patch, there: &Patch| here.room == far.room && there.room == onto.room && there.surface == onto.surface;
            let known: Vec<(Atom, Chart)> = read
                .iter()
                .filter_map(|g| match (joins(&g.a, &g.b), joins(&g.b, &g.a)) {
                    (true, _) => Some((g.a.surface.clone(), g.chart.clone())),
                    (_, true) => Some((g.b.surface.clone(), g.chart.inverse())),
                    _ => None,
                })
                .collect();
            if known.iter().any(|(there, chart)| *there == surface && *chart == by) {
                continue;
            }
            // It comes to the room a second time, by another chart: it has gone round. Where that chart is one it
            // came by before, later, the maze has a lap, and within a lap a room may have a patch more than once.
            // [junction] Where it is not, a ring's rooms would each have it once a round without end: refused.
            if lap.is_none() && !known.is_empty() {
                return match known.iter().find_map(|(_, chart)| later(chart, &by)) {
                    Some(lap) => Ok(Went::Round(lap)),
                    None => Err(format!(
                        "line {line}: `{}` of the room `{}` comes to the room `{}` a second time, by a chart that is no later moment of \
                         the first: what goes round so is not closed yet",
                        onto.surface, rooms[onto.room].name, rooms[far.room].name
                    )),
                };
            }
            if read.len() >= GLUINGS_AT_MOST {
                return Err(format!("line {line}: the gluings go on through one another past {GLUINGS_AT_MOST} of them"));
            }
            let region = &rooms[far.room].region;
            let alternatives = region
                .pieces()
                .iter()
                .map(|piece| piece.iter().map(|&place| region.atoms()[place].clone()).chain([surface.clone()]).collect::<Vec<Atom>>());
            rooms[far.room].region = Region::any(alternatives.collect::<Vec<_>>());
            // The far patch, within what the room past the door is (`within_rooms` makes its atoms).
            let a = Patch { room: far.room, surface, within: None, about: None };
            let within = Within::Room { room: far.room, name: rooms[far.room].name.clone(), atoms: Vec::new() };
            let b = Patch { within: Some(within), ..onto };
            read.push(Read { line, a, b, chart: by });
            went = Went::On;
        }
    }
    Ok(went)
}

/// How long after one chart another is the same: the lap p with second(x, t) = first(x, t + p) or first(x, t − p) at
/// every point and moment, where there is one that is not nothing. Each coordinate of the second is the first's and
/// a number, and that number is p times how fast the first's coordinate goes, the same p for all three.
fn later(first: &Chart, second: &Chart) -> Option<Fraction> {
    let moment = crate::poly::Monomial([0, 0, 0, 1]);
    let mut lap = None;
    for k in 0..3 {
        let apart = second.to()[k].minus(&first.to()[k])?.as_constant()?;
        let fast = first.to()[k].coefficient(moment);
        match (fast.is_zero(), lap) {
            (true, _) if apart.is_zero() => {}
            (true, _) => return None,
            (false, None) => lap = Some(apart.over(fast)?),
            (false, Some(lap)) if lap.times(fast)? == apart => {}
            (false, Some(_)) => return None,
        }
    }
    let lap = lap.filter(|lap| !lap.is_zero())?;
    Some(if lap.is_below_zero() { lap.negated() } else { lap })
}

impl Maze {
    /// A maze, read from what it says.
    pub fn parse(text: &str) -> Result<Maze, String> {
        let mut name = None;
        let mut rooms: Vec<Room> = Vec::new();
        let mut read: Vec<Read> = Vec::new();
        let mut eye = None;
        for (k, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let at = |e: String| format!("line {}: {e}", k + 1);
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            match word {
                "maze" => name = Some(rest.trim().to_string()),
                "room" => {
                    let (room, sentence) = rest.split_once(':').ok_or_else(|| at("a room is `room name: sentence`".into()))?;
                    let room = room.trim().to_string();
                    if room.is_empty() || room.contains(char::is_whitespace) {
                        return Err(at(format!("`{room}`: a room's name is one word")));
                    }
                    if rooms.iter().any(|r| r.name == room) {
                        return Err(at(format!("there is a room `{room}` already")));
                    }
                    let region = Region::parse(sentence).map_err(at)?;
                    rooms.push(Room { name: room, region, hamiltonian: None });
                }
                "glue" => {
                    let (patches, chart) =
                        rest.rsplit_once(" by ").ok_or_else(|| at("a gluing is `glue patch ~ patch by chart`".into()))?;
                    let (a, b) = patches.split_once(" ~ ").ok_or_else(|| at("a gluing joins two patches, `~` between them".into()))?;
                    let (a, b) = (patch(a, &rooms).map_err(at)?, patch(b, &rooms).map_err(at)?);
                    read.push(Read { line: k + 1, a, b, chart: Chart::parse(chart).map_err(at)? });
                }
                "eye" => {
                    let rest =
                        rest.strip_prefix("in ").ok_or_else(|| at("an eye is `eye in room at (x, y, z) facing (x, y, z)`".into()))?;
                    let (room, rest) = rest.split_once(" at ").ok_or_else(|| at("an eye is said `at` a point".into()))?;
                    let (at_point, facing) = rest.split_once(" facing ").ok_or_else(|| at("an eye is said `facing` a point".into()))?;
                    let room = room.trim();
                    let place = rooms.iter().position(|r| r.name == room).ok_or_else(|| at(format!("there is no room `{room}`")))?;
                    eye = Some(Sight { room: place, at: point(at_point).map_err(at)?, facing: point(facing).map_err(at)? });
                }
                "hamiltonian" => {
                    let (room, said) =
                        rest.split_once(':').ok_or_else(|| at("a Hamiltonian is `hamiltonian room: name numbers`".into()))?;
                    let room = room.trim();
                    let place = rooms.iter().position(|r| r.name == room).ok_or_else(|| at(format!("there is no room `{room}`")))?;
                    if rooms[place].hamiltonian.is_some() {
                        return Err(at(format!("the room `{room}` says its Hamiltonian already")));
                    }
                    // [junction] A march's chord is met by a room's surfaces as a chord's is, atom by atom
                    // (`BAG/walk.bang`, `marched`), which does not ask a room's sentence yet.
                    if rooms[place].region.pieces().len() > 1 {
                        return Err(at(format!("the room `{room}` is said with `or`, and light is not bent in such a room yet")));
                    }
                    rooms[place].hamiltonian = Some(Hamiltonian::parse(said).map_err(at)?);
                }
                _ => {
                    return Err(at(format!("`{word}` begins no statement: maze, room, hamiltonian, glue, eye")));
                }
            }
        }
        let name = name.ok_or("a maze is named first: `maze its name`")?;
        let eye = eye.ok_or("a maze says where its eye is: `eye in room at (x, y, z) facing (x, y, z)`")?;
        // The gluings, all read, are proved, of the rooms as they are. One refused may yet hold: where what cuts its
        // patch is itself glued, that gluing goes on through it (`gone_on`), and they are proved again, those said and
        // those they came to alike. Where nothing goes on, the refusal stands.
        let (mut gluings, mut lap) = (Vec::new(), None);
        if !read.is_empty() {
            let said = (rooms.clone(), read.clone());
            let mut proofs = Proofs::had(lap)?;
            gluings = loop {
                within_rooms(&rooms, &mut read)?;
                two_shapes_uncut(&rooms, &read, &proofs)?;
                let proved = |(k, g): (usize, &Read)| {
                    Gluing::proved(g.a.clone(), g.b.clone(), g.chart.clone(), &rooms, &proofs)
                        .map_err(|e| (k, format!("line {}: {e}", g.line)))
                };
                match read.iter().enumerate().map(proved).collect::<Result<Vec<Gluing>, _>>() {
                    Ok(gluings) => break gluings,
                    Err((refused, why)) => match gone_on(&mut rooms, &mut read, refused, lap, &proofs)? {
                        Went::Nowhere => return Err(why),
                        Went::On => {}
                        // What went round came back to itself, later: the maze has a lap. Its gluings are proved
                        // again from what was said, of the moments of one lap alone.
                        Went::Round(found) => {
                            lap = Some(found);
                            (rooms, read) = said.clone();
                            proofs = Proofs::had(lap)?;
                        }
                    },
                }
            };
        }
        let maze = Maze { name, rooms, gluings, eye, lap };
        maze.eye_in_its_room()?;
        Ok(maze)
    }

    /// That the eye is in its room: every atom of the room holds at the eye's point, exactly, or, of a room said
    /// with `or`, every atom of some alternative; and that it looks at a point other than its own. The eye is where it
    /// is said at the moment nothing: a maze says no other yet.
    fn eye_in_its_room(&self) -> Result<(), String> {
        let room = &self.rooms[self.eye.room];
        let [x, y, z] = self.eye.at;
        let at = [x, y, z, Fraction::whole(0)];
        if !room.region.holds(at).ok_or("a coefficient too large to keep")? {
            // Of a room of one alternative, the atom that does not hold is the why.
            let why = match room.region.pieces() {
                [_] => room.region.atoms().iter().find(|atom| atom.g().at(at).is_some_and(|there| there.is_above_zero())),
                _ => None,
            };
            let why = why.map_or("it is in none of the room's alternatives".into(), |atom| format!("`{atom}` does not hold there"));
            return Err(format!("the eye at {} is not in the room `{}`: {why}", said_point(&self.eye.at), room.name));
        }
        if self.eye.at == self.eye.facing {
            return Err("the eye faces the point it is at, and so faces no way".into());
        }
        Ok(())
    }
}

/// As it is said: the name, each room, the eye.
impl fmt::Display for Maze {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "maze {}", self.name)?;
        for room in &self.rooms {
            writeln!(f, "room {}: {}", room.name, room.region)?;
        }
        for room in &self.rooms {
            if let Some(hamiltonian) = &room.hamiltonian {
                let numbers: String = hamiltonian.numbers.iter().map(|&n| format!(" {}", number(n))).collect();
                writeln!(f, "hamiltonian {}: {}{numbers}", room.name, hamiltonian.name)?;
            }
        }
        let patch = |p: &Patch| {
            // A cone's patch of a plane has its centre found, and does not say it; of any other surface it says it.
            let about = match (&p.within, p.about) {
                (Some(Within::Cone { .. }), _) if p.surface.degree() == 1 => String::new(),
                (_, None) => String::new(),
                (_, Some(c)) => format!(" about {}", said_point(&c)),
            };
            let within = p.within.as_ref().map_or(String::new(), |w| format!(" within {w}"));
            format!("{} {}{within}{about}", self.rooms[p.room].name, p.surface)
        };
        for gluing in &self.gluings {
            writeln!(f, "glue {} ~ {} by {}", patch(&gluing.a), patch(&gluing.b), gluing.chart)?;
        }
        writeln!(f, "eye in {} at {} facing {}", self.rooms[self.eye.room].name, said_point(&self.eye.at), said_point(&self.eye.facing))
    }
}

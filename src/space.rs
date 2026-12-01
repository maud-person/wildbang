//! A maze lowered: the space a walk walks.
//!
//! A maze is the term: rooms, gluings proved, an eye (`maze/`). The space is what a walk reads of it: each room's
//! region, each gluing as its doors, and the look of a wall. It is made only from a maze (`Space::of`), so a door
//! is only ever a gluing that was proved.
//!
//! A door is a patch of a surface, the room it opens into, and its way: an arrow from a point of the patch to where
//! that point arrives. A plain gluing's way is its chart, lowered. A gluing of two shapes is four arrows composed:
//! the point laid flat on the plane touching the near surface at its centre; carried by the chart; slid along its
//! ray from the far centre by the ratio of the two patches' gauges, so it is as far out in the far patch as it was
//! in the near; and set down on the far surface. Each is said once, in `BAG/doors.bang`, and written by the writer.
//!
//! What a door does to a heading is never written: its part along the near surface goes by the way's tangent map
//! (the way pushed, `BAG/tangent.bang`), and its part across goes on into the far room, across the far surface. That one rule is a
//! mirror's reflection where the way is a fold, and a lens's bending where a curved patch is laid flat on a flat
//! one; the walk asks no door which it is.

use crate::arrow::Arrow;
use crate::atom::{Atom, Region};
use crate::chart::Chart;
use crate::maze::{Centred, Maze, Patch};

/// The plain look of a wall: rooms each their own colour, with lines a half apart across every coordinate.
const LOOK: &str = include_str!("../BAG/wall.bang");

/// The plain look, lowered.
fn look() -> Arrow {
    let program = crate::expr::parse(LOOK).expect("the plain look is read");
    crate::lang::lower(&program).expect("the plain look is lowered")
}

/// What a walk walks through: rooms, each a region; doors; and a look, a lambda from a point of a wall and the
/// room it is in to a colour, `(lambda (x y z room) red green blue)`. Every atom has a place among all the space's,
/// room after room, and a surface met is named by it.
pub struct Space {
    rooms: Vec<Region>,
    /// Each room's Hamiltonian, as its maze said it: none, where the room is flat.
    hamiltonians: Vec<Option<crate::maze::Hamiltonian>>,
    doors: Vec<Door>,
    /// The maze's lap, where it has one: a walk's moment is taken modulo it.
    lap: Option<crate::number::Fraction>,
    /// Whether a step asks a room's own doors, under the room (`asking_doors_under_rooms`), or every door of the maze.
    doors_under_rooms: bool,
    look: Arrow,
    /// Each room's danger, once it is reckoned (`walk::dangers`): its boxes, each a low and a high point. Said in
    /// bangscript, and kept here so that a space reckons it once, however many times its walk is read.
    pub dangers: std::sync::OnceLock<Vec<Vec<[[crate::number::Fraction; 3]; 2]>>>,
}

/// One way through a gluing: from a patch of a surface, by its way, into a room. What it is made of is exact; its
/// way, and what it does to a ray, are said in bangscript (`BAG/doors.bang`).
#[derive(Clone)]
pub struct Door {
    /// The room it is a door of, and the place of the surface it is on, among the space's atoms.
    from: usize,
    surface: usize,
    /// What else a point of the surface must be within for the door to be open there. Nothing, for a whole
    /// surface: a point a ray meets on it is in its room, so within the room's other atoms already.
    within: Vec<Atom>,
    /// The room it opens into, and the place of the surface it arrives on.
    to: usize,
    arrives: usize,
    /// The gluing's chart, from this side; and for a gluing of two shapes, the near patch's centred gauge and the
    /// far one's.
    chart: Chart,
    centred: Option<(Centred, Centred)>,
}

impl Space {
    /// The space a maze lowers to: its rooms' regions, a door each way through each gluing (one, where a patch is
    /// glued to itself), and the plain look.
    pub fn of(maze: &Maze) -> Space {
        let mut space = Space {
            rooms: maze.rooms().iter().map(|room| room.region().clone()).collect(),
            hamiltonians: maze.rooms().iter().map(|room| room.hamiltonian().cloned()).collect(),
            doors: Vec::new(),
            lap: maze.lap(),
            doors_under_rooms: false,
            look: look(),
            dangers: std::sync::OnceLock::new(),
        };
        for gluing in maze.gluings() {
            let centred = gluing.centred();
            let ways = [
                (gluing.a(), gluing.b(), gluing.chart().clone(), centred),
                (gluing.b(), gluing.a(), gluing.chart().inverse(), centred.map(|(near, far)| (far, near))),
            ];
            for (k, (from, to, chart, centred)) in ways.into_iter().enumerate() {
                if k == 1 && gluing.a() == gluing.b() {
                    break;
                }
                let door = Door::between(&space, from, to, &chart, centred);
                space.doors.push(door);
            }
        }
        space
    }

    pub fn rooms(&self) -> &[Region] {
        &self.rooms
    }

    pub fn hamiltonians(&self) -> &[Option<crate::maze::Hamiltonian>] {
        &self.hamiltonians
    }

    /// The same space, its walk written the other way: a step asks a room's own doors, under the room, where it
    /// otherwise asks every door of the maze whether the surface met is its own. The same walk, the same bits; a ray
    /// runs fewer operations of it where rooms are many, and a chip opens more blocks. Measured (2026-11-26, nine
    /// walks, both chips), it is slower or no faster everywhere but the crate through a door and round a ring on the
    /// 5800, a tenth and a seventh faster there: so it is a knob (`device::Tuning::rooms`), the one knob that is of
    /// how a walk is written, not of how its arrow is run, and a gem's to choose.
    pub fn asking_doors_under_rooms(mut self) -> Space {
        self.doors_under_rooms = true;
        self
    }

    /// Whether a step asks a room's own doors under the room (`asking_doors_under_rooms`).
    pub fn doors_under_rooms(&self) -> bool {
        self.doors_under_rooms
    }

    /// The space's lap, where it has one (`maze::Maze::lap`).
    pub fn lap(&self) -> Option<crate::number::Fraction> {
        self.lap
    }

    /// Whether some room says t: then the space is other than still, and a walk is of its slice at a moment.
    pub fn moves(&self) -> bool {
        self.rooms.iter().any(Region::moves)
    }

    /// Whether some room bends light: then a walk carries a momentum, and marches where light bends.
    pub fn curved(&self) -> bool {
        self.hamiltonians.iter().any(Option::is_some)
    }

    pub fn doors(&self) -> &[Door] {
        &self.doors
    }

    pub fn look(&self) -> &Arrow {
        &self.look
    }

    /// Each atom with its room and its place among all the space's.
    pub fn atoms(&self) -> impl Iterator<Item = (usize, usize, &Atom)> {
        self.rooms
            .iter()
            .enumerate()
            .flat_map(|(room, region)| region.atoms().iter().map(move |atom| (room, atom)))
            .enumerate()
            .map(|(place, (room, atom))| (room, place, atom))
    }

    /// The atoms of one room, with their places.
    pub fn atoms_of(&self, room: usize) -> impl Iterator<Item = (usize, &Atom)> {
        self.atoms().filter(move |&(r, _, _)| r == room).map(|(_, place, atom)| (place, atom))
    }

    /// The place of a room's atom among all the space's.
    fn place(&self, room: usize, atom: &Atom) -> Option<usize> {
        self.atoms().find(|&(r, _, a)| r == room && a == atom).map(|(_, place, _)| place)
    }
}

impl Door {
    /// The door from one patch to another, by a chart; and where the two are of two shapes, their centred gauges.
    /// Its way is `BAG/doors.bang`'s to say of these, where a walk asks it.
    fn between(space: &Space, from: &Patch, to: &Patch, chart: &Chart, centred: Option<(&Centred, &Centred)>) -> Door {
        Door {
            from: from.room(),
            surface: space.place(from.room(), from.surface()).expect("a patch's surface is its room's"),
            within: from.within().map_or(Vec::new(), |w| w.atoms().expect("a glued patch's atoms were made when it was proved")),
            to: to.room(),
            arrives: space.place(to.room(), to.surface()).expect("a patch's surface is its room's"),
            chart: chart.clone(),
            centred: centred.map(|(near, far)| (near.clone(), far.clone())),
        }
    }

    /// The room it is a door of.
    pub fn from(&self) -> usize {
        self.from
    }

    /// The place of the surface it is on.
    pub fn surface(&self) -> usize {
        self.surface
    }

    /// The room it opens into.
    pub fn to(&self) -> usize {
        self.to
    }

    /// The place of the surface it arrives on.
    pub fn arrives(&self) -> usize {
        self.arrives
    }

    /// What a point of its surface must be within for it to be open there.
    pub fn within(&self) -> &[Atom] {
        &self.within
    }

    /// The gluing's chart, from this door's side.
    pub fn chart(&self) -> &Chart {
        &self.chart
    }

    /// For a gluing of two shapes, the near patch's centred gauge and the far one's.
    pub fn centred(&self) -> Option<&(Centred, Centred)> {
        self.centred.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::mazes::gallery;
    use crate::represent::Float32;
    use crate::writer::{In, lowered, value};

    /// An atom's slope, as the engine derives it.
    fn slope(atom: &Atom) -> [crate::poly::Poly; 3] {
        atom.gradient().expect("an atom's slope is kept")
    }

    /// The surface a door arrives on.
    fn arrives<'s>(space: &'s Space, door: &Door) -> &'s Atom {
        space.atoms().find(|&(_, place, _)| place == door.arrives).map(|(_, _, atom)| atom).expect("a door arrives on an atom")
    }

    /// Through a door between patches of two shapes and back, the heading turned round, is where it was, heading
    /// back the way it came; and it arrives on the far surface. Asked of the crossing itself, on `Float32`, at
    /// points spread over each such patch, each with a heading out of its room, steep and shallow.
    #[test]
    fn through_a_stretch_and_back() {
        let cell = RefCell::new(Float32);
        let mut tried = 0;
        for maze in gallery() {
            let space = Space::of(&maze);
            for gluing in maze.gluings() {
                let Some((near, _)) = gluing.centred() else {
                    continue;
                };
                let (a, b) = (gluing.a(), gluing.b());
                let find = |patch: &Patch| {
                    let place = space.place(patch.room(), patch.surface()).unwrap();
                    space.doors.iter().find(|d| d.surface == place).unwrap()
                };
                let k = |door: &Door| space.doors.iter().position(|d| std::ptr::eq(d, door)).unwrap();
                let (door, back) = (find(a), find(b));
                let (k_door, k_back) = (k(door), k(back));
                let c = near.centre().map(|v| v.to_f32());
                let grad = |p: [f32; 3]| lowered(&slope(a.surface()), p.map(|v| In::of(&cell, v))).map(|n| n.held());
                let unit32 = |v: [f32; 3]| {
                    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    v.map(|x| x / l)
                };
                let axis = unit32(grad(c));
                let e1 = unit32(match axis[0].abs() < 0.9 {
                    true => [0.0, -axis[2], axis[1]],
                    false => [-axis[2], 0.0, axis[0]],
                });
                let e2 = [axis[1] * e1[2] - axis[2] * e1[1], axis[2] * e1[0] - axis[0] * e1[2], axis[0] * e1[1] - axis[1] * e1[0]];
                for i in 0..24 {
                    let (rho, theta) = (0.05 + 0.04 * i as f32, i as f32 * 2.399);
                    // A point of the plane touching the surface, set down on the surface along its axis by Newton.
                    let mut p: [f32; 3] = std::array::from_fn(|k| c[k] + rho * (theta.cos() * e1[k] + theta.sin() * e2[k]));
                    for _ in 0..30 {
                        let at = p.map(|v| In::of(&cell, v));
                        let g = value(a.surface().g(), at).unwrap().held();
                        let d = grad(p);
                        let along = d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
                        p = std::array::from_fn(|k| p[k] - axis[k] * g / along);
                    }
                    let at = p.map(|v| In::of(&cell, v));
                    let inside = door.within.iter().all(|atom| value(atom.g(), at).unwrap().held() <= -1e-3);
                    if !inside {
                        continue;
                    }
                    let n = unit32(grad(p));
                    for steep in [0.95f32, 0.4] {
                        let side = unit32(std::array::from_fn(|k| theta.sin() * e1[k] - theta.cos() * e2[k]));
                        let h = unit32(std::array::from_fn(|k| n[k] * steep + side[k] * (1.0 - steep * steep).sqrt()));
                        let (q, h2) = crate::walk::through(&space, k_door, p, h);
                        let on = value(arrives(&space, door).g(), q.map(|v| In::of(&cell, v))).unwrap().held();
                        assert!(on.abs() < 1e-4, "{}: {p:?} arrives {on} off the far surface", maze.name());
                        let (p2, h3) = crate::walk::through(&space, k_back, q, h2.map(|v| -v));
                        let off = (0..3).map(|k| (p2[k] - p[k]).abs()).fold(0.0, f32::max);
                        let turned = (0..3).map(|k| (h3[k] + h[k]).abs()).fold(0.0, f32::max);
                        assert!(
                            off < 1e-4 && turned < 1e-3,
                            "{}: through at {p:?} heading {h:?} and back: at {p2:?} heading {h3:?}",
                            maze.name()
                        );
                        tried += 1;
                    }
                }
            }
        }
        assert!(tried >= 40, "the test saw too little: {tried} crossings");
    }
}

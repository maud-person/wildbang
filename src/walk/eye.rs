//! The eye, moved through a space as a ray goes: by the walk's own leap, its doors and its walls, said in
//! bangscript and written into arrows once a space (`Mover::of`), so that a frame only runs them, on `Float32`. Of a
//! space that says t each arrow takes the moment last, as a walk's do, and the eye is moved in the slice then.

use super::{carried, door_of, frame, said_at, three};
use crate::arrow::Arrow;
use crate::lang::{self, Meaning, Scope};
use crate::number::Fraction;
use crate::represent::Float32;
use crate::space::Space;
use crate::writer::{In, Writer, tried};

/// What moves an eye through a space: the walk's leap in each room, which way each surface faces, and each door,
/// whether it is open at a point and where a ray goes through it; each an arrow, written once.
pub struct Mover {
    /// For each room, from a point and a heading to how far a ray goes and the place of the surface it meets.
    leaps: Vec<Arrow>,
    /// From a surface's place and a point of it to the way it faces out.
    facing: Arrow,
    /// For each door, its surface's place, the room it opens into, from a point to 1 where it is open there, and
    /// from a point and a heading to where a ray goes through and its heading there.
    doors: Vec<(usize, usize, Arrow, Arrow)>,
    /// Whether the space says t: whether each arrow takes the moment.
    moves: bool,
}

/// An arrow from some names to what a function the walk's texts say gives, given the inputs as `given` arranges
/// them among what the texts say; a truth given as a flag, 1 or 0.
fn written(
    space: &Space, inputs: &[&str], name: &str,
    given: impl for<'r> Fn(&Scope<Writer>, &[In<'r, Writer>]) -> Result<Vec<Meaning<Writer>>, String>,
) -> Arrow {
    let inputs: Vec<&str> = inputs.iter().chain(frame(space)).copied().collect();
    let arrow = tried(&inputs, |r, numbers| {
        let scope = said_at(space, space.moves().then(|| numbers[numbers.len() - 1]), r)?;
        let gave = lang::call(&scope, name, given(&scope, numbers)?, r)?;
        let gave = match gave {
            truth @ (Meaning::Truth(_) | Meaning::Holds(_)) => lang::call(&scope, "flag", vec![truth], r)?,
            numbers => numbers,
        };
        carried::numbers(&gave, r)
    });
    arrow.unwrap_or_else(|e| panic!("the eye's `{name}` is written: {e}"))
}

/// Three of an arrow's inputs, from the k-th, as a text is given them.
fn at<R: crate::arrow::Representation>(numbers: &[In<'_, R>], k: usize) -> Meaning<R> {
    three([numbers[k], numbers[k + 1], numbers[k + 2]])
}

impl Mover {
    /// What moves an eye through a space, written.
    pub fn of(space: &Space) -> Mover {
        let point = ["x", "y", "z", "heading_x", "heading_y", "heading_z"];
        let leaps = (0..space.rooms().len())
            .map(|room| written(space, &point, "leaps", |_, n| Ok(vec![Meaning::Known(Fraction::whole(room as i64)), at(n, 0), at(n, 3)])))
            .collect();
        let facing = written(space, &["surface", "x", "y", "z"], "facing-out", |_, n| Ok(vec![Meaning::Number(n[0].held()), at(n, 1)]));
        let doors = (0..space.doors().len())
            .map(|k| {
                let open = written(space, &point, "open", |scope, n| Ok(vec![door_of(scope, k)?, at(n, 0), at(n, 3)]));
                let through = written(space, &point, "through", |scope, n| Ok(vec![door_of(scope, k)?, at(n, 0), at(n, 3)]));
                (space.doors()[k].surface(), space.doors()[k].to(), open, through)
            })
            .collect();
        Mover { leaps, facing, doors, moves: space.moves() }
    }

    /// An eye moved: from where it is, along a way, as far as asked. Where the first surface it would meet has a
    /// door open there, it goes through as a ray does, into the room the door opens on, and what it carries (its
    /// frame, a direction each) goes through as headings do, each by itself; and on it goes, with what is left of
    /// the move. Where the surface is a wall, it stops `margin` short, and what is left goes on along the wall,
    /// once. The room it is in, where it is, and how far it went: as far as asked, unless a wall held it back. In
    /// the slice at `moment`, of a space that says t.
    pub fn moved(
        &self, room: usize, at: [f32; 3], way: [f32; 3], margin: f32, carried: &mut [[f32; 3]], moment: f32,
    ) -> (usize, [f32; 3], f32) {
        let now = if self.moves { vec![moment] } else { Vec::new() };
        let run = |arrow: &Arrow, inputs: &[f32]| arrow.run(&mut Float32, &[inputs, &now].concat());
        let (mut room, mut at, mut way) = (room, at, way);
        let mut slid = false;
        let mut went = 0.0;
        for _ in 0..8 {
            let long = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
            if long < 1e-9 {
                break;
            }
            let heading = way.map(|w| w / long);
            let met = run(&self.leaps[room], &[at, heading].concat());
            let (length, surface) = (met[0], met[1]);
            if long <= length - margin {
                at = std::array::from_fn(|k| at[k] + heading[k] * long);
                went += long;
                break;
            }
            // At the surface: through the door open there, if one is.
            let on: [f32; 3] = std::array::from_fn(|k| at[k] + heading[k] * length);
            let place = surface.round() as usize;
            let through = |door: &Arrow, heading: [f32; 3]| {
                let gone = run(door, &[on, heading].concat());
                ([gone[0], gone[1], gone[2]], [gone[3], gone[4], gone[5]])
            };
            let door = self.doors.iter().find(|(surface, _, open, _)| *surface == place && run(open, &[on, heading].concat())[0] > 0.5);
            if let Some((_, to, _, door)) = door {
                let (arrived, onward) = through(door, heading);
                for v in carried.iter_mut() {
                    let size = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                    if size > 0.0 {
                        let (_, gone) = through(door, v.map(|x| x / size));
                        *v = gone.map(|x| x * size);
                    }
                }
                room = *to;
                at = arrived;
                went += length;
                way = onward.map(|x| x * (long - length));
                continue;
            }
            // A wall: stopped short of it, and once, what is left goes on along it.
            let gone = (length - margin).max(0.0);
            at = std::array::from_fn(|k| at[k] + heading[k] * gone);
            went += gone;
            if slid {
                break;
            }
            slid = true;
            let out = run(&self.facing, &[surface, on[0], on[1], on[2]]);
            let left: [f32; 3] = std::array::from_fn(|k| heading[k] * (long - gone));
            let across = left[0] * out[0] + left[1] * out[1] + left[2] * out[2];
            way = std::array::from_fn(|k| left[k] - out[k] * across.max(0.0));
        }
        (room, at, went)
    }
}

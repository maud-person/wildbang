//! The gallery: mazes said in the maze language (`maze/`, kept in `BAG/gallery.maze`), and the ways of walking them
//! (`walk/`, `BAG/weaves.bang`).
//!
//! A maze is lowered to the space a walk walks, and a weaving is a weave said in bangscript (`BAG/weaves.bang`),
//! made into the walk's three arrows for that space. Any maze can be walked by any weaving that suits it: neither knows the
//! other, and nothing here branches on either.

use crate::arrow::Arrow;
use crate::maze::{Maze, Sight};
use crate::number::Fraction;
use crate::space::Space;
use crate::walk::{self, Arrows, Eye, Walk};
use crate::writer::{In, written};

/// The gallery, each maze as it is said: `BAG/gallery.maze`, a maze from each `maze` line to the next.
const GALLERY: &str = include_str!("../BAG/gallery.maze");

/// The gallery's mazes, each as it is said.
pub fn said() -> Vec<String> {
    let mut mazes: Vec<String> = Vec::new();
    for line in GALLERY.lines() {
        match (line.starts_with("maze "), mazes.last_mut()) {
            (true, _) => mazes.push(line.to_string()),
            (false, Some(maze)) => *maze += &format!("\n{line}"),
            (false, None) => {}
        }
    }
    mazes.iter().map(|maze| maze.trim_end().to_string()).collect()
}

/// The gallery, read. Every maze of it is read, or this is no gallery.
pub fn gallery() -> Vec<Maze> {
    said().iter().map(|text| Maze::parse(text).unwrap_or_else(|e| panic!("the gallery's maze does not read: {e}\n{text}"))).collect()
}

/// The place of a maze of the gallery, from 0, by its name or by its place from 1.
pub fn place(name: &str) -> Result<usize, String> {
    let maze = named(name)?;
    Ok(gallery().iter().position(|m| *m == maze).expect("a maze named is in the gallery"))
}

/// A maze of the gallery by its name, or by its place from 1; or one said in a file, by its path, ending `.maze`.
pub fn named(name: &str) -> Result<Maze, String> {
    if name.ends_with(".maze") {
        let text = std::fs::read_to_string(name).map_err(|e| format!("{name}: {e}"))?;
        return Maze::parse(&text).map_err(|e| format!("{name}: {e}"));
    }
    let mazes = gallery();
    if let Ok(k) = name.parse::<usize>() {
        return mazes.get(k.wrapping_sub(1)).cloned().ok_or_else(|| format!("the gallery has {} mazes, from 1", mazes.len()));
    }
    let names: Vec<String> = mazes.iter().map(|m| m.name().to_string()).collect();
    mazes
        .into_iter()
        .find(|m| m.name() == name)
        .ok_or_else(|| format!("no maze is named \"{name}\"; the gallery has: {}", names.join("; ")))
}

/// A way of walking, by its place in `BAG/weaves.bang` from 1, else as said: a weave's name there, or a weave.
pub fn weaving(said: &str) -> Result<String, String> {
    let weaves = walk::weaves();
    match said.parse::<usize>() {
        Ok(k) => weaves.get(k.wrapping_sub(1)).cloned().ok_or_else(|| format!("there are {} weavings, from 1", weaves.len())),
        Err(_) => Ok(said.to_string()),
    }
}

/// The place of a weaving in `BAG/weaves.bang`, from 0, by its name or its place from 1.
pub fn weaving_place(said: &str) -> Result<usize, String> {
    let name = weaving(said)?;
    walk::weaves()
        .iter()
        .position(|weave| *weave == name)
        .ok_or_else(|| format!("no weave is named \"{name}\"; there are: {}", walk::weaves().join(", ")))
}

/// A space walked by a weaving: what is said of the walk, and its three arrows.
pub fn woven(space: &Space, weave: &str) -> Result<(String, Arrows), String> {
    let walk = Walk::new(space, &weaving(weave)?)?;
    Ok((walk.said(), walk.arrows()?))
}

/// How wide a picture is seen, at a distance of one: half its width is three quarters of that distance.
const HALF_WIDTH: f32 = 0.75;

pub fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn unit(v: [f32; 3]) -> [f32; 3] {
    let long = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
    v.map(|x| x / long)
}

/// Where an eye is and which way it looks, in f32s, as it is held between frames: its room, its point, and its
/// ways forward, up and right, each a unit and each square to the others. Its right is its own, not found from the
/// other two: through a mirror the eye's frame is turned over, and so is all it sees, as the mirror showed it.
#[derive(Clone, Copy)]
pub struct Pose {
    pub room: usize,
    pub at: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
}

impl Pose {
    /// Where a maze's sight says: facing the point it faces, its up towards +z as near as that allows.
    pub fn of(sight: &Sight) -> Pose {
        let at = sight.at().map(|c| c.to_f32());
        let facing = sight.facing().map(|c| c.to_f32());
        let forward = unit(std::array::from_fn(|k| facing[k] - at[k]));
        let side = cross(forward, [0.0, 0.0, 1.0]);
        let side = match side.iter().map(|x| x * x).sum::<f32>() > 1e-8 {
            true => side,
            false => cross(forward, [0.0, 1.0, 0.0]),
        };
        let up = unit(cross(unit(side), forward));
        Pose { room: sight.room(), at, forward, up, right: unit(cross(forward, up)) }
    }

    /// Its frame squared up again, after going a little askew: forward kept, up made square to it, and right square
    /// to both on the side it was, so a frame a mirror turned over stays turned over.
    pub fn squared(self) -> Pose {
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let forward = unit(self.forward);
        let along = dot(self.up, forward);
        let up = unit(std::array::from_fn(|k| self.up[k] - forward[k] * along));
        let right = unit(cross(forward, up));
        let right = match dot(right, self.right) < 0.0 {
            true => right.map(|x| -x),
            false => right,
        };
        Pose { forward, up, right, ..self }
    }

    /// The eye a walk's start takes, for a picture so many times as wide as it is high: its right and up as long
    /// as half the picture is wide and high at a distance of one.
    pub fn seen(&self, aspect: f32) -> Eye<f32> {
        Eye {
            at: self.at,
            room: self.room as f32,
            right: self.right.map(|x| x * HALF_WIDTH * aspect),
            up: self.up.map(|x| x * HALF_WIDTH),
            forward: self.forward,
        }
    }
}

/// An eye's numbers, and after them what a frame says besides (`walk::frame`): the moment, where the space says t.
/// What a walk takes after a point.
fn framed(eye: &Eye<f32>, frame: &[f32]) -> Vec<f32> {
    eye.numbers().into_iter().chain(frame.iter().copied()).collect()
}

/// An arrow from a point of the picture to that point, the eye's numbers and the frame's, said: what the walk's
/// arrows take, for one eye that does not move, at one moment.
pub fn seen_from(eye: &Eye<f32>, frame: &[f32]) -> Arrow {
    written(&["x", "y"], |r, given| {
        let numbers = framed(eye, frame);
        let mut out = vec![given[0], given[1]];
        out.extend(numbers.into_iter().map(|v| In::said(r, Fraction::of_f32(v).expect("an eye's numbers are finite"))));
        out
    })
}

/// How a picture's walks went, at points spread over it: how many steps a ray took on average and at most, and
/// how many had not ended when their steps ran out.
pub struct Went {
    pub mean: f64,
    pub most: f32,
    pub unended: usize,
    pub rays: usize,
}

impl Went {
    /// How far its rays went, as a sentence says it: the mean, the most, and of how many.
    pub fn said(&self) -> String {
        format!("a ray takes {:.2} on average, {} at most, of {} rays spread over the picture", self.mean, self.most, self.rays)
    }
}

/// Walk rays from a fixed eye to points spread over the picture, on the reference: what a ray carries at the end.
/// Where among a walk's numbers it says whether it has ended and how many steps it took, its arrows say.
pub fn went(arrows: &Arrows, eye: &Eye<f32>, frame: &[f32], across: usize) -> Result<Went, String> {
    let numbers = framed(eye, frame);
    let ray = arrows.ray()?;
    let points: Vec<Vec<f32>> = (0..across * across)
        .map(|k| {
            [(k / across) as f32, (k % across) as f32]
                .map(|c| (c + 0.5) / across as f32)
                .into_iter()
                .chain(numbers.iter().copied())
                .collect()
        })
        .collect();
    let (mut sum, mut most, mut unended) = (0.0, 0.0f32, 0);
    for state in crate::represent::by_reference(&ray, &points) {
        let (ended, taken) = (state[arrows.ended], state[arrows.taken]);
        sum += taken as f64;
        most = most.max(taken);
        unended += (ended < 0.5) as usize;
    }
    Ok(Went { mean: sum / (across * across) as f64, most, unended, rays: across * across })
}

/// What a walk's rays run of its step, where each operation is run only under the truths it is wanted under
/// (`Arrow::guards`), as a chip that blocks under truths runs it: what is written (`Facts::step`) is every room's
/// and every door's, and what is run is what a ray, where it is, asks. Over the rays of a picture 32 points a side,
/// in groups of eight neighbours, 4 by 2: the operations a ray runs a step, each ray alone (a lane of the card, under
/// its `if`s); and those a group runs a turn, an operation run where any ray of the eight still walking wants it (the
/// 5800, which jumps a block only where no lane wants it). Nothing, of a step that loops (a march).
pub struct Ran {
    pub alone: f64,
    pub eights: f64,
}

pub fn ran(arrows: &Arrows, eye: &Eye<f32>, frame: &[f32]) -> Option<Ran> {
    let step = &arrows.step;
    if step.loops() {
        return None;
    }
    let wanted = step.wanted();
    let guards = step.guards(&wanted);
    let numbers = framed(eye, frame);
    let across = 32;
    let (mut alone, mut steps, mut together, mut turns) = (0usize, 0usize, 0usize, 0usize);
    for group in 0..across * across / 8 {
        // Eight neighbours, 4 by 2, each begun; then turn by turn, those still walking.
        let (tx, ty) = (4 * (group % (across / 4)), 2 * (group / (across / 4)));
        let mut states: Vec<Vec<f32>> = (0..8)
            .map(|k| {
                let point = [tx + k % 4, ty + k / 4].map(|c| (c as f32 + 0.5) / across as f32);
                let given: Vec<f32> = point.into_iter().chain(numbers.iter().copied()).collect();
                arrows.start.run(&mut crate::represent::Float32, &given)
            })
            .collect();
        for _ in 0..arrows.turns {
            let mut any = vec![false; wanted.len()];
            let mut walking = false;
            for state in states.iter_mut().filter(|state| state[arrows.ended] < 0.5) {
                let given: Vec<f32> = state.iter().chain(frame).copied().collect();
                let (next, run) = step.run_counted(&guards, &wanted, &given);
                alone += run.iter().filter(|&&ran| ran).count();
                steps += 1;
                any.iter_mut().zip(&run).for_each(|(any, &ran)| *any |= ran);
                walking = true;
                *state = next;
            }
            if !walking {
                break;
            }
            together += any.iter().filter(|&&ran| ran).count();
            turns += 1;
        }
    }
    (steps > 0).then(|| Ran { alone: alone as f64 / steps as f64, eights: together as f64 / turns as f64 })
}

/// What a walk's lanes pay for running together: each chip runs a group of rays as one, and a group takes as many
/// turns as its slowest ray. Over groups of neighbouring rays of a picture 256 points a side, at 32 places spread
/// over it: the turns a group pays for each step its rays take, in rows of 32 (a warp of the card's kernel), in
/// tiles of 8 by 4 (a warp of its window's shader), and in runs of 8 (a ymm register of the 5800); and unrolled,
/// where every ray takes every turn.
pub struct Lanes {
    pub rows: f64,
    pub tiles: f64,
    pub eights: f64,
    pub unrolled: f64,
}

/// The side of the picture lanes are grouped over, and how many places groups are taken at.
const LANES_SIDE: usize = 256;
const LANES_AT: usize = 32;

pub fn lanes(arrows: &Arrows, eye: &Eye<f32>, frame: &[f32]) -> Result<Lanes, String> {
    let ray = arrows.ray()?;
    let numbers = framed(eye, frame);
    // The places, spread over the picture: 8 across and 4 down, each a corner of 32 by 4 points; at each, a row of 32
    // and a tile of 8 by 4 below it, their rays walked together on the reference, in lanes.
    let place = |k: usize| ((k % 8) * (LANES_SIDE / 8), (k / 8) * (LANES_SIDE / 4) + LANES_SIDE / 8);
    let at = |i: usize, j: usize| -> Vec<f32> {
        [i, j].map(|c| (c as f32 + 0.5) / LANES_SIDE as f32).into_iter().chain(numbers.iter().copied()).collect()
    };
    let points: Vec<Vec<f32>> = (0..LANES_AT)
        .flat_map(|k| {
            let (x, y) = place(k);
            (0..32).map(move |i| (x + i, y)).chain((0..32).map(move |n| (x + n % 8, y + 1 + n / 8)))
        })
        .map(|(i, j)| at(i, j))
        .collect();
    let steps: Vec<f64> = crate::represent::by_reference(&ray, &points).iter().map(|state| state[arrows.taken] as f64).collect();
    // What groups of so many rays pay, over what their rays take: the most each group takes, times its rays.
    let paid = |groups: &[Vec<f64>]| {
        let taken: f64 = groups.iter().flatten().sum();
        let paid: f64 = groups.iter().map(|g| g.iter().cloned().fold(0.0, f64::max) * g.len() as f64).sum();
        if taken > 0.0 { paid / taken } else { 1.0 }
    };
    let (mut rows, mut tiles, mut eights) = (Vec::new(), Vec::new(), Vec::new());
    for place in steps.chunks(64) {
        let (row, tile) = place.split_at(32);
        eights.extend(row.chunks(8).map(<[f64]>::to_vec));
        rows.push(row.to_vec());
        tiles.push(tile.to_vec());
    }
    let taken: f64 = rows.iter().flatten().sum::<f64>() / (32 * LANES_AT) as f64;
    Ok(Lanes {
        rows: paid(&rows),
        tiles: paid(&tiles),
        eights: paid(&eights),
        unrolled: if taken > 0.0 { arrows.turns as f64 / taken } else { 1.0 },
    })
}

/// What of the CPU a walk's kernel may be run on: so many threads, held to the hardware threads of so many cores
/// (`--allow 5800:core=4,5800:thread=8`; every one, where nothing is said). The card's launch is spread by its
/// driver.
#[derive(Clone, Copy)]
pub struct Cpu {
    pub threads: usize,
    pub cores: usize,
}

impl Cpu {
    /// Every hardware thread of every core the machine has: on the 5800, sixteen of eight.
    pub fn all() -> Cpu {
        let cores = crate::device::ryzen_5800x::cores_of_the_machine();
        Cpu { threads: cores.iter().map(Vec::len).sum::<usize>().max(1), cores: cores.len().max(1) }
    }
}

/// How a walk's kernel is made and run on a device: as said (`--tune`), else as its gem says (`gems`), else the
/// default; and a line saying which, where it was a gem.
fn tuned(device: crate::device::Device, given: &Arrow, cpu: Cpu, said: Option<crate::device::Tuning>) -> (crate::device::Tuning, String) {
    if let Some(tuning) = said {
        return (tuning, String::new());
    }
    match crate::gems::found(device, given, cpu.threads) {
        Some((tuning, key)) => (tuning, format!("tuning     {}, as its gem says (BAG/GEMS/{key}.gem)\n", tuning.said(device))),
        None => (crate::device::Tuning::DEFAULT, String::new()),
    }
}

/// A walk as a chip is given it, by its maze's name and its weave's: the maze's own eye written in, looped, folded;
/// and the walk said, by name and as its weave says it.
fn given_to_a_chip(name: &str, weave: &str) -> Result<(String, Arrow), String> {
    let maze = named(name)?;
    let (said, arrows) = woven(&Space::of(&maze), weave)?;
    let eye = Pose::of(maze.eye()).seen(1.0);
    let whole = seen_from(&eye, &arrows.still).then(&arrows.whole()?)?;
    Ok((format!("{} by {said}", maze.name()), crate::narrow::folded(&whole)))
}

/// The same walk as a chip is given it, written the other way: its step asking a room's own doors under the room
/// (`Space::asking_doors_under_rooms`). What a tuning that says `rooms=1` is given; the same bits.
fn asking_doors_under_rooms(maze: &Maze, weave: &str, eye: &Eye<f32>, frame: &[f32]) -> Result<Arrow, String> {
    let (_, arrows) = woven(&Space::of(maze).asking_doors_under_rooms(), weave)?;
    Ok(crate::narrow::folded(&seen_from(eye, frame).then(&arrows.whole()?)?))
}

/// As `asking_doors_under_rooms`, of a walk by its maze's name, from the maze's own eye, still.
fn under_rooms_to_a_chip(name: &str, weave: &str) -> Result<Arrow, String> {
    let maze = named(name)?;
    let (_, arrows) = woven(&Space::of(&maze), weave)?;
    asking_doors_under_rooms(&maze, weave, &Pose::of(maze.eye()).seen(1.0), &arrows.still)
}

/// A walk's kernel for a device, as a picture of it is made (its gem's tuning, or the default, unless one is said):
/// what is written for it, the 5800's bytes or the 3080's WGSL (`Kernel::written`).
pub fn kernel_said(
    name: &str, weave: &str, device: crate::device::Device, cpu: Cpu, tuning: Option<crate::device::Tuning>,
) -> Result<String, String> {
    let (_, given) = given_to_a_chip(name, weave)?;
    let (tuning, _) = tuned(device, &given, cpu, tuning);
    let given = if tuning.rooms { under_rooms_to_a_chip(name, weave)? } else { given };
    crate::device::Kernel::written(device, &given, tuning)
}

/// A walk's knobs searched on a device, as far as `bound` goes, its gem continued where there is one (or begun anew,
/// where `fresh`), and kept (`gems::search`).
pub fn gem(
    name: &str, weave: &str, device: crate::device::Device, cpu: Cpu, bound: crate::gems::Bound, seed: u64, fresh: bool,
) -> Result<String, String> {
    let (said, looped) = given_to_a_chip(name, weave)?;
    let under_rooms = under_rooms_to_a_chip(name, weave)?;
    Ok(crate::gems::told(&crate::gems::search(device, [&looped, &under_rooms], &said, cpu.threads, bound, seed, fresh)?))
}

/// Every gem kept, a row each, tab-separated: its standing today (current, stale, gone, or of another machine), its
/// chip, how far its knob space is searched, how much faster its best is than the default, its best and both times,
/// how many searches made it and the last, and its walk by name; then, after a `#`, the gems counted.
pub fn gems() -> String {
    let mut rows = String::from("standing\tchip\tsearched\tof\tgain\tbest\tns\tdefault ns\tsearches\tlast\twalk\n");
    let mut count = [0usize; 4];
    let mut partial = 0;
    for (_, gem) in crate::gems::kept() {
        let arrow = gem.named().and_then(|(maze, weave)| given_to_a_chip(maze, weave).ok()).map(|(_, arrow)| arrow);
        let standing = crate::gems::Standing::of(&gem, arrow.as_ref());
        count[standing as usize] += 1;
        let (searched, of) = gem.searched();
        partial += (standing == crate::gems::Standing::Current && searched < of) as usize;
        let name = gem.named().map_or(gem.walk.clone(), |(maze, weave)| format!("{maze} by {weave}"));
        let chip = match gem.device {
            crate::device::Device::Ryzen5800x => "5800",
            crate::device::Device::Rtx3080 => "3080",
        };
        rows += &format!(
            "{}\t{chip}\t{searched}\t{of}\t{:.2}\t{}\t{:.1}\t{:.1}\t{}\t{}\t{name}\n",
            standing.said(),
            gem.default_ns / gem.best_ns,
            gem.best.said(gem.device),
            gem.best_ns,
            gem.default_ns,
            gem.sessions.len(),
            gem.sessions.last().map_or("", String::as_str),
        );
    }
    let [current, stale, gone, elsewhere] = count;
    rows + &format!(
        "# {current} current ({partial} searched in part), {stale} stale, {gone} gone, {elsewhere} of another machine{}\n",
        if stale + partial > 0 { "; wildbang --mine continues the stale and the partial" } else { "" }
    )
}

/// Every singularity of every maze of the gallery (`walk::singularities`), a row each, tab-separated: the maze, its
/// room, what it is, whether it is proved, and where: exactly, where it is, else the box it is in.
pub fn singularities() -> Result<String, String> {
    let mut rows = String::from("maze\tname\troom\tsingularity\tproved\twhere\n");
    for (m, maze) in gallery().iter().enumerate() {
        let space = Space::of(maze);
        for s in walk::singularities(&space).map_err(|e| format!("{}: {e}", maze.name()))? {
            let place = match s.point {
                Some(p) => format!("({}, {}, {})", p[0], p[1], p[2]),
                None => (0..3).map(|k| format!("[{:.4}, {:.4}]", s.low[k].about(), s.high[k].about())).collect::<Vec<_>>().join(" × "),
            };
            let room = maze.rooms().get(s.room).map_or(s.room.to_string(), |r| r.name().to_string());
            rows += &format!("{}\t{}\t{room}\t{}\t{}\t{place}\n", m + 1, maze.name(), s.kind, if s.proved { "yes" } else { "no" });
        }
    }
    Ok(rows)
}

/// A budget of time spent on the gems kept: on each stale one (its walk's arrow moved; begun again from its best)
/// and each searched in part, of this machine, the stale first and then the least searched, each given an even share
/// of what is left; what each was given, told.
pub fn mine(budget: std::time::Duration, devices: &[crate::device::Device], cpu: Cpu) -> Result<String, String> {
    use crate::gems::{Bound, Standing};
    let mut wanting: Vec<(Standing, f64, crate::gems::Gem, String, Arrow)> = Vec::new();
    for (_, gem) in crate::gems::kept() {
        let Some((maze, weave)) = gem.named() else { continue };
        let Ok((said, arrow)) = given_to_a_chip(maze, weave) else { continue };
        let standing = Standing::of(&gem, Some(&arrow));
        let (searched, of) = gem.searched();
        let wants = standing == Standing::Stale || (standing == Standing::Current && searched < of);
        if wants && devices.contains(&gem.device) && gem.threads == cpu.threads {
            wanting.push((standing, searched as f64 / of as f64, gem, said, arrow));
        }
    }
    if wanting.is_empty() {
        return Ok("every gem of this machine is current and searched whole: nothing to mine\n".into());
    }
    wanting.sort_by(|a, b| (a.0 != Standing::Stale).cmp(&(b.0 != Standing::Stale)).then(a.1.total_cmp(&b.1)));
    let begun = std::time::Instant::now();
    let mut told = String::new();
    let count = wanting.len();
    for (k, (standing, _, gem, said, arrow)) in wanting.into_iter().enumerate() {
        let left = budget.saturating_sub(begun.elapsed());
        if left.is_zero() {
            told += &format!("{said} on the {:?}: no time left\n", gem.device);
            continue;
        }
        let share = left / (count - k) as u32;
        let Some(Ok(under_rooms)) = gem.named().map(|(maze, weave)| under_rooms_to_a_chip(maze, weave)) else { continue };
        let mined = crate::gems::search(gem.device, [&arrow, &under_rooms], &said, cpu.threads, Bound::For(share), gem.seed, false)?;
        let (searched, of) = mined.gem.searched();
        told += &format!(
            "{} on the {:?}, {}: {} points in {:.0} s, {searched} of {of} searched; best {}, {:.2} times the default\n",
            gem.named().map_or(said.clone(), |(maze, weave)| format!("{maze} by {weave}")),
            gem.device,
            standing.said(),
            mined.timed,
            mined.took.as_secs_f64(),
            mined.gem.best.said(gem.device),
            mined.gem.default_ns / mined.gem.best_ns
        );
    }
    Ok(told + &format!("{:.0} s spent of {:.0}\n", begun.elapsed().as_secs_f64(), budget.as_secs_f64()))
}

/// A walk raced, each way it can be run, from the maze's own eye: interpreted (its text evaluated on `Float32` a
/// point at a time, no arrow written), the reference (the arrow run on `Float32`, `LANES` points at a time), and each chip
/// (its kernel made from the looped arrow, then run over a picture). For each, as tab-separated lines: how long it
/// took to make, over how many points it ran, how long the run took and what in it was the kernel's own, a point's
/// share, and the time spent moving numbers to the chip and back. The interpreter and the reference run over fewer
/// points, spread over the picture: the interpreter until half a second has gone, since a curved walk interpreted,
/// its step said again at every turn a ray takes, takes seconds a point.
pub fn raced(name: &str, weave: &str, cpu: Cpu, tuning: Option<crate::device::Tuning>) -> Result<String, String> {
    use crate::device::{Device, Kernel};
    use crate::picture::{ms, timed};
    let maze = named(name)?;
    let space = Space::of(&maze);
    let walk = Walk::new(&space, &weaving(weave)?)?;
    let (arrows, making) = timed(|| walk.arrows());
    let arrows = arrows?;
    let eye = Pose::of(maze.eye()).seen(1.0);
    let whole = seen_from(&eye, &arrows.still).then(&arrows.whole()?)?;
    let spread = |side: usize| -> Vec<[f32; 2]> {
        (0..side * side).map(|k| [((k % side) as f32 + 0.5) / side as f32, ((k / side) as f32 + 0.5) / side as f32]).collect()
    };
    let mut told = String::from("path\tmake ms\tpoints\trun ms\tkernel ms\tns a point\tmoving ms\n");
    let mut line = |path: &str, make: f64, points: usize, run: f64, kernel: f64, moving: f64| {
        told += &format!("{path}\t{make:.3}\t{points}\t{run:.3}\t{kernel:.3}\t{:.1}\t{moving:.3}\n", kernel * 1e6 / points as f64);
    };
    // Interpreted, point after point of 16 spread over the picture, until half a second has gone: a curved walk
    // interpreted takes seconds a point.
    let started = std::time::Instant::now();
    let mut interpreted = 0;
    for point in spread(4) {
        walk.interpreted(&eye, &arrows.still, &[point])?;
        interpreted += 1;
        if started.elapsed().as_secs_f64() > 0.5 {
            break;
        }
    }
    let interpreting = ms(started.elapsed());
    line("interpreted", 0.0, interpreted, interpreting, interpreting, 0.0);
    let some = spread(64);
    let points: Vec<Vec<f32>> = some.iter().map(|p| p.to_vec()).collect();
    let (_, running) = timed(|| std::hint::black_box(crate::represent::by_reference(&whole, &points)));
    line("reference", ms(making), some.len(), ms(running), ms(running), 0.0);
    let side = 256;
    let (looped, folding) = timed(|| crate::narrow::folded(&whole));
    for (device, path) in [(Device::Ryzen5800x, "5800"), (Device::Rtx3080, "3080")] {
        crate::device::start(device)?;
        let (tuning, _) = tuned(device, &looped, cpu, tuning);
        let (xs, ys, _) = crate::picture::points(side, tuning.tiles);
        let given = [xs, ys];
        // The walk written as the tuning asks (`Tuning::rooms`).
        let other = if tuning.rooms { Some(asking_doors_under_rooms(&maze, weave, &eye, &arrows.still)?) } else { None };
        let looped = other.as_ref().unwrap_or(&looped);
        let (kernel, compiling) = timed(|| Kernel::tuned(device, looped, tuning));
        let mut kernel = kernel?;
        kernel.allow(cpu.threads, cpu.cores);
        // Once to warm what a first run makes ready, then the run timed.
        kernel.run(&given)?;
        let (gave, running) = timed(|| kernel.run(&given));
        gave?;
        let spent = kernel.spent();
        line(path, ms(folding) + ms(compiling), given[0].len(), ms(running), ms(spent.kernel), ms(spent.moving));
    }
    Ok(told)
}

/// A maze of the gallery walked by one of its weavings, as the walk's three arrows, each as its line: what a walk
/// is compared by, as text (`TOOLS/census/`).
pub fn arrows_said(maze: &Maze, weave: &str) -> Result<String, String> {
    Ok(arrows_text(&woven(&Space::of(maze), weave)?.1))
}

/// A walk's three arrows, each as its line.
fn arrows_text(arrows: &Arrows) -> String {
    let graph = crate::arrow::mixed(b'w', [arrows.start.graph(), arrows.step.graph(), arrows.finish.graph(), arrows.turns as u64]);
    format!("graph {graph:016x}\nstart\n{}step\n{}finish\n{}turns {}\n", arrows.start, arrows.step, arrows.finish, arrows.turns)
}

/// What a walk comes to before it is drawn: its arrows' sizes, how far its rays go, and what its lanes pay. The report
/// says it as lines (`said`), and the census keeps it as a row of numbers under their names (`row`), so that nothing
/// reads the lines back.
pub struct Facts {
    /// The operations of the start, a step and the finish, and the most steps a ray takes.
    pub start: usize,
    pub step: usize,
    pub finish: usize,
    pub turns: usize,
    /// The walk's operations in all, unrolled; and once folded, as the 5800 is given them.
    pub unrolled: usize,
    pub folded: usize,
    /// Looped, as the card is given them; and that, folded.
    pub looped: usize,
    pub looped_folded: usize,
    pub went: Went,
    pub lanes: Lanes,
    /// What its rays run of a step (`ran`): nothing, where the step loops.
    pub ran: Option<Ran>,
}

/// The census's names for a walk's facts, in the order a row gives them; a walk refused has none of them, but why.
pub const FACTS: &str = "written\trefused\tstart\tstep\tfinish\tturns\tin all\tonce folded\tlooped\tlooped folded\t\
mean steps\tmost steps\trays\tunended\trows of 32\ttiles of 8 by 4\truns of 8\tunrolled";

impl Facts {
    /// A walk's facts, seen from an eye at a frame's moment, and its whole arrow, looped, as the eye sees it then.
    pub fn of(arrows: &Arrows, eye: &Eye<f32>, frame: &[f32]) -> Result<(Facts, Arrow), String> {
        let whole = seen_from(eye, frame).then(&arrows.whole()?)?;
        let unrolled = whole.unrolled();
        let left = |arrow: &Arrow| crate::narrow::folded(arrow).operations();
        let facts = Facts {
            start: arrows.start.operations(),
            step: arrows.step.operations(),
            finish: arrows.finish.operations(),
            turns: arrows.turns,
            unrolled: unrolled.operations(),
            folded: left(&unrolled),
            looped: whole.operations(),
            looped_folded: left(&whole),
            went: went(arrows, eye, frame, 32)?,
            lanes: lanes(arrows, eye, frame)?,
            ran: ran(arrows, eye, frame),
        };
        Ok((facts, whole))
    }

    /// As the report says them: its arrows, its steps and its lanes, a line each.
    pub fn said(&self) -> String {
        let (went, lanes) = (&self.went, &self.lanes);
        let ended = match went.unended {
            0 => format!("every one ended within its {} steps", self.turns),
            n => format!("{n} had NOT ended when their {} steps ran out", self.turns),
        };
        format!(
            "arrows     the start {} operations, a step {}, the finish {}; {} steps: {} in all, {} once folded; looped, {}, {} once folded\n\
             steps      {}; {ended}\n\
             lanes      a group pays {:.2} turns for each step its rays take in rows of 32, {:.2} in tiles of 8 by 4, {:.2} in runs of 8; unrolled, {:.1}\n",
            self.start,
            self.step,
            self.finish,
            self.turns,
            self.unrolled,
            self.folded,
            self.looped,
            self.looped_folded,
            went.said(),
            lanes.rows,
            lanes.tiles,
            lanes.eights,
            lanes.unrolled,
        ) + &self.ran.as_ref().map_or(String::new(), |ran| {
            format!(
                "run        of a step's {} operations a ray runs {:.1}, each run only under the truths it is wanted under; a group of eight, {:.1}\n",
                self.step, ran.alone, ran.eights
            )
        })
    }

    /// As the census keeps them: a row of numbers, under `FACTS`.
    pub fn row(&self) -> String {
        let (went, lanes) = (&self.went, &self.lanes);
        format!(
            "yes\t\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.start,
            self.step,
            self.finish,
            self.turns,
            self.unrolled,
            self.folded,
            self.looped,
            self.looped_folded,
            went.mean,
            went.most,
            went.rays,
            went.unended,
            lanes.rows,
            lanes.tiles,
            lanes.eights,
            lanes.unrolled,
        )
    }
}

/// The gallery as the census keeps it: each maze and each weave, by its place and its name.
pub fn listed() -> String {
    let mazes = gallery().iter().enumerate().map(|(k, maze)| format!("maze\t{}\t{}\n", k + 1, maze.name())).collect::<String>();
    let weaves = walk::weaves().iter().enumerate().map(|(k, weave)| format!("weave\t{}\t{weave}\n", k + 1)).collect::<String>();
    format!("kind\tplace\tname\n{mazes}{weaves}")
}

/// The names of what the census keeps of a walk, in the order a row gives them.
pub fn census_head() -> String {
    format!("{FACTS}\t5800 kernel\t3080 kernel")
}

/// A walk of the gallery as the census keeps it, a row under `census_head`: its facts (`FACTS`), and a digest of
/// what is written for each chip to run it, at the default tuning, so that it moves where what is written moves and
/// not where a gem does; or, refused, why, on one line.
pub fn census(maze: &Maze, weave: &str) -> String {
    let arrows = woven(&Space::of(maze), weave).map(|(_, arrows)| arrows);
    census_row(maze, arrows.as_ref().map_err(Clone::clone))
}

/// A walk's row of the census, from its arrows, or from why it has none.
fn census_row(maze: &Maze, arrows: Result<&Arrows, String>) -> String {
    use crate::device::{Device, Kernel, Tuning};
    let kept = arrows.and_then(|arrows| {
        let (facts, whole) = Facts::of(arrows, &Pose::of(maze.eye()).seen(1.0), &arrows.still)?;
        let given = crate::narrow::folded(&whole);
        let digest = |device| Kernel::written(device, &given, Tuning::DEFAULT).map(|w| format!("{:016x}", crate::gems::fnv(&w)));
        Ok(format!("{}\t{}\t{}", facts.row(), digest(Device::Ryzen5800x)?, digest(Device::Rtx3080)?))
    });
    match kept {
        Ok(row) => row,
        Err(why) => format!("no\t{}{}", why.replace(['\t', '\n'], " "), "\t".repeat(census_head().matches('\t').count() - 1)),
    }
}

/// What the tools ask of a walk: its row of the census, its three arrows, its drawn arrow.
#[derive(Clone, Copy, PartialEq)]
pub enum Asked {
    Census,
    Arrows,
    Drawn,
}

impl Asked {
    /// As the line before it names it.
    fn name(self) -> &'static str {
        match self {
            Asked::Census => "census",
            Asked::Arrows => "arrows",
            Asked::Drawn => "drawn",
        }
    }
}

/// What the tools ask of every walk at once, written as each is had: the gallery read, and proved, once, and each walk
/// lowered once for all that is asked of it, the walks shared among the machine's threads. Each thing asked of a walk
/// under a line naming it, `walk M W what`, M and W the maze's and the weave's places from 1; the census's row, or a
/// walk's arrows as a lone run says them, or, refused, `refused why`. The census's names first, `head ...`, where it is
/// asked. A walk that panics is refused, and says so; the rest go on. The walks come in the order they are had.
pub fn every_walk(asked: &[Asked]) {
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mazes = gallery();
    let walks: Vec<(usize, usize)> = (0..mazes.len()).flat_map(|m| (1..=walk::weaves().len()).map(move |w| (m, w))).collect();
    let out = std::sync::Mutex::new(std::io::stdout());
    if asked.contains(&Asked::Census) {
        let _ = out.lock().map(|mut o| o.write_all(format!("head\t{}\n", census_head()).as_bytes()));
    }
    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            scope.spawn(|| {
                while let Some(&(m, w)) = walks.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let said = walked(&mazes[m], m + 1, w, asked);
                    let _ = out.lock().map(|mut o| o.write_all(said.as_bytes()));
                }
            });
        }
    });
}

/// One walk, lowered once, and all that is asked of it, each under its line.
fn walked(maze: &Maze, m: usize, w: usize, asked: &[Asked]) -> String {
    let all = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let arrows = woven(&Space::of(maze), &w.to_string()).map(|(_, arrows)| arrows);
        asked
            .iter()
            .map(|&what| match what {
                Asked::Census => Ok(census_row(maze, arrows.as_ref().map_err(Clone::clone))),
                Asked::Arrows => arrows.as_ref().map(arrows_text).map_err(Clone::clone),
                Asked::Drawn => arrows.as_ref().map_err(Clone::clone).and_then(|arrows| drawn_text(maze, arrows)),
            })
            .collect::<Vec<_>>()
    }));
    let all = all.unwrap_or_else(|panic| {
        let why = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()));
        let why = format!("it panicked: {}", why.unwrap_or_default());
        asked.iter().map(|&what| if what == Asked::Census { Ok(census_row(maze, Err(why.clone()))) } else { Err(why.clone()) }).collect()
    });
    let mut said = String::new();
    for (&what, part) in asked.iter().zip(all) {
        said += &format!("walk\t{m}\t{w}\t{}\n", what.name());
        match part {
            Ok(text) if what == Asked::Census => said += &format!("{text}\n"),
            Ok(text) => said += &text,
            Err(why) => said += &format!("refused\t{}\n", why.replace(['\t', '\n'], " ")),
        }
    }
    said
}

/// A maze of the gallery walked by one of its weavings, seen by the maze's own eye for a picture so many times as
/// wide as it is high, as a kernel on the 5800: given points of the picture (x from the left, y from the top, each
/// from 0 to 1), it gives the colour at each, as the looped arrow gives it (bit for bit the reference's), on every
/// thread of the machine. What a page's picture of a walk is drawn by.
pub fn seen_on_5800(name: &str, weave: &str, aspect: f32) -> Result<crate::device::Kernel, String> {
    let maze = named(name)?;
    let (_, arrows) = woven(&Space::of(&maze), weave)?;
    let whole = seen_from(&Pose::of(maze.eye()).seen(aspect), &arrows.still).then(&arrows.whole()?)?;
    let given = crate::narrow::folded(&whole);
    let mut kernel = crate::device::Kernel::new(crate::device::Device::Ryzen5800x, &given)?;
    let cpu = Cpu::all();
    kernel.allow(cpu.threads, cpu.cores);
    Ok(kernel)
}

/// A maze of the gallery walked by one of its weavings, as its drawn arrow, folded, as its line: what a chip is
/// given, and what a change to how the walk is said must leave as it is (`TOOLS/census/`). The eye is written in,
/// start, the step repeated and finish composed whole, its repeat looped; and that unrolled and folded, as a chip
/// that does not loop is given it.
pub fn drawn_said(maze: &Maze, weave: &str) -> Result<String, String> {
    drawn_text(maze, &woven(&Space::of(maze), weave)?.1)
}

/// A walk's drawn arrow, from its arrows, as its line.
fn drawn_text(maze: &Maze, arrows: &Arrows) -> Result<String, String> {
    let whole = seen_from(&Pose::of(maze.eye()).seen(1.0), &arrows.still).then(&arrows.whole()?)?;
    let drawn = crate::narrow::folded(&whole.unrolled());
    Ok(format!("graph {:016x}\n{drawn}", drawn.graph()))
}

/// What is told of a maze of the gallery walked by one of its weavings: what is said of both, how each gluing is
/// crossed, how big the arrows are, and how the walks went; and where a picture is asked for (a file, how many
/// points a side, a device), the picture drawn on the device, or by the reference where the device cannot hold the
/// walk. `list` tells the gallery and the weavings.
pub fn told(
    name: &str, weave: &str, moment: f32, drawn: Option<(&str, usize, crate::device::Device)>, cpu: Cpu,
    tuning: Option<crate::device::Tuning>,
) -> Result<Told, String> {
    if name == "list" {
        let mut told = String::from("mazes\n");
        for (k, maze) in gallery().iter().enumerate() {
            told += &format!("  {:>2}  {}\n", k + 1, maze.name());
        }
        told += "weavings\n";
        for (k, weave) in walk::weaves().iter().enumerate() {
            told += &format!("  {:>2}  {weave}\n", k + 1);
        }
        return Ok(Told { said: told, held: None });
    }
    let maze = named(name)?;
    let space = Space::of(&maze);
    let (said, arrows) = woven(&space, weave)?;
    let eye = Pose::of(maze.eye()).seen(1.0);
    // The moment asked, of a maze that says t; one that is still is the same at every moment, and takes none.
    let frame = vec![moment; arrows.still.len()];
    let (facts, whole) = Facts::of(&arrows, &eye, &frame)?;
    let mut told = String::new();
    let declared = maze.to_string();
    for (k, line) in declared.lines().enumerate() {
        told += &match k {
            0 => format!("maze       {}\n", line.trim_start_matches("maze ")),
            _ => format!("           {line}\n"),
        };
    }
    if !maze.gluings().is_empty() {
        let crossed: Vec<String> = maze.gluings().iter().map(|g| format!("{:?}", g.crossing()).to_lowercase()).collect();
        told += &format!("crossed    as found: {}\n", crossed.join(", "));
    }
    if let Some(lap) = maze.lap() {
        told += &format!("lap        as found: what goes round comes back to itself {lap} later, and the moment is taken modulo that\n");
    }
    told += &format!("walk       {said}\n");
    told += &facts.said();
    let Some((file, side, device)) = drawn else {
        return Ok(Told { said: told, held: None });
    };
    let every = (side * side / 4096).max(1);
    // The reference walks as the window does, its turns after the end not taken.
    let reference = |points: &[Vec<f32>]| crate::represent::by_reference(&whole, points);
    // Both chips loop: each is given the walk looped, folded (`narrow::folded`).
    let given = crate::narrow::folded(&whole);
    let (tuning, by) = tuned(device, &given, cpu, tuning);
    told += &by;
    // The walk written as the tuning asks (`Tuning::rooms`): the same bits, so the reference stays the one above.
    let given = if tuning.rooms { asking_doors_under_rooms(&maze, weave, &eye, &frame)? } else { given };
    let made = crate::device::start(device).and_then(|()| crate::device::Kernel::tuned(device, &given, tuning)).map(|mut kernel| {
        kernel.allow(cpu.threads, cpu.cores);
        kernel
    });
    let drawn = match made {
        Ok(mut kernel) => crate::picture::picture(&given, &reference, Some(&mut kernel), side, file, every, tuning.tiles)?,
        Err(why) => {
            let drawn = crate::picture::picture(&given, &reference, None, side, file, every, false)?;
            crate::picture::Drawn {
                said: format!("device     the {device:?} cannot hold it: {why}. The reference draws it\n{}", drawn.said),
                ..drawn
            }
        }
    };
    told += &drawn.said;
    Ok(Told { said: told, held: drawn.held })
}

/// A walk told: what is said of it, and, where a device drew its picture, how the picture held to the reference.
pub struct Told {
    pub said: String,
    pub held: Option<crate::picture::Held>,
}

#[cfg(test)]
mod tests {
    //! Three batteries over the gallery and what is said like it. A maze is had only by reading and proving it
    //! (`maze/`), so what a proof establishes is held by no test: that a chart carries one patch onto the other, how a
    //! gluing is crossed, and that a chart's way back brings every point home (`Chart::of`). What is held is the
    //! reading itself, both ways: said, a maze is read back, and proved again; and what cannot be is refused. And one
    //! truth no picture shows, since each maze's picture is held only to what it was: two mazes that say one field
    //! look alike.

    use super::*;

    /// Every maze of the gallery, said, is read again as the same maze: its rooms' sentences, its charts and its
    /// numbers with it.
    #[test]
    fn every_maze_said_is_read_back() {
        for maze in gallery() {
            let said = maze.to_string();
            assert_eq!(Maze::parse(&said).as_ref(), Ok(&maze), "{said}");
        }
    }

    /// A gluing goes on through a door: a maze that says a body's gluing once is the maze that says it in every room.
    /// Two siblings: halls of two, three and four rooms, along each axis, with a crate thrown each of four ways from
    /// the first room, or set still astride its first door. Said once, the first room says its hole and is glued to the crate, and each room past a door
    /// has its hole and its gluing found where the maze is read, by the charts one after the other. Said in full,
    /// each room's hole and gluing are written here, by shifting the first room's by hand. They are one maze, the
    /// same atoms, patches and charts in the same order. And a third sibling: the crate's sphere, said within each
    /// room by the room's name, is within the atoms that room is, seen through the chart, as shifted here by hand.
    #[test]
    fn a_gluing_said_once_goes_on_through_the_doors() {
        let axes = ["x", "y", "z"];
        // A sum as a maze says it: a coordinate, and numbers added or taken away, the nothings left out.
        let sum = |axis: &str, terms: &[(i64, &str)]| {
            terms.iter().filter(|(sign, _)| *sign != 0).fold(axis.to_string(), |said, (sign, term)| match *sign > 0 {
                true => format!("{said} + {term}"),
                false => format!("{said} − {term}"),
            })
        };
        // A way: where the crate's middle is at the moment nothing, a number an axis, and how it goes, ±t/n or still.
        type Way = ([&'static str; 3], [(i64, &'static str); 3]);
        let ways: [Way; 5] = [
            // Still, its middle on the first door of a hall along any axis: astride that door, and far from the next.
            (["1", "1", "1"], [(0, ""), (0, ""), (0, "")]),
            (["0", "0", "0"], [(1, "t/2"), (0, ""), (0, "")]),
            (["1/4", "0", "1/8"], [(1, "t/2"), (-1, "t/8"), (0, "")]),
            (["0", "1/3", "0"], [(-1, "t/3"), (1, "t/7"), (1, "t/5")]),
            (["1/8", "1/8", "1/8"], [(0, ""), (1, "t/4"), (-1, "t/9")]),
        ];
        let mut held = 0;
        for (along, rooms, (from, goes)) in each_of(&[0, 1, 2], &[2, 3, 4], &ways) {
            // The crate's middle, taken from a coordinate of the k-th room: each room is two on from the last.
            let off = |k: usize, i: usize| {
                let on = (2 * k).to_string();
                sum(
                    axes[i],
                    &[(i64::from(i == along && k > 0), on.as_str()), (-i64::from(from[i] != "0"), from[i]), (-goes[i].0, goes[i].1)],
                )
            };
            let hole = |k: usize| format!("({})² + ({})² + ({})² ≥ 1/9", off(k, 0), off(k, 1), off(k, 2));
            // What the crate's sphere is within, glued to the k-th room: that room's cube, seen from the crate.
            let back = |k: usize, i: usize| {
                let on = (2 * k).to_string();
                sum(
                    axes[i],
                    &[(-i64::from(i == along && k > 0), on.as_str()), (i64::from(from[i] != "0"), from[i]), (goes[i].0, goes[i].1)],
                )
            };
            // The crate glued to the k-th room, within that room: said by the room's name, or as a sentence by hand.
            let glued = |k: usize, by_name: bool| {
                let within = match by_name {
                    true => format!("r{k}"),
                    false => format!("−1 ≤ {} ≤ 1, −1 ≤ {} ≤ 1, −1 ≤ {} ≤ 1", back(k, 0), back(k, 1), back(k, 2)),
                };
                format!(
                    "glue r{k} {} ~ crate x² + y² + z² ≤ 1/9 within {within} by map ({}, {}, {})",
                    hole(k),
                    off(k, 0),
                    off(k, 1),
                    off(k, 2)
                )
            };
            let cube = "−1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1";
            let by: Vec<&str> = (0..3).map(|i| if i == along { "−2" } else { "0" }).collect();
            let doors: Vec<String> = (1..rooms)
                .map(|k| format!("glue r{} {} ≤ 1 ~ r{k} {} ≥ −1 by shift ({})", k - 1, axes[along], axes[along], by.join(", ")))
                .collect();
            let said = |holes: usize, by_name: bool| {
                let rooms: Vec<String> = (0..rooms)
                    .map(|k| if k < holes { format!("room r{k}: {cube}, {}", hole(k)) } else { format!("room r{k}: {cube}") })
                    .collect();
                let glued: Vec<String> = (0..holes).map(|k| glued(k, by_name)).collect();
                format!(
                    "maze a hall\n{}\nroom crate: x² + y² + z² ≤ 1/9, x² + y² + z² ≥ 1/25\n{}\n{}\neye in r0 at (−3/4, −3/4, −3/4) facing (0, 0, 0)",
                    rooms.join("\n"),
                    doors.join("\n"),
                    glued.join("\n")
                )
            };
            // What says t may come to every door, and goes on through each. A crate that is still goes on through the
            // doors it is astride, and no further.
            let reached = if goes.iter().all(|(sign, _)| *sign == 0) { 2 } else { rooms };
            let [once, full, hand] = [said(1, true), said(reached, true), said(reached, false)]
                .map(|said| Maze::parse(&said).unwrap_or_else(|e| panic!("{e}\n{said}")));
            assert_eq!(once.gluings().len(), rooms - 1 + reached, "{once}");
            assert!(once == full, "said once:\n{once}\nsaid in full:\n{full}");
            // Within a room by its name is within what the room is, seen through the chart: the atoms said by hand.
            assert!(full.rooms() == hand.rooms(), "{full}\n{hand}");
            for (found, said) in full.gluings().iter().zip(hand.gluings()) {
                let bounds = |g: &crate::maze::Gluing| {
                    [g.a(), g.b()].map(|p| (p.room(), p.surface().clone(), p.within().map(|w| w.atoms().unwrap())))
                };
                assert!(
                    bounds(found) == bounds(said) && found.chart() == said.chart() && found.crossing() == said.crossing(),
                    "{full}\n{hand}"
                );
            }
            held += 1;
        }
        assert_eq!(held, 45);
        // Round a ring a gluing comes back to the room it set out from, by another chart. Thrown along the ring, that
        // chart is the first one, later: the maze has a lap, and of one lap's moments the room it is said of has the
        // hole once and the other twice, a lap apart. Thrown aslant, it is no later moment of the first: refused.
        let ring = |hole: &str, off: &str| {
            format!(
                "maze a ring\nroom a: −1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1, {hole}\nroom b: −1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1\n\
                 room crate: x² + y² + z² ≤ 1/9\nglue a x ≤ 1 ~ b x ≥ −1 by shift (−2, 0, 0)\nglue b x ≤ 1 ~ a x ≥ −1 by shift (−2, 0, 0)\n\
                 glue a {hole} ~ crate x² + y² + z² ≤ 1/9 within a by map ({off})\neye in a at (−3/4, −3/4, −3/4) facing (0, 0, 0)"
            )
        };
        let round = Maze::parse(&ring("(x − t/2)² + y² + z² ≥ 1/9", "x − t/2, y, z")).unwrap();
        assert_eq!(round.lap(), Some(crate::number::Fraction::whole(8)));
        assert_eq!(
            (round.rooms()[0].region().atoms().len(), round.rooms()[1].region().atoms().len(), round.gluings().len()),
            (7, 8, 5),
            "{round}"
        );
        let aslant = Maze::parse(&ring("(x − t/2)² + (y − t/8)² + z² ≥ 1/9", "x − t/2, y − t/8, z")).unwrap_err();
        assert!(aslant.contains("a chart that is no later moment of the first"), "{aslant}");
        // Nor does a seam go on through a gluing of two shapes, which is not proved for every moment either: a crate
        // thrown down a tube at the cap it is glued to a ball by, and a ball that is an atom of the tube's sentence.
        let tube = |hole: &str, rest: &str| {
            format!(
                "maze a tube\nroom ball: x² + y² + z² ≤ 4\nroom tube: x² + y² ≤ 1, 3 ≤ z ≤ 6, {hole}\nroom crate: x² + y² + z² ≤ 1/9\n\
                 glue ball x² + y² + z² ≤ 4 within x² + y² ≤ 2, z ≥ 0 about (0, 0, 2) ~ tube z ≥ 3 about (0, 0, 3) by shift (0, 0, 1)\n\
                 {rest}eye in ball at (0, 0, 0) facing (0, 0, 1)"
            )
        };
        let hole = "x² + y² + (z − 5 + t/2)² ≥ 1/9";
        let glued =
            format!("glue tube {hole} ~ crate x² + y² + z² ≤ 1/9 within x² + y² ≤ 1, 3 ≤ z + 5 − t/2 ≤ 6 by map (x, y, z − 5 + t/2)\n");
        assert!(Maze::parse(&tube(hole, &glued)).unwrap_err().contains("a seam does not go on through a gluing of two shapes yet"));
        assert!(Maze::parse(&tube(hole, "")).unwrap_err().contains("a gluing of two shapes is not proved for every moment yet"));
        // The same tube with a crate that is still, and clear of the cap, is a maze.
        let still = "x² + y² + (z − 5)² ≥ 1/9";
        let glued = format!("glue tube {still} ~ crate x² + y² + z² ≤ 1/9 within x² + y² ≤ 1, 3 ≤ z + 5 ≤ 6 by shift (0, 0, −5)\n");
        assert!(Maze::parse(&tube(still, &glued)).is_ok(), "{:?}", Maze::parse(&tube(still, &glued)).err());
    }

    /// Every one of some things with every one of some others, and of some others again.
    fn each_of<'a, A: Copy, B: Copy, C>(a: &'a [A], b: &'a [B], c: &'a [C]) -> impl Iterator<Item = (A, B, &'a C)> {
        a.iter().flat_map(move |&a| b.iter().flat_map(move |&b| c.iter().map(move |c| (a, b, c))))
    }

    /// What cannot be is refused.
    #[test]
    fn what_cannot_be_is_refused() {
        for text in [
            "maze m\nroom a: x ≤ 1\nroom a: x ≥ 0\neye in a at (0, 0, 0) facing (1, 0, 0)",
            "maze m\nroom a: x ≤ 1\neye in b at (0, 0, 0) facing (1, 0, 0)",
            "maze m\nroom a: x ≤ 1\neye in a at (2, 0, 0) facing (1, 0, 0)",
            "maze m\nroom a: x ≤ 1\neye in a at (0, 0, 0) facing (0, 0, 0)",
            "room a: x ≤ 1\neye in a at (0, 0, 0) facing (1, 0, 0)",
            "maze m\nroom a: −1 ≤ z ≤ 1\nglue a z ≤ 1 ~ a z ≥ −1 by map (x + y, x + y, z − 2)\neye in a at (0, 0, 0) facing (1, 0, 0)",
        ] {
            assert!(Maze::parse(text).is_err(), "{text}");
        }
        // A cap whose bounding atom is neither a plane nor a conic about its centre has no gauge: how far it is from
        // Euler's identity, run everywhere on the plane touching the ball there, is not nothing (−x, for a conic).
        let cap = |within: &str| {
            format!(
                "maze m\nroom ball: x² + y² + z² ≤ 4\nroom tube: x² + y² ≤ 1, 3 ≤ z ≤ 9\nglue ball x² + y² + z² ≤ 4 within {within}, \
                 z ≥ 0 about (0, 0, 2) ~ tube z ≥ 3 about (0, 0, 3) by shift (0, 0, 1)\neye in tube at (1/2, 0, 8) facing (0, 0, 3)"
            )
        };
        // A room said with `or` is where any of its alternatives holds: its eye is in one of them, exactly; and it is
        // not glued, nor its light bent, yet, each refused saying so.
        let peanut = |rest: &str| format!("maze m\nroom p: (x + 3/4)² + y² + z² ≤ 1 or (x − 3/4)² + y² + z² ≤ 1\n{rest}");
        let read = Maze::parse(&peanut("eye in p at (5/4, 0, 0) facing (0, 0, 0)")).unwrap();
        assert_eq!(Maze::parse(&read.to_string()).as_ref(), Ok(&read));
        let refused = |rest: &str| Maze::parse(&peanut(rest)).unwrap_err().to_string();
        assert!(refused("eye in p at (0, 1, 0) facing (0, 0, 0)").contains("it is in none of the room's alternatives"));
        let eye = "eye in p at (0, 0, 0) facing (1, 0, 0)";
        let glued = refused(&format!("glue p (x + 3/4)² + y² + z² ≤ 1 ~ p (x − 3/4)² + y² + z² ≤ 1 by shift (3/2, 0, 0)\n{eye}"));
        assert!(glued.contains("is said with `or`, and a patch of such a room says what it is within"), "{glued}");
        // A patch of such a room, said within a cone from the middle of one ball, is glued where it is of the room's
        // edge: the ball's top is; the cap that looks into the other ball is not, and is refused. Off a plane, a
        // cone's patch says its centre, and on the cone's axis.
        let capped = |to: &str, about: &str| {
            let cube = "room cube: −1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1";
            let cap = format!("p (x − 3/4)² + y² + z² ≤ 1 within cone from (3/4, 0, 0) to {to} at cos² 9/10{about}");
            Maze::parse(&peanut(&format!("{cube}\nglue {cap} ~ cube z ≥ −1 about (0, 0, −1) by shift (−3/4, 0, −2)\n{eye}")))
        };
        assert!(capped("(3/4, 0, 1)", " about (3/4, 0, 1)").is_ok());
        let inward = capped("(−1/4, 0, 0)", " about (−1/4, 0, 0)").unwrap_err().to_string();
        assert!(inward.contains("is not proved to be of its room's edge"), "{inward}");
        let unsaid = capped("(3/4, 0, 1)", "").unwrap_err().to_string();
        assert!(unsaid.contains("is said about its centre"), "{unsaid}");
        let aside = capped("(3/4, 0, 1)", " about (3/4, 1, 0)").unwrap_err().to_string();
        assert!(aside.contains("is not on the axis of its cone, from (0.75, 0, 0) to (0.75, 0, 1)"), "{aside}");
        assert!(refused(&format!("hamiltonian p: bump 3\n{eye}")).contains("light is not bent in such a room yet"));
        assert!(Maze::parse(&cap("x² + y² ≤ 2")).is_ok());
        let refused = Maze::parse(&cap("x² + y² + x ≤ 2")).unwrap_err();
        assert!(refused.to_string().contains("misses Euler's identity by x² + y² as a plane and by −x as a conic"), "{refused}");
    }

    /// A moment's slice is the maze said still there. Every maze of the gallery that says t, in a room's sentence, a
    /// patch or a chart, walked at a moment, comes to the colours of the maze said with that moment put in for t
    /// wherever it says it: a maze that says no t, read, proved and walked as every still maze is. Two ways to one
    /// picture: the moment a number of the run, and the moment said. And to one place, of an eye moved through them.
    /// A maze with a lap is said at the moment modulo its lap, and so said it says nothing of going round: where the
    /// crate is astride a door it goes on through it there, still, by the rule every maze is read by.
    #[test]
    fn a_moments_slice_is_the_maze_said_still_there() {
        // A maze as it is said, the moment put in for each t that is a coordinate: one no letter of a word is beside.
        let at_moment = |said: &str, moment: crate::number::Fraction| -> String {
            let letters: Vec<char> = said.chars().collect();
            let coordinate = |c: char| matches!(c, 'x' | 'y' | 'z');
            let mut put = String::new();
            for (k, &c) in letters.iter().enumerate() {
                let before = k.checked_sub(1).map(|j| letters[j]);
                let word =
                    before.is_some_and(|b| b.is_alphabetic() && !coordinate(b)) || letters.get(k + 1).is_some_and(|a| a.is_alphabetic());
                match c == 't' && !word {
                    true => put += &format!("({moment})"),
                    false => put.push(c),
                }
            }
            put
        };
        let (mut walked, mut through, mut rode) = (0, 0, 0);
        for maze in gallery().iter().filter(|maze| Space::of(maze).moves()) {
            let (pose, eye) = (Pose::of(maze.eye()), Pose::of(maze.eye()).seen(1.0));
            let (_, moving) = woven(&Space::of(maze), "leap").unwrap();
            let moving = moving.whole().unwrap();
            let mover = crate::walk::Mover::of(&Space::of(maze));
            // The rooms come to only through a chart that says t: an eye that ends in one went through such a chart.
            let space = Space::of(maze);
            let into = |room: usize| space.doors().iter().filter(move |door| door.to() == room);
            let by_time: Vec<bool> =
                (0..space.rooms().len()).map(|room| into(room).count() > 0 && into(room).all(|door| door.chart().moves())).collect();
            for moment in ["0", "1/2", "2", "7/2", "5", "6"].map(|said| crate::atom::constant(said).unwrap()) {
                // Of a maze with a lap the moment said is the moment modulo it, from half a lap before nothing to half
                // a lap after, reckoned here exactly; the walk is given the moment as it is, and takes it so itself.
                let within = |lap: crate::number::Fraction| {
                    let half = crate::atom::constant("1/2").unwrap();
                    let laps = moment.over(lap).and_then(|laps| laps.plus(half)).unwrap().floor();
                    moment.minus(lap.times(laps).unwrap()).unwrap()
                };
                let said = at_moment(&maze.to_string(), maze.lap().map_or(moment, within));
                let still = Maze::parse(&said).unwrap_or_else(|e| panic!("{}, at {moment}: {e}\n{said}", maze.name()));
                assert!(!Space::of(&still).moves(), "{}, said at {moment}, says t still", maze.name());
                // The eye moved, as the window moves it (`walk::Mover`): 4,096 ways spread over the sphere, a quarter
                // to three long, so that some go through a door or two and some stop past one, come to the same
                // room, place and heading in both.
                let stilled = crate::walk::Mover::of(&Space::of(&still));
                for k in 0..4096 {
                    let (high, turn, long) =
                        (1.0 - (k as f32 + 0.5) / 2048.0, k as f32 * 2.399_963, 0.25 + 2.75 * (k as f32 * 0.618_034).fract());
                    let flat = (1.0 - high * high).sqrt();
                    let way = [flat * turn.cos(), flat * turn.sin(), high].map(|w| w * long);
                    let [a, b] = [(&mover, moment.to_f32()), (&stilled, 0.0)].map(|(mover, moment)| {
                        let mut carried = [pose.forward];
                        let (room, at, went) = mover.moved(pose.room, pose.at, way, 0.05, &mut carried, moment);
                        (room, [at, carried[0]].concat(), went)
                    });
                    let apart = a.1.iter().zip(&b.1).map(|(a, b)| (a - b).abs()).fold((a.2 - b.2).abs(), f32::max);
                    assert!(
                        a.0 == b.0 && apart < 1e-4,
                        "{} at the moment {moment}, moved {way:?}: {a:?} then, {b:?} said still",
                        maze.name()
                    );
                    through += usize::from(a.0 != pose.room);
                    rode += usize::from(by_time[a.0]);
                }
                let (_, still) = woven(&Space::of(&still), "leap").unwrap();
                let [then, there] = [seen_from(&eye, &[moment.to_f32()]).then(&moving), seen_from(&eye, &[]).then(&still.whole().unwrap())]
                    .map(Result::unwrap);
                for k in 0..1024 {
                    let point = [((k % 32) as f32 + 0.5) / 32.0, ((k / 32) as f32 + 0.5) / 32.0];
                    let [a, b] = [&then, &there].map(|walk| walk.run(&mut crate::represent::Float32, &point));
                    let apart = (0..3).map(|c| (a[c] - b[c]).abs()).fold(0.0, f32::max);
                    assert!(
                        apart < 1.0 / 255.0,
                        "{} at the moment {moment}, at {point:?}: {a:?} walked then, {b:?} said still",
                        maze.name()
                    );
                }
                walked += 1;
            }
        }
        assert!(walked >= 18, "the test saw too little: {walked} walks of a maze that says t");
        assert!(
            through >= 1000 && rode >= 20,
            "the test saw too little: {through} eyes moved through a door, {rode} of them by a chart that says t"
        );
    }

    /// The choice of potential changes nothing that is seen (as the legacy held it, `references/wildbang-legacy/src/law.rs:587-614`,
    /// held here of the walk itself): the monopole walked in Dirac's one choice and in Wu and Yang's two gives the
    /// same colours where the rays keep clear of the string, the picture's upper part. No picture of the gate shows
    /// it: each maze's is held to what it was, and neither to the other.
    #[test]
    fn the_monopole_looks_the_same_in_either_choice() {
        let walked = |name: &str| {
            let maze = named(name).unwrap();
            let (_, arrows) = woven(&Space::of(&maze), "leap").unwrap();
            seen_from(&Pose::of(maze.eye()).seen(1.0), &arrows.still).then(&arrows.whole().unwrap()).unwrap()
        };
        let dirac = walked("Dirac's monopole, one choice of potential");
        let halves = walked("the monopole in Wu and Yang's two choices");
        for point in [[0.5, 0.08], [0.2, 0.15], [0.85, 0.1], [0.1, 0.4], [0.35, 0.25]] {
            let [a, b] = [&dirac, &halves].map(|walk| walk.run(&mut crate::represent::Float32, &point));
            let apart = (0..3).map(|k| (a[k] - b[k]).abs()).fold(0.0, f32::max);
            assert!(apart < 2.0 / 255.0, "at {point:?}: Dirac's {a:?}, Wu and Yang's {b:?}");
        }
    }
}

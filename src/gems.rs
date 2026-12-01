//! Gems: what a search of a chip's knobs found for a walk on this machine, kept so it is not searched again.
//!
//! A device's knobs (`device::Tuning`) are a small space: each knob a few levels. A search goes through it in a fixed
//! order, so that `take n` of it is a fair sample at any n and the whole of it is every point once (`enumerated`):
//! a Morton curve over the knobs (the bits of a count dealt out to them in turn), each knob's levels read in van der
//! Corput's order (its bits reversed, so its extremes come first); a seed turns each knob's levels round, the same
//! net shifted. A point is a kernel made with that tuning, timed on the walk, and held to the default's bits: no
//! knob may change a bit. The best few are timed again, since a time taken twice differs by a few percent.
//!
//! What is found is kept as a gem, `BAG/GEMS/<key>.gem`: the key a hash (FNV-1a, which does not change with the
//! compiler) of what the chip is given (the walk's looped arrow, the eye written in), the device, the machine (its
//! CPU or card, by name), the threads it may run on, and the knob space; so a gem is found again exactly where the
//! search would be the same, and is searched again where anything it depends on has moved. A walk's picture and
//! race take their gem's tuning where there is one, and say so; `--tune` says otherwise.

use std::fmt::Write as _;

use crate::arrow::Arrow;
use crate::device::{Device, Kernel, Tuning};

/// Where gems are kept.
const GEMS: &str = "BAG/GEMS";

/// The points of a space of knobs of so many levels each, as a search takes them: every point once.
pub fn enumerated(levels: &[usize], seed: u64) -> Vec<Vec<usize>> {
    let bits: Vec<u32> = levels.iter().map(|&n| (n.max(2) - 1).ilog2() + 1).collect();
    let total: u32 = bits.iter().sum();
    let mut points = Vec::new();
    for code in 0u64..(1u64 << total) {
        let (mut got, mut dealt, mut c) = (vec![0usize; levels.len()], vec![0u32; levels.len()], code);
        while dealt.iter().zip(&bits).any(|(d, b)| d < b) {
            for j in 0..levels.len() {
                if dealt[j] < bits[j] {
                    got[j] |= ((c & 1) as usize) << dealt[j];
                    c >>= 1;
                    dealt[j] += 1;
                }
            }
        }
        // Each knob's bits reversed: its levels in van der Corput's order.
        let reversed: Vec<usize> = got.iter().zip(&bits).map(|(&g, &b)| g.reverse_bits() >> (usize::BITS - b)).collect();
        if reversed.iter().zip(levels).all(|(&r, &n)| r < n) {
            points.push(
                reversed.iter().zip(levels).enumerate().map(|(j, (&r, &n))| (r + (seed.rotate_right(8 * j as u32) as usize)) % n).collect(),
            );
        }
    }
    points
}

/// FNV-1a, 64 bits: a hash that is the same on every build.
pub fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// The machine a device is, by name: the CPU's model, or the card's.
fn machine(device: Device) -> String {
    match device {
        Device::Ryzen5800x => std::fs::read_to_string("/proc/cpuinfo")
            .unwrap_or_default()
            .lines()
            .find_map(|l| l.strip_prefix("model name").map(|r| r.trim_start_matches([' ', '\t', ':']).to_string()))
            .unwrap_or_else(|| "a CPU".into()),
        Device::Rtx3080 => crate::device::rtx_3080::card().map_or("a card".into(), |card| card.named.clone()),
    }
}

/// A kernel made with a tuning, run on a picture 256 a side, its points in the order the tuning lays them: the best
/// of so many runs' kernel time, in ns a point, and what it gave the last time, put back row by row.
fn timed(device: Device, arrow: &Arrow, tuning: Tuning, threads: usize, runs: usize) -> Result<(f64, Vec<Vec<f32>>), String> {
    let mut kernel = Kernel::tuned(device, arrow, tuning)?;
    kernel.allow(threads, threads);
    let (xs, ys, pixels) = crate::picture::points(256, tuning.tiles);
    let given = [xs, ys];
    let mut gave = kernel.run(&given)?;
    // The card is woken first. Left idle it runs at a tenth of its clock (`nvidia-smi`: P8, 210 MHz of 2100), and a
    // run of a few tens of microseconds does not wake it: the same kernel was timed at 0.7 ns a point in a search
    // begun as the card was opened, and at 5 where the card had waited while the 5800's gems were mined; woken, it
    // came to its speed over about a second (2.1, 1.5, 1.1, 0.7 ns at four points timed in turn). A window draws
    // without pause and keeps it awake, so it is timed awake: run for a fifth of a second at least, and on until
    // thirty runs in a row are no faster than the fastest so far, or three seconds have gone.
    if device == Device::Rtx3080 {
        let woken = std::time::Instant::now();
        let (mut fastest, mut since) = (f64::MAX, 0);
        while woken.elapsed() < std::time::Duration::from_millis(200) || (since < 30 && woken.elapsed() < std::time::Duration::from_secs(3))
        {
            gave = kernel.run(&given)?;
            let took = kernel.spent().kernel.as_secs_f64();
            match took < fastest * 0.99 {
                true => (fastest, since) = (took, 0),
                false => since += 1,
            }
        }
    }
    let mut best = f64::MAX;
    for _ in 0..runs {
        gave = kernel.run(&given)?;
        best = best.min(kernel.spent().kernel.as_secs_f64() * 1e9 / given[0].len() as f64);
    }
    Ok((best, crate::picture::in_place(&gave, &pixels)))
}

/// Whether two runs gave the same bits, a NaN as any NaN.
fn same(a: &[Vec<f32>], b: &[Vec<f32>]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(a, b)| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())))
}

/// A gem's key: what it depends on, hashed: the walk's arrow as the chip is given it, the device, the machine and the
/// threads. Not the knobs: a gem says which it searched, and a knob it never tried is at its default there.
fn key(device: Device, arrow: &Arrow, threads: usize) -> String {
    format!("{:016x}", fnv(&format!("{arrow}\n{device:?}\n{}\n{threads}", machine(device))))
}

/// A gem as it is kept: what it is of (the walk by name and as said, the device, its threads, the machine), the seed
/// its fair order is turned by, every point tried with its time and whether it gave the default's bits, the best and
/// the default timed again, and a line for each search that made it.
pub struct Gem {
    pub key: String,
    pub walk: String,
    pub device: Device,
    pub threads: usize,
    pub machine: String,
    pub seed: u64,
    pub tried: Vec<(Tuning, f64, bool)>,
    pub best: Tuning,
    pub best_ns: f64,
    pub default_ns: f64,
    pub sessions: Vec<String>,
}

impl Gem {
    /// A gem read from what is kept of it; none where it is not one.
    pub fn read(text: &str) -> Option<Gem> {
        let field = |name: &str| text.lines().find_map(|l| l.strip_prefix(name).map(str::trim));
        let (device, threads) = field("device")?.split_once(", ")?;
        let device = *Device::ALL.iter().find(|d| format!("{d:?}") == device)?;
        let threads = threads.strip_suffix(" threads")?.parse().ok()?;
        let seed = field("searched")?.split_once("from seed ")?.1.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
        let ns = field("ns")?;
        let best_ns = ns.split_whitespace().next()?.parse().ok()?;
        let default_ns = ns.split_once("the default ")?.1.split_whitespace().nth(1)?.trim_end_matches(':').parse().ok()?;
        let tried = text
            .lines()
            .skip_while(|l| *l != "tried")
            .skip(1)
            .filter_map(|l| {
                let mut words = l.split_whitespace();
                let tuning = Tuning::read(words.next()?).ok()?;
                Some((tuning, words.next()?.parse().ok()?, !l.contains("OTHER BITS")))
            })
            .collect();
        Some(Gem {
            key: field("gem")?.to_string(),
            walk: field("walk")?.to_string(),
            device,
            threads,
            machine: field("machine")?.to_string(),
            seed,
            tried,
            best: Tuning::read(field("best")?).ok()?,
            best_ns,
            default_ns,
            sessions: text.lines().filter_map(|l| l.strip_prefix("session").map(|s| s.trim().to_string())).collect(),
        })
    }

    /// The walk it is of, by name: its maze and its weave, as `--maze` and `--weave` name them.
    pub fn named(&self) -> Option<(&str, &str)> {
        self.walk.split_once(" = ").map_or(self.walk.as_str(), |(named, _)| named).rsplit_once(" by ")
    }

    /// How many points of its device's knob space it has tried, and how many there are.
    pub fn searched(&self) -> (usize, usize) {
        let space = space(self.device, self.seed);
        (space.iter().filter(|t| self.tried.iter().any(|(tried, _, _)| tried == *t)).count(), space.len())
    }

    /// As it is kept.
    fn said(&self) -> String {
        let device = self.device;
        let (searched, of) = self.searched();
        let mut gem = String::new();
        let _ = writeln!(gem, "gem        {}", self.key);
        let _ = writeln!(gem, "walk       {}", self.walk);
        let _ = writeln!(gem, "device     {device:?}, {} threads", self.threads);
        let _ = writeln!(gem, "machine    {}", self.machine);
        let knobs = Tuning::knobs(device);
        let _ = writeln!(gem, "knobs      {}", knobs.iter().map(|k| format!("{} {:?}", k.name, k.levels)).collect::<Vec<_>>().join("; "));
        let _ = writeln!(gem, "searched   {searched} of {of} points, from seed {}, each held to the default's bits", self.seed);
        let _ = writeln!(gem, "best       {}", self.best.said(device));
        let _ = writeln!(
            gem,
            "ns         {:.1} a point; the default {} {:.1}: {:.2} times as fast",
            self.best_ns,
            Tuning::DEFAULT.said(device),
            self.default_ns,
            self.default_ns / self.best_ns
        );
        for session in &self.sessions {
            let _ = writeln!(gem, "session    {session}");
        }
        let _ = writeln!(gem, "tried");
        for (tuning, ns, same) in &self.tried {
            let _ = writeln!(gem, "  {:<36} {ns:>10.1} ns{}", tuning.said(device), if *same { "" } else { "  OTHER BITS: not kept" });
        }
        gem
    }
}

/// Every gem kept, read, with the file it is kept in.
pub fn kept() -> Vec<(String, Gem)> {
    let Ok(dir) = std::fs::read_dir(GEMS) else { return Vec::new() };
    let mut gems: Vec<(String, Gem)> = dir
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "gem"))
        .filter_map(|path| Some((path.display().to_string(), Gem::read(&std::fs::read_to_string(&path).ok()?)?)))
        .collect();
    gems.sort_by(|a, b| (&a.1.walk, format!("{:?}", a.1.device)).cmp(&(&b.1.walk, format!("{:?}", b.1.device))));
    gems
}

/// What a gem is, today: current (of the walk's arrow as it is), stale (the walk's arrow moved since), gone (no walk
/// is named so), or of another machine.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    Current,
    Stale,
    Gone,
    Elsewhere,
}

impl Standing {
    /// A gem's standing, the walk's arrow as a chip is given it today found by its name (or not).
    pub fn of(gem: &Gem, arrow: Option<&Arrow>) -> Standing {
        match arrow {
            _ if gem.machine != machine(gem.device) => Standing::Elsewhere,
            None => Standing::Gone,
            Some(arrow) if key(gem.device, arrow, gem.threads) == gem.key => Standing::Current,
            Some(_) => Standing::Stale,
        }
    }

    pub fn said(self) -> &'static str {
        match self {
            Standing::Current => "current",
            Standing::Stale => "stale",
            Standing::Gone => "gone",
            Standing::Elsewhere => "elsewhere",
        }
    }
}

/// The gem for a walk's arrow on a device, if one was found: its tuning, and its key.
pub fn found(device: Device, arrow: &Arrow, threads: usize) -> Option<(Tuning, String)> {
    let key = key(device, arrow, threads);
    let gem = Gem::read(&std::fs::read_to_string(format!("{GEMS}/{key}.gem")).ok()?)?;
    Some((gem.best, key))
}

/// A device's knob space, in the fair order from a seed (`enumerated`).
fn space(device: Device, seed: u64) -> Vec<Tuning> {
    let levels: Vec<usize> = Tuning::knobs(device).iter().map(|k| k.levels.len()).collect();
    enumerated(&levels, seed).iter().map(|point| Tuning::at(device, point)).collect()
}

/// A point and its neighbourhood: it, and each knob moved alone to each of its other levels, the rest as it is.
fn neighbourhood(device: Device, centre: Tuning) -> Vec<Tuning> {
    let mut near = vec![centre];
    for knob in Tuning::knobs(device) {
        for &level in knob.levels.iter().filter(|&&l| l != centre.get(knob.name)) {
            let mut moved = centre;
            moved.set(knob.name, level);
            near.push(moved);
        }
    }
    near
}

/// How far a search goes: through every point left, so many points, or so long.
#[derive(Clone, Copy)]
pub enum Bound {
    All,
    Points(usize),
    For(std::time::Duration),
}

/// What a search did: the gem as it is now, where it is kept, how many points it timed, and how long it took.
pub struct Mined {
    pub gem: Gem,
    pub path: String,
    pub timed: usize,
    pub took: std::time::Duration,
}

/// Today's date, as the census writes it: from the clock, by the proleptic Gregorian calendar (Hinnant's days from
/// civil, run backwards).
fn today() -> String {
    let days = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64 + 719_468;
    let (era, of_era) = (days.div_euclid(146_097), days.rem_euclid(146_097));
    let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 { shifted + 3 } else { shifted - 9 };
    let year = year_of_era + era * 400 + (month <= 2) as i64;
    format!("{year}-{month:02}-{day:02}")
}

/// A search of a device's knobs for a walk (`arrow`, what the chip is given; `said`, the walk by name and as said),
/// as far as `bound` goes: its gem continued where there is one, and else begun, from a stale gem of the same walk
/// where there is one (its best is where the search begins; its times, of another arrow, are not kept), unless
/// `fresh`. Points are timed in this order, each once: the neighbourhood of the best (each knob moved alone, so a
/// new knob is tried at the old best, and two knobs that pull together are seen), then the knob space in its fair
/// order from the seed. Each point is timed, best of 3, and held to the default's bits; the best 3 kept and the
/// default are timed again, best of 7, and the best of those, the default among them, is the gem's. A stale gem the
/// new one comes after is removed.
pub fn search(
    device: Device, written: [&Arrow; 2], said: &str, threads: usize, bound: Bound, seed: u64, fresh: bool,
) -> Result<Mined, String> {
    let [arrow, under_rooms] = written;
    crate::device::start(device)?;
    // The walk as a tuning asks it written (`Tuning::rooms`): the gem is keyed by `arrow`, its step asking every door;
    // `under_rooms` is the same walk asking a room's doors under the room, the same bits.
    let timed = |tuning: Tuning, runs: usize| timed(device, if tuning.rooms { under_rooms } else { arrow }, tuning, threads, runs);
    let begun = std::time::Instant::now();
    let key = key(device, arrow, threads);
    let path = format!("{GEMS}/{key}.gem");
    let named = |walk: &str| walk.split_once(" = ").map_or(walk.to_string(), |(named, _)| named.to_string());
    let kin =
        |gem: &Gem| named(&gem.walk) == named(said) && gem.device == device && gem.threads == threads && gem.machine == machine(device);
    let had = if fresh { None } else { std::fs::read_to_string(&path).ok().and_then(|text| Gem::read(&text)) };
    let stale: Vec<(String, Gem)> = kept().into_iter().filter(|(_, gem)| gem.key != key && kin(gem)).collect();
    let prior = match (&had, fresh) {
        (None, false) => stale.first().map(|(_, gem)| gem),
        _ => None,
    };
    let seed = had.as_ref().map_or(seed, |gem| gem.seed);
    let centre = had.as_ref().or(prior).map_or(Tuning::DEFAULT, |gem| gem.best);
    let mut tried: Vec<(Tuning, f64, bool)> = had.as_ref().map_or(Vec::new(), |gem| gem.tried.clone());
    let mut order: Vec<Tuning> = neighbourhood(device, centre);
    order.extend(space(device, seed));
    let (_, truth) = timed(Tuning::DEFAULT, 1)?;
    let mut timed_now = 0;
    for tuning in order {
        let enough = match bound {
            Bound::All => false,
            Bound::Points(n) => timed_now >= n,
            Bound::For(budget) => begun.elapsed() >= budget,
        };
        if enough {
            break;
        }
        if tried.iter().any(|(t, _, _)| *t == tuning) {
            continue;
        }
        let (ns, gave) = timed(tuning, 3)?;
        tried.push((tuning, ns, same(&gave, &truth)));
        timed_now += 1;
    }
    if timed_now == 0
        && let Some(gem) = had
    {
        return Ok(Mined { gem, path, timed: 0, took: begun.elapsed() });
    }
    let mut kept_points: Vec<&(Tuning, f64, bool)> = tried.iter().filter(|t| t.2).collect();
    kept_points.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut finals: Vec<(Tuning, f64)> = Vec::new();
    for &(tuning, _, _) in kept_points.iter().take(3).copied() {
        finals.push((tuning, timed(tuning, 7)?.0));
    }
    let default_ns = timed(Tuning::DEFAULT, 7)?.0;
    // The default is a finalist too: a point that only beat it by the noise of a first timing does not displace it.
    finals.push((Tuning::DEFAULT, default_ns));
    let (best, best_ns) = finals.iter().copied().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((Tuning::DEFAULT, default_ns));
    let took = begun.elapsed();
    let mut sessions = had.as_ref().map_or(Vec::new(), |gem| gem.sessions.clone());
    let from = prior.map_or(String::new(), |gem| format!(", from the best of {} (stale)", gem.key));
    sessions.push(format!("{}: {timed_now} points, {:.0} s{from}", today(), took.as_secs_f64()));
    let gem = Gem {
        key: key.clone(),
        walk: said.to_string(),
        device,
        threads,
        machine: machine(device),
        seed,
        tried,
        best,
        best_ns,
        default_ns,
        sessions,
    };
    std::fs::create_dir_all(GEMS).map_err(|e| format!("{GEMS}: {e}"))?;
    std::fs::write(&path, gem.said()).map_err(|e| format!("{path}: {e}"))?;
    for (old, _) in &stale {
        std::fs::remove_file(old).map_err(|e| format!("{old}: {e}"))?;
    }
    Ok(Mined { gem, path, timed: timed_now, took })
}

/// A search told: the gem as kept, and where.
pub fn told(mined: &Mined) -> String {
    format!("{}kept as {}\n", mined.gem.said(), mined.path)
}

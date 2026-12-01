//! A run, and what is said of it: a kernel run on its device, each lane held to the reference, and the report.

use crate::arrow::Arrow;
use crate::device::{Kernel, Table};
use crate::number::Fraction;
use crate::picture::ms;
use crate::represent::{Exact, Float32, Unkept};
use std::time::{Duration, Instant};

/// A device's table, with what a run has seen of its saturation.
pub struct Usage {
    pub table: Table,
    /// The sum of saturated over the ticks, for the average.
    pub sum: f64,
    /// The most saturated any tick was.
    pub max: f32,
}

/// What a run leaves behind.
pub struct Run {
    pub ticks: u32,
    pub elapsed: Duration,
    pub usage: [Usage; 2],
    /// What the last tick gave: for each value, its lanes.
    pub gave: Vec<Vec<f32>>,
}

/// Run a kernel once a tick on the same lanes of each input, for so many ticks, marking each tick what it uses
/// of its device.
pub fn run(kernel: &mut Kernel, inputs: &[Vec<f32>], ticks: u32, tables: [Table; 2]) -> Result<Run, String> {
    let mut usage = tables.map(|table| Usage { table, sum: 0.0, max: 0.0 });
    let uses = kernel.uses();
    let mut gave = Vec::new();
    let started = Instant::now();
    for _ in 0..ticks {
        gave = kernel.run(inputs)?;
        for u in &mut usage {
            u.table.poll(&uses);
            let saturated = u.table.saturated();
            u.sum += saturated as f64;
            u.max = u.max.max(saturated);
        }
    }
    Ok(Run { ticks, elapsed: started.elapsed(), usage, gave })
}

/// What one of the values a run gave came to: the value, how it stands to the reference, what it is in truth
/// and how far the chip was from that, and when it is ready. And whether it stands by the reference.
pub fn outcome(
    arrow: &Arrow, j: usize, said: &[Fraction], lanes: &[f32], ready: Option<u32>, holding: crate::device::Holding,
) -> (String, Result<(), String>) {
    let mut text = String::new();
    let same = lanes.iter().all(|lane| Some(lane) == lanes.first());
    text += &match lanes.first() {
        Some(value) if same => format!("value      {value}, in each of {} lanes\n", lanes.len()),
        _ => format!("value      the lanes differ: {lanes:?}\n"),
    };
    let point: Vec<f32> = said.iter().map(|x| x.to_f32()).collect();
    let allowed = holding.allowed(arrow, &point)[j];
    let held = held_to_reference(&allowed, arrow.run(&mut Float32, &point)[j], lanes);
    text += &match &held {
        Ok(agrees) => format!("reference  {agrees}\n"),
        Err(differs) => format!("reference  DIFFERS: {differs}\n"),
    };
    text += &truth_of(arrow, j, said, lanes);
    if let Some(cycles) = ready {
        text += &format!("ready      after {cycles} cycles, by the longest chain of its operations' latencies\n");
    }
    (text, held.map(|_| ()))
}

/// Hold what a run gave to the reference: for the inputs every lane was given, every lane must be what its device
/// is allowed to give there (`crate::device::Holding::allowed`). What to say of it where they agree, and where they do
/// not.
pub fn held_to_reference(allowed: &crate::device::Allowed, reference: f32, lanes: &[f32]) -> Result<String, String> {
    let same = |a: f32| a.to_bits() == reference.to_bits() || (a.is_nan() && reference.is_nan());
    if lanes.iter().all(|&lane| same(lane)) {
        return Ok(format!("{reference}: every lane agrees, bit for bit"));
    }
    match lanes.iter().position(|&lane| !allowed.admits(lane)) {
        None => {
            let farthest = lanes.iter().map(|&lane| crate::device::f32s_apart(reference, lane)).max().unwrap_or(0);
            Ok(format!(
                "{reference}: every lane is an answer its device could give, held as it is: the farthest {} from it",
                crate::device::f32s(farthest)
            ))
        }
        Some(at) => Err(format!(
            "lane {at} gave {:e} ({:#010x}), and the reference gives {reference:e} ({:#010x})",
            lanes[at],
            lanes[at].to_bits(),
            reference.to_bits()
        )),
    }
}

/// What one of an arrow's values comes to in truth for the inputs that were said, how far the chip's answer is
/// from it, and how that distance divides: what was lost when the numbers were lowered to f32, before any
/// arithmetic, and what the arithmetic added.
pub fn truth_of(arrow: &Arrow, j: usize, said: &[Fraction], lanes: &[f32]) -> String {
    let inputs = |as_given: bool| -> Vec<Result<Fraction, Unkept>> {
        said.iter().map(|&x| if as_given { Fraction::of_f32(x.to_f32()).ok_or(Unkept::TooLarge) } else { Ok(x) }).collect()
    };
    let exactly = |as_given: bool| arrow.run(&mut Exact { as_given }, &inputs(as_given))[j];
    let (truth, given) = match (exactly(false), exactly(true)) {
        (Ok(truth), Ok(given)) => (truth, given),
        (Err(why), _) | (_, Err(why)) => return format!("true       not kept exactly here: {why}\n"),
    };
    let Some(gave) = lanes.first().and_then(|&lane| Fraction::of_f32(lane)) else {
        return "true       not held to the truth here: what the lane gave is no fraction\n".into();
    };
    let amount = |x: Option<Fraction>| match x {
        Some(x) if x.is_zero() => "nothing".to_string(),
        Some(x) => format!("{:.4e}", x.about()),
        None => "an amount not kept".to_string(),
    };
    let shown = truth.to_string();
    let about = match shown.len() {
        0..=12 => String::new(),
        _ => format!(" (about {:.6e})", truth.about()),
    };
    format!(
        "true       {shown}{about}\nerror      {}: {} in the numbers as f32 holds them, {} from the arithmetic\n",
        amount(gave.minus(truth)),
        amount(given.minus(truth)),
        amount(gave.minus(given)),
    )
}

/// How long each step before the run took.
pub struct Times {
    pub parsing: Duration,
    /// Bringing the device up: the card's driver and context. Nothing, for the CPU.
    pub starting: Duration,
    /// Making the kernel and, on the card, loading it.
    pub compiling: Duration,
}

/// What a run saw of each device, what became of each value it gave, and how long each step took.
pub fn report(times: &Times, ran: &Run, outcomes: &str) -> String {
    let ticks = ran.ticks.max(1) as f64;
    let mut text = String::new();
    for u in &ran.usage {
        text += &format!(
            "{:<34} {:>3} capabilities   saturated {:.0}% on average, {:.0}% at most   exercised {:.0}%\n",
            u.table.device.name(),
            u.table.count(),
            u.sum / ticks,
            u.max,
            u.table.exercised()
        );
    }
    for u in &ran.usage {
        for row in u.table.rows.iter().filter(|row| row.limit.is_some()) {
            let c = &row.capability;
            text += &format!("  allowed: {} {} of {}\n", c.name, u.table.allowed(c), u.table.total(c));
        }
    }
    text += outcomes;
    text += &format!("\nparse    {:>10.6} ms\n", ms(times.parsing));
    text += &format!("start    {:>10.6} ms\n", ms(times.starting));
    text += &format!("compile  {:>10.6} ms\n", ms(times.compiling));
    text += &format!("a tick   {:>10.6} ms, on average over {} ticks\n", ms(ran.elapsed) / ticks, ran.ticks);
    text += &format!("the run  {:>10.6} ms\n", ms(ran.elapsed));
    text
}

/// A device's capabilities, nested as they are within one another.
pub fn inventory(table: &Table) -> String {
    let mut text = format!("{}: {} capabilities\n", table.device.name(), table.count());
    text += &format!("  {:<28} {:>12} {:>12} {:>12}  {:<5} {:<19} what\n", "", "in one", "in all", "allowed", "", "kind");
    for row in &table.rows {
        let c = &row.capability;
        let name = format!("{}{}", "  ".repeat(table.depth(c)), c.name);
        text += &format!(
            "  {:<28} {:>12} {:>12} {:>12}  {:<5} {:<19} {}\n",
            name,
            c.units,
            table.total(c),
            table.allowed(c),
            format!("{:?}", c.kind.division()).to_lowercase(),
            c.kind.to_string(),
            c.description
        );
    }
    text
}

//! A program run: parsed, lowered, searched for a cheaper form where asked, cut by what is known of its inputs,
//! compiled for a chip, run, and held to the reference; and what each step came to, said.

use std::time::{Duration, Instant};

use crate::args::{Given, Mistake};
use crate::arrow::Arrow;
use crate::device::{Device, Kernel};
use crate::expr::{graph, parse};
use crate::lang::lower;
use crate::number::Fraction;
use crate::picture::{ms, timed};
use crate::report::*;
use crate::represent::Float32;
use crate::solve::Goal;
use crate::{ARGS, args, bound, device, device_of, emit, expr, lang, narrow, number, picture, program_text, solve, tables};

/// Run the program the arguments give: as `--run`, a bare argument, or piped input.
pub fn run(given: &Given) -> Result<(), Mistake> {
    let Some(text) = program_text(given)? else {
        if given.flag("--graph") {
            return Err(Mistake("--graph wants a program: --run, a bare argument, or piped input".into()));
        }
        emit(&args::help("wildbang", ARGS));
        return Ok(());
    };
    let (program, parsing) = timed(|| parse(&text));
    let program = program.map_err(|e| Mistake(e.to_string()))?;
    let device = device_of(given);
    let written = lower(&program);

    // Solve for less of something: search the forms the rules lead to, from the arrow as it was written.
    let mut solving = String::new();
    let mut minimized: Option<Arrow> = None;
    if let Some(what) = given.value("--minimize") {
        let goal = match what {
            "cycles" => Goal::Cycles(
                device::latencies(device)
                    .ok_or_else(|| Mistake("--minimize cycles: how long the 3080's operations take is not known".into()))?,
            ),
            _ => Goal::Instructions,
        };
        let from = written.as_ref().map_err(|e| Mistake(e.clone()))?;
        let rules = solve::rules().map_err(Mistake)?;
        let found = solve::search(from, &rules, goal, given.flag("--same-bits")).map_err(Mistake)?;
        solving = found.told;
        minimized = Some(lang::over_all(from.inputs(), &found.forms).map_err(Mistake)?);
    }
    if given.flag("--graph") {
        let Some(arrow) = &minimized else {
            emit(&graph(&program));
            return Ok(());
        };
        // The form that was found, as trees: under a lambda of its inputs, where it has any.
        let mut trees = String::new();
        for form in arrow.written() {
            let names = arrow.inputs().iter().cloned().map(expr::Expr::Symbol);
            let form = match arrow.inputs().is_empty() {
                true => form,
                false => expr::Expr::List(vec![expr::Expr::Symbol("lambda".into()), expr::Expr::List(names.collect()), form]),
            };
            expr::tree(&form, 0, &mut trees);
        }
        emit(&(solving + &trees));
        return Ok(());
    }
    if let Some(text) = given.value("--over") {
        let written = written.map_err(Mistake)?;
        let ends = bound::ends(text, &written).map_err(Mistake)?;
        let before = bound::over(&written, &ends);
        let mut found = solving + "as written\n" + &bound::shown(&before);
        if let Some(minimized) = &minimized {
            let after = bound::over(minimized, &ends);
            found += &format!("as minimized\n{}", bound::shown(&after));
            found += match after.bound <= before.bound {
                true => "the bound is no wider for it\n",
                false => "the bound is WIDER for it\n",
            };
        }
        emit(&found);
        return Ok(());
    }
    let ticks = given.whole("--ticks") as u32;
    let first = match minimized {
        Some(arrow) => arrow,
        None => written.map_err(Mistake)?,
    };
    // A second program, if there is one, and the two as one arrow.
    let second = match given.value("--then") {
        Some(text) => {
            let program = parse(text).map_err(|e| Mistake(format!("--then: {e}")))?;
            Some(lower(&program).map_err(|e| Mistake(format!("--then: {e}")))?)
        }
        None => None,
    };
    let (arrow, halves) = match second {
        Some(second) => (first.then(&second).map_err(Mistake)?, Some((first, second))),
        None => (first, None),
    };
    // Where the inputs lie before the run, used: the arrow narrowed to it, what can never run cut.
    let mut cutting = String::new();
    let mut within: Option<Vec<number::Interval>> = None;
    let arrow = match given.value("--within") {
        None => arrow,
        Some(text) => {
            let lies = within_of(text, &arrow).map_err(Mistake)?;
            within = Some(lies.clone());
            let left = narrow::narrowed(&arrow, &lies, false);
            cutting = format!("within     {text}: {} operations, of {}, are left\n", left.operations(), arrow.operations());
            left
        }
    };
    // For the chip, what is left is folded too: an operation on numbers that were all said is done now.
    let folded = narrow::folded(&arrow);
    if given.flag("--kernel") {
        emit(&Kernel::written(device, &folded, device::Tuning::DEFAULT).map_err(Mistake)?);
        return Ok(());
    }
    let (started, starting) = timed(|| device::start(device));
    started.map_err(Mistake)?;
    let (kernel, compiling) = timed(|| Kernel::new(device, &folded));
    let mut kernel = kernel.map_err(Mistake)?;
    // As many cores as there are, or as `--allow core=` leaves.
    let [cpu, _] = tables(given)?;
    let core = cpu.rows.iter().find(|row| row.capability.name == "core");
    kernel.allow_cores(core.map_or(1, |row| cpu.allowed(&row.capability).least as usize));
    if let Some(file) = given.value("--picture") {
        let side = given.whole("--size") as usize;
        let drawn = picture::picture(
            &arrow,
            &|points: &[Vec<f32>]| crate::represent::by_reference(&arrow, points),
            Some(&mut kernel),
            side,
            file,
            1,
            false,
        )
        .map_err(Mistake)?;
        let told = format!("{solving}{cutting}{}", drawn.said);
        return match drawn.held.as_ref().is_none_or(crate::picture::Held::holds) {
            true => {
                emit(&told);
                Ok(())
            }
            false => Err(Mistake(told)),
        };
    }
    // Each input as the chip is given it: the nearest f32, the same in every lane.
    let said = point(given, &arrow)?;
    // What was cut was cut for inputs where they were said to lie, so that is where they must be given.
    for (k, lies) in within.iter().flatten().enumerate() {
        let x = said[k].about();
        if x < lies.lo || x > lies.hi {
            return Err(Mistake(format!("--at gives {} as {}, and --within says it lies in {lies}", arrow.inputs()[k], said[k])));
        }
    }
    let point: Vec<f32> = said.iter().map(|x| x.to_f32()).collect();
    let lanes: Vec<Vec<f32>> = point.iter().map(|&x| vec![x; kernel.lanes()]).collect();
    let ran = crate::report::run(&mut kernel, &lanes, ticks, tables(given)?).map_err(Mistake)?;
    let times = Times { parsing, starting, compiling };
    // What each value came to, and whether every one stands by the reference.
    let mut outcomes = format!(
        "\n{cutting}kernel     {} instructions\nregisters  {}; the line holds {} values at once as it was said, {} as it is best ordered\n",
        kernel.instructions(),
        kernel.registers(),
        folded.most_held(),
        folded.ordered().as_ref().unwrap_or(&folded).most_held(),
    );
    let mut held = Ok(());
    for (j, gave) in ran.gave.iter().enumerate() {
        let ready = device::latencies(device).map(|mut ready| folded.run(&mut ready, &vec![0; folded.inputs().len()])[j]);
        let (outcome, agrees) = outcome(&arrow, j, &said, gave, ready, device.holding());
        outcomes += &format!("\n{outcome}");
        held = held.and(agrees);
    }
    // The two halves as two kernels, the second on another device: the same answer, and what the cut costs.
    if let Some(on) = given.value("--then-on") {
        let Some((first, second)) = &halves else {
            return Err(Mistake("--then-on wants a second program: --then".into()));
        };
        let on = match on {
            "3080" => Device::Rtx3080,
            _ => Device::Ryzen5800x,
        };
        let (gave, elapsed) = cut(first, second, [device, on], &point, ticks).map_err(Mistake)?;
        // The one kernel again, with nothing else done in the tick, as the two were timed.
        let started = Instant::now();
        for _ in 0..ticks {
            kernel.run(&lanes).map_err(Mistake)?;
        }
        let as_one = started.elapsed();
        let whole = arrow.run(&mut Float32, &point);
        let holding = device.holding().looser(on.holding());
        let allowed = holding.allowed(&arrow, &point);
        let agree = gave
            .iter()
            .zip(&whole)
            .zip(&allowed)
            .try_for_each(|((lanes, &reference), allowed)| held_to_reference(allowed, reference, lanes).map(|_| ()));
        outcomes += &format!(
            "\ncut        {:?}, then {on:?}: {}\n           {:.6} ms a tick as two kernels, {:.6} ms as one\n",
            device,
            match &agree {
                Ok(()) => format!("every lane of every value as the reference has it, {holding}"),
                Err(differs) => format!("DIFFERS from the reference: {differs}"),
            },
            ms(elapsed) / ticks.max(1) as f64,
            ms(as_one) / ticks.max(1) as f64,
        );
        held = held.and(agree);
    }
    emit(&(solving + &report(&times, &ran, &outcomes)));
    held.map_err(Mistake)
}

/// Two arrows as two kernels, each on its own device, run one after the other a tick: what the first gives is
/// handed to the second through this program's memory. What the second gave on the last tick, and how long the
/// ticks took. Compiling is not timed. A device with more lanes is given the same lanes over again.
fn cut(first: &Arrow, second: &Arrow, devices: [Device; 2], point: &[f32], ticks: u32) -> Result<(Vec<Vec<f32>>, Duration), String> {
    for device in devices {
        device::start(device)?;
    }
    let mut before = Kernel::new(devices[0], first)?;
    let mut after = Kernel::new(devices[1], second)?;
    let inputs: Vec<Vec<f32>> = point.iter().map(|&x| vec![x; before.lanes()]).collect();
    let wide = after.lanes();
    let mut gave = Vec::new();
    let started = Instant::now();
    for _ in 0..ticks {
        let between: Vec<Vec<f32>> = before.run(&inputs)?.iter().map(|lanes| lanes.iter().copied().cycle().take(wide).collect()).collect();
        gave = after.run(&between)?;
    }
    Ok((gave, started.elapsed()))
}

/// Where `--within` says each input of an arrow lies, in the arrow's order. An input it does not name may be
/// anything.
fn within_of(text: &str, arrow: &Arrow) -> Result<Vec<number::Interval>, String> {
    let mut lies = vec![narrow::ANYWHERE; arrow.inputs().len()];
    for one in text.split(',').filter(|one| !one.trim().is_empty()) {
        let wrong = || format!("--within wants name=least..most, not \"{one}\"");
        let (name, range) = one.split_once('=').ok_or_else(wrong)?;
        let (least, most) = range.split_once("..").unwrap_or((range, range));
        let least = Fraction::parse(least.trim()).ok_or_else(wrong)?;
        let most = Fraction::parse(most.trim()).ok_or_else(wrong)?;
        let at = arrow.inputs().iter().position(|input| input == name.trim());
        let at = at.ok_or_else(|| format!("--within: the program has no input named \"{}\"", name.trim()))?;
        lies[at] = number::Interval::around(least).hull(number::Interval::around(most));
    }
    Ok(lies)
}

/// The value `--at` gives each input of an arrow, in the arrow's order.
fn point(given: &Given, arrow: &Arrow) -> Result<Vec<Fraction>, Mistake> {
    let mut said: Vec<(&str, Fraction)> = Vec::new();
    let at = given.value("--at").unwrap_or("");
    for one in at.split(',').filter(|one| !one.trim().is_empty()) {
        let wrong = || Mistake(format!("--at wants name=number, not \"{one}\""));
        let (name, number) = one.split_once('=').ok_or_else(wrong)?;
        let number = Fraction::parse(number.trim()).ok_or_else(wrong)?;
        if !arrow.inputs().iter().any(|input| input == name.trim()) {
            return Err(Mistake(format!("--at: the program has no input named \"{}\"", name.trim())));
        }
        said.push((name.trim(), number));
    }
    arrow
        .inputs()
        .iter()
        .map(|input| {
            let found = said.iter().rev().find(|(name, _)| name == input);
            found
                .map(|&(_, number)| number)
                .ok_or_else(|| Mistake(format!("the program takes {}, and --at gives no value for {input}", arrow.inputs().join(", "))))
        })
        .collect()
}

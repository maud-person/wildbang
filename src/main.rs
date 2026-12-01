//! wildbang: a text, parsed to a program, lowered to an arrow, compiled to a chip's kernel, and run a tick at a
//! time while the devices are polled. Every run is held to the reference. Nothing is printed until it has ended.
//!
//! Here: the arguments, the dispatcher, the run and its report. The parser is in `expr`, the affordances and
//! their solver in `solve`, the arrow in `arrow`, what an arrow's numbers may be held as in `represent`, and the
//! chips with their kernels in `device`.

mod args;
mod arrow;
mod atom;
mod bound;
mod census;
mod chart;
mod device;
mod expr;
mod gems;
mod lang;
mod maze;
mod mazes;
mod narrow;
mod number;
mod picture;
mod poly;
mod program;
mod read;
mod report;
mod represent;
mod rules;
mod solve;
mod space;
mod walk;
mod wgsl;
mod window;
mod writer;

use std::io::{IsTerminal, Read, Write};
use std::process::ExitCode;

use args::{Arg, Given, Mistake, Value};
use device::{Device, Table};
use expr::parse;
use report::*;

// The arguments, declared once. The reader, its checks and `--help` come from this list.

const ARGS: &[Arg] = &[
    Arg { name: "--help", help: "list the arguments, their values and their defaults", value: Value::Flag, default: None },
    Arg { name: "--capabilities", help: "list every capability of a device", value: Value::Choice(&["5800", "3080"]), default: None },
    Arg {
        name: "--atom",
        help: "a sentence of atoms, \"x² + y² + z² ≤ 4, z ≥ 0\", of x, y, z and the moment t: each said back as it is kept, with its degree, its slope as the engine derives it, and whether it is still or how it goes along t. Nothing is run",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--maze",
        help: "a maze of the gallery, by its name or its place from 1, or a file of one said, ending .maze, or `list` for the gallery, or `all`, every maze by every weave at once, each lowered once, on every thread (with any of --census, --arrows and --drawn): said back, walked, and with --picture drawn on --device, or by the reference where the device cannot hold the walk",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--window",
        help: "open a window onto the gallery, from --maze, walked by --weave: W A S D and Space and Ctrl move, the mouse or the arrows look, < and > go through the mazes, Tab through the ways of walking, R puts the eye back, C cruises, G grinds (frameless: each pixel's walk taken a few turns further a frame; T doubles the turns, H holds a pixel's colour or not), Esc quits. § cycles four modes: the index of the markdown files here (j k pick, Enter reads), reading one (h j k l, PageUp/Down, Home/End, the wheel zooms, the right button drags and throws, C cruises: a glide dies slowly), the REPL (bangscript said a line at a time: Enter says it, Up and Down bring one back), and flying",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--window-check",
        help: "make the window's shader for every maze and every way of walking it, offscreen, and hold a frame of each, --size points a side, to the reference",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--grind-check",
        help: "the grinder (frameless drawing: each pixel's walk kept on the card, a few turns further each frame) held to the walk drawn whole, and how many frames it takes to settle within 8/255 and 4/255, offscreen at --size, for --maze or five mazes, --weave or every weave; then two seconds of flight, each frame held to the walk drawn whole",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--raster-check",
        help: "an experiment: the eye's first leap in its own room, by the card's rasterizer and depth buffer (each atom drawn where it may be seen, its own rise written as the point's depth), held to the leap's own length and surface to the bit, and timed against it; offscreen at --size, for --maze (a maze of the gallery, or a file of one) or four of the gallery",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--weave",
        help: "with --maze: the way of walking it, by its name or its place from 1; `--maze list` lists them",
        value: Value::Text,
        default: Some("leap"),
    },
    Arg {
        name: "--run",
        help: "a program: parsed, compiled and run. A bare argument or piped input is taken the same way",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--graph",
        help: "parse the program and print its tree, functions first; nothing is run",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--at",
        help: "a value for each input of the program: \"a=2,b=0.5,c=1/3\". Every lane is given the same",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--rules",
        help: "hold every rule to every way of taking it: as numbers, as f32, on each chip. The rules are the program's, or BAG/solve.bang's if it states none",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--edges",
        help: "hold each chip to the reference for every operation, at the edges of f32: zeros, infinities, NaN, the smallest and the largest",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--over",
        help: "say where each input lies, \"a=0..1,b=-2..2\", and be told where the answer lies and how far f32 can be from it. Nothing is run",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--then",
        help: "a second program, which takes what the first gives. The two are run as one arrow in one kernel",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--then-on",
        help: "with --then: also run the two as two kernels, the second on this device, and time the cut between them",
        value: Value::Choice(&["5800", "3080"]),
        default: None,
    },
    Arg {
        name: "--within",
        help: "say where each input lies before the run, \"x=0.5..2\": the arrow is narrowed to it, and what can never run is cut. An input not named may be anything",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--picture",
        help: "a file to write a picture to. The program is an arrow from a point (x, y) to a colour (red, green, blue), run at every point of a square",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--gate-summary-to-bangex-md",
        help: "a census kept under TOOLS/census/records/, by its name (BASELINE), written as a .bangex.md: its checks, the gallery said in mathematics, the pictures' verdict, explained",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--against",
        help: "with --gate-summary-to-bangex-md: the census its record is held to, by its name under TOOLS/census/records/",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--expect",
        help: "with --gate-summary-to-bangex-md: the walks a slice means to move, maze/weave or a whole maze, comma separated, or all",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--read",
        help: "a markdown file under the working directory, set as a page in Latin Modern: its rows said back, with --picture the page drawn, with --window the window opens reading it (§ cycles the index, reading, the REPL, and flying)",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--evaluate",
        help: "a .bangex.md under the working directory, written out evaluated beside it as EVALUATED-<its name>: its includes in place, its numbers and references written, each form of its bangscript with what it came to, its figures as text, and its contents by line; a copy to read as text",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--frames",
        help: "with --window-check: a directory to write each frame and its reference to, M-W-card.ppm and M-W-reference.ppm, the maze's and the weave's places from 1",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--moment",
        help: "with --maze: the moment the maze is seen at, a number as a maze says one, `5/2`; a maze that is still is the same at every moment",
        value: Value::Text,
        default: Some("0"),
    },
    Arg {
        name: "--size",
        help: "with --picture, or --window-check: how many points along each side of the square",
        value: Value::Integer(2, 4096),
        default: Some("64"),
    },
    Arg {
        name: "--minimize",
        help: "search the forms the rules lead to for the one with the fewest instructions, or the shortest chain of latencies, and compile that",
        value: Value::Choice(&["instructions", "cycles"]),
        default: None,
    },
    Arg { name: "--same-bits", help: "take no rewrite that could change a bit of the result", value: Value::Flag, default: None },
    Arg {
        name: "--device",
        help: "the device the program is compiled for and run on",
        value: Value::Choice(&["5800", "3080"]),
        default: Some("5800"),
    },
    Arg {
        name: "--arrows",
        help: "with --maze: the walk's three arrows, each as its line, an operation a line; nothing is run",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--tune",
        help: "with --maze: how its kernels are made and run, knob=level: on the 5800 groups (of eight points a turn, interleaved: 1 to 4), batch (points a thread takes at a time) and skip (the fewest operations a block wanted only under a truth holds to be jumped over where no lane of the eight wants it; 0, none), on the 3080 branch (the fewest operations a block wanted only under a truth holds to be said inside an `if` on it; 0, none; 1, every one); on either, tiles and rooms (0: a step asks every door of the maze; 1: a room's own doors under the room, the same bits, another arrow)",
        value: Value::Text,
        default: None,
    },
    Arg {
        name: "--gem",
        help: "with --maze and --device: search the device's knobs for the walk, each point held to the default's bits, and keep the best as a gem, BAG/GEMS/<key>.gem, which its pictures and races then take. A gem kept is continued: what it has not tried, the neighbourhood of its best first; a stale gem of the walk (its arrow moved) is begun again from its best",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--gems",
        help: "every gem kept, a row each, as tab-separated lines: current (of its walk's arrow as it is), stale (the arrow moved since), gone, or of another machine; how far its knobs are searched; its best, and how much faster than the default; then, after a #, the gems counted",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--singularities",
        help: "every singularity of every maze of the gallery, found while writing, as tab-separated lines: a wall's singular points (where it and every slope of it are nothing), each proved by Krawczyk's step on intervals and said exactly where the simplest point in its box is one; and the boxes where a room's Hamiltonian may break",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--mine",
        help: "spend so long (90s, 3m, 1h) on the gems of this machine: the stale first, begun again from their best, then those searched in part, the least first; with --device, its gems alone",
        value: Value::Text,
        default: None,
    },
    Arg { name: "--fresh", help: "with --gem: search anew, from nothing kept", value: Value::Flag, default: None },
    Arg { name: "--for", help: "with --gem: search so long (90s, 3m, 1h) and keep what was found", value: Value::Text, default: None },
    Arg {
        name: "--points",
        help: "with --gem: how many points of the knobs' enumeration to try (all, where not said)",
        value: Value::Integer(1, 1 << 20),
        default: None,
    },
    Arg {
        name: "--seed",
        help: "with --gem: the seed that turns each knob's levels round",
        value: Value::Integer(0, 1 << 30),
        default: None,
    },
    Arg {
        name: "--race",
        help: "with --maze: the walk run each way it can be, interpreted, by the reference, on the 5800 and on the 3080: how long each takes to make, a point, and moving numbers, as tab-separated lines",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--drawn",
        help: "with --maze: the walk's drawn arrow, from the maze's eye, composed whole and folded as a chip is given it, an operation a line; nothing is run",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--census",
        help: "say what is found as the census keeps it: its names, then a row tab-separated for each thing, and nothing else. With --maze, the walk (refused, why), or with --picture how its picture held, or `list` the gallery; with --edges, --window-check or --grind-check, what each found",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--kernel",
        help: "compile the program, or with --maze the walk as a chip is given it, and print its kernel: bytes for the 5800, WGSL for the 3080; nothing is run",
        value: Value::Flag,
        default: None,
    },
    Arg {
        name: "--allow",
        help: "limit what may be used, in all: \"core=2,thread=4,RAM=2G\". Prefix 5800: or 3080: to pick a device. A walk on the 5800 runs on as many threads, held to the hardware threads of as many cores, as it leaves",
        value: Value::Text,
        default: None,
    },
    Arg { name: "--ticks", help: "how many ticks the placeholder machine runs", value: Value::Integer(1, 1 << 20), default: Some("1024") },
];

/// What a mode does with the arguments.
type Mode = fn(&Given) -> Result<(), Mistake>;

/// What an argument that is a mode of its own does with the rest. The first given of these is the mode, in this
/// order, so that a mode that reads another argument (`--window` reads `--maze`) comes before it.
const MODES: &[(&str, Mode)] = &[
    ("--help", help),
    ("--capabilities", capabilities),
    ("--grind-check", grind_check),
    ("--raster-check", raster_check),
    ("--window-check", window_check),
    ("--window", window_run),
    ("--evaluate", evaluated_told),
    ("--read", read_told),
    ("--gate-summary-to-bangex-md", gate_summary),
    ("--maze", maze),
    ("--atom", atom_told),
    ("--gems", gems_told),
    ("--singularities", singularities_told),
    ("--mine", mine_told),
    ("--edges", edges),
    ("--rules", rules_held),
];

/// Do what the arguments ask: a mode, if one is given, or else run the program. Given nothing at all, with nothing
/// piped in, open the window reading the greeting.
fn dispatch(given: &Given) -> Result<(), Mistake> {
    match MODES.iter().find(|(name, _)| given.flag(name) || given.value(name).is_some()) {
        Some((_, mode)) => mode(given),
        None if given.nothing() && std::io::stdin().is_terminal() => start(given),
        None => program::run(given),
    }
}

/// The page read first when wildbang is run with nothing: the book, where it is here.
const START: [&str; 1] = ["BOOK.bangex.md"];

/// The window, reading the greeting where there is one here, and else flying.
fn start(given: &Given) -> Result<(), Mistake> {
    window(given, START.into_iter().find(|start| std::path::Path::new(start).is_file()))
}

/// Every argument, its values and its defaults.
fn help(_: &Given) -> Result<(), Mistake> {
    emit(&args::help("wildbang", ARGS));
    Ok(())
}

/// Every capability of a device.
fn capabilities(given: &Given) -> Result<(), Mistake> {
    let [cpu, card] = tables(given)?;
    emit(&inventory(if given.value("--capabilities") == Some("5800") { &cpu } else { &card }));
    Ok(())
}

/// Every window shader, a frame of each held to the reference.
/// The experiment of the eye's first leap by the rasterizer (`window::rastered`), for a maze said or a few.
fn raster_check(given: &Given) -> Result<(), Mistake> {
    let side = given.whole("--size") as u32;
    let mazes: Vec<String> = match given.value("--maze") {
        Some(said) => vec![said.to_string()],
        None => ["4", "7", "9", "12"].map(String::from).to_vec(),
    };
    let mut held = true;
    for maze in &mazes {
        let found = window::rastered(maze, side).map_err(Mistake)?;
        emit(&found.said);
        held &= found.held;
    }
    match held {
        true => Ok(()),
        false => Err(Mistake("the rasterizer did not give the leap's own answer at every point".into())),
    }
}

/// The grinder held to the walk drawn whole, and how many frames it takes to settle as far as the eye can tell.
fn grind_check(given: &Given) -> Result<(), Mistake> {
    let side = given.whole("--size") as u32;
    let mazes: Vec<usize> = match given.value("--maze") {
        Some(said) => vec![mazes::place(said).map_err(Mistake)? + 1],
        None => vec![4, 9, 14, 17, 19],
    };
    let weave = given.said("--weave").map(mazes::weaving).transpose().map_err(Mistake)?;
    let ground = window::grind(side, &mazes, weave.as_deref(), &[2, 8, 32, 0]).map_err(Mistake)?;
    emit(&if given.flag("--census") { window::Ground::rows(&ground) } else { window::Ground::said(&ground) });
    match ground.iter().all(window::Ground::settles) {
        true => Ok(()),
        false => Err(Mistake("the grinder does not settle to the walk drawn whole".into())),
    }
}

fn window_check(given: &Given) -> Result<(), Mistake> {
    let checked = window::check(given.whole("--size") as u32, given.value("--frames")).map_err(Mistake)?;
    emit(&if given.flag("--census") { checked.rows() } else { checked.said() });
    match checked.holds() {
        true => Ok(()),
        false => Err(Mistake("the window's frames do not hold to the reference".into())),
    }
}

/// The window, on a maze of the gallery walked by a weave, reading `--read` if it is given.
fn window_run(given: &Given) -> Result<(), Mistake> {
    window(given, given.value("--read"))
}

/// The window, on a maze of the gallery walked by a weave, reading a file if one is given.
fn window(given: &Given, read: Option<&str>) -> Result<(), Mistake> {
    // Unless a maze is said, the Well of Doors: the gallery's first, the open set, is bare sky, and reads as nothing.
    let maze = mazes::place(given.value("--maze").unwrap_or("19")).map_err(Mistake)?;
    let weaving = mazes::weaving_place(given.defaulted("--weave")).map_err(Mistake)?;
    window::run(maze, weaving, read).map_err(Mistake)
}

/// A census written as a .bangex.md page.
fn gate_summary(given: &Given) -> Result<(), Mistake> {
    let name = given.value("--gate-summary-to-bangex-md").expect("the mode is given");
    if given.flag("--census") {
        // The verdict alone, as a tool reads it: a finding a row.
        let now = census::Record::read(name).map_err(Mistake)?;
        let then = given.value("--against").map(census::Record::read).transpose().map_err(Mistake)?;
        let verdict = census::Verdict::of(&now, then.as_ref(), given.value("--expect"));
        emit(&verdict.rows());
        return match verdict.holds() {
            true => Ok(()),
            false => Err(Mistake("the gate does not hold".into())),
        };
    }
    let (page, holds) = read::summary::told(name, given.value("--against"), given.value("--expect")).map_err(Mistake)?;
    // The page begins with how it is made, so the reader can make it afresh where its inputs move (`read::recipe`).
    let mut args = vec!["--gate-summary-to-bangex-md".to_string(), name.to_string()];
    for flag in ["--against", "--expect"] {
        if let Some(value) = given.value(flag) {
            args.extend([flag.to_string(), value.to_string()]);
        }
    }
    emit(&(read::recipe::head(&args).map_err(Mistake)? + &page));
    match holds {
        true => Ok(()),
        false => Err(Mistake("the gate does not hold: its summary says what, first".into())),
    }
}

/// Every gem kept, and its standing.
fn gems_told(_: &Given) -> Result<(), Mistake> {
    emit(&mazes::gems());
    Ok(())
}

/// Every singularity of the gallery.
fn singularities_told(_: &Given) -> Result<(), Mistake> {
    emit(&mazes::singularities().map_err(Mistake)?);
    Ok(())
}

/// A budget of time spent on the gems kept, on the devices given (both, where --device does not say).
fn mine_told(given: &Given) -> Result<(), Mistake> {
    let budget = lasting(given.value("--mine").expect("the mode is given"))?;
    // As said, not as defaulted: --device has a default, and a budget with no device said is spent on both.
    let devices = match given.said("--device") {
        Some(_) => vec![device_of(given)],
        None => Device::ALL.to_vec(),
    };
    emit(&mazes::mine(budget, &devices, cpu_allowed(given)?).map_err(Mistake)?);
    Ok(())
}

/// How long, as said: a whole number of seconds, minutes or hours, "90s", "3m", "1h"; a bare number is seconds.
fn lasting(said: &str) -> Result<std::time::Duration, Mistake> {
    let (number, unit) = said.find(|c: char| !c.is_ascii_digit()).map_or((said, ""), |k| said.split_at(k));
    let n: u64 = number.parse().map_err(|_| Mistake(format!("\"{said}\" is not a time: 90s, 3m or 1h")))?;
    let seconds = match unit {
        "" | "s" => n,
        "m" => 60 * n,
        "h" => 3600 * n,
        _ => return Err(Mistake(format!("\"{said}\" is not a time: 90s, 3m or 1h"))),
    };
    Ok(std::time::Duration::from_secs(seconds))
}

/// A markdown file set as a page: its rows said back, and with --picture the page drawn.
fn read_told(given: &Given) -> Result<(), Mistake> {
    emit(&read::told(given.value("--read").expect("the mode is given"), given.value("--picture")).map_err(Mistake)?);
    Ok(())
}

/// A page written out evaluated, and where.
fn evaluated_told(given: &Given) -> Result<(), Mistake> {
    emit(&read::evaluated(given.value("--evaluate").expect("the mode is given")).map_err(Mistake)?);
    Ok(())
}

/// A maze told: said back, walked, and drawn where a picture is asked for.
fn maze(given: &Given) -> Result<(), Mistake> {
    let name = given.value("--maze").expect("the mode is given");
    let weave = given.defaulted("--weave");
    // What the tools ask of every walk, `all`: each lowered once, the gallery read once.
    if name == "all" {
        let asked = [("--census", mazes::Asked::Census), ("--arrows", mazes::Asked::Arrows), ("--drawn", mazes::Asked::Drawn)];
        let asked: Vec<mazes::Asked> = asked.into_iter().filter(|(flag, _)| given.flag(flag)).map(|(_, what)| what).collect();
        if asked.is_empty() {
            return Err(Mistake("`--maze all` asks of every walk at once, with --census, --arrows or --drawn".into()));
        }
        mazes::every_walk(&asked);
        return Ok(());
    }
    let one = |said: fn(&maze::Maze, &str) -> Result<String, String>| -> Result<(), Mistake> {
        emit(&said(&mazes::named(name).map_err(Mistake)?, weave).map_err(Mistake)?);
        Ok(())
    };
    if given.flag("--arrows") {
        return one(mazes::arrows_said);
    }
    if given.flag("--census") && given.value("--picture").is_none() {
        match name {
            "list" => emit(&mazes::listed()),
            _ => emit(&format!("{}\n{}\n", mazes::census_head(), mazes::census(&mazes::named(name).map_err(Mistake)?, weave))),
        }
        return Ok(());
    }
    if given.flag("--kernel") {
        emit(&mazes::kernel_said(name, given.defaulted("--weave"), device_of(given), cpu_allowed(given)?, tuned(given)?).map_err(Mistake)?);
        return Ok(());
    }
    if given.flag("--gem") {
        let bound = match (given.value("--for"), given.integer("--points")) {
            (Some(said), _) => gems::Bound::For(lasting(said)?),
            (None, Some(n)) => gems::Bound::Points(n as usize),
            (None, None) => gems::Bound::All,
        };
        let seed = given.integer("--seed").unwrap_or(0);
        let weave = given.defaulted("--weave");
        emit(&mazes::gem(name, weave, device_of(given), cpu_allowed(given)?, bound, seed, given.flag("--fresh")).map_err(Mistake)?);
        return Ok(());
    }
    if given.flag("--race") {
        emit(&mazes::raced(name, given.defaulted("--weave"), cpu_allowed(given)?, tuned(given)?).map_err(Mistake)?);
        return Ok(());
    }
    if given.flag("--drawn") {
        return one(mazes::drawn_said);
    }
    let drawn = given.value("--picture").map(|file| (file, given.whole("--size") as usize, device_of(given)));
    let moment = atom::constant(given.defaulted("--moment")).map_err(Mistake)?.to_f32();
    let told = mazes::told(name, given.defaulted("--weave"), moment, drawn, cpu_allowed(given)?, tuned(given)?).map_err(Mistake)?;
    let holds = told.held.as_ref().is_none_or(picture::Held::holds);
    match (given.flag("--census"), &told.held) {
        (true, Some(held)) => emit(&held.rows()),
        _ if holds => emit(&told.said),
        _ => return Err(Mistake(told.said)),
    }
    match holds {
        true => Ok(()),
        false => Err(Mistake("the picture parts from the reference".into())),
    }
}

/// A sentence of atoms, said back as kept.
fn atom_told(given: &Given) -> Result<(), Mistake> {
    emit(&atom::told(given.value("--atom").expect("the mode is given")).map_err(Mistake)?);
    Ok(())
}

/// Each chip held to the reference at the edges of f32.
fn edges(given: &Given) -> Result<(), Mistake> {
    let found = rules::edges();
    emit(&match given.flag("--census") {
        true => std::iter::once(format!("{}\n", rules::EDGED)).chain(found.iter().map(rules::Edged::row)).collect::<String>(),
        false => found.iter().map(rules::Edged::line).collect(),
    });
    match found.iter().all(|e| e.held) {
        true => Ok(()),
        false => Err(Mistake("a chip parts from the reference".into())),
    }
}

/// Every rule held to every way of taking it.
fn rules_held(given: &Given) -> Result<(), Mistake> {
    let stated = match program_text(given)? {
        Some(text) => parse(&text).map_err(|e| Mistake(e.to_string()))?,
        None => expr::Program { forms: Vec::new() },
    };
    let rules = if stated.forms.is_empty() { solve::rules() } else { solve::rules_of(&stated) };
    let (found, stand) = rules::check(&rules.map_err(Mistake)?);
    emit(&found);
    match stand {
        true => Ok(()),
        false => Err(Mistake("a rule does not stand as it is written".into())),
    }
}

/// The device the arguments name, the 5800 unless the 3080 is.
pub fn device_of(given: &Given) -> Device {
    match given.value("--device") {
        Some("3080") => Device::Rtx3080,
        _ => Device::Ryzen5800x,
    }
}

/// A table for each device, with the limits `--allow` sets.
/// How a walk's kernels are made and run, where `--tune` says: its knobs, the rest as they were. Where it does not,
/// a walk's gem says, or the default.
fn tuned(given: &Given) -> Result<Option<device::Tuning>, Mistake> {
    given.value("--tune").map(|said| device::Tuning::read(said).map_err(Mistake)).transpose()
}

/// What of the CPU a walk may use: the cores and threads `--allow` leaves, every one where it says nothing.
fn cpu_allowed(given: &Given) -> Result<mazes::Cpu, Mistake> {
    let all = mazes::Cpu::all();
    if given.value("--allow").is_none() {
        return Ok(all);
    }
    let [cpu, _] = tables(given)?;
    let left = |name: &str, or: usize| {
        cpu.rows.iter().find(|row| row.capability.name == name).map_or(or, |row| cpu.allowed(&row.capability).least as usize)
    };
    Ok(mazes::Cpu { threads: left("thread", all.threads).min(all.threads), cores: left("core", all.cores).min(all.cores) })
}

pub fn tables(given: &Given) -> Result<[Table; 2], Mistake> {
    let mut tables = Device::ALL.map(Table::new);
    let limits = given.value("--allow").unwrap_or("");
    for limit in limits.split(',').filter(|limit| !limit.trim().is_empty()) {
        let wrong = || Mistake(format!("--allow wants name=count, not \"{limit}\""));
        let (name, most) = limit.split_once('=').ok_or_else(wrong)?;
        let (device, name) = match name.trim().split_once(':') {
            Some(("5800", name)) => (Some(Device::Ryzen5800x), name),
            Some(("3080", name)) => (Some(Device::Rtx3080), name),
            Some(_) => return Err(wrong()),
            None => (None, name.trim()),
        };
        let most = count(most.trim()).ok_or_else(wrong)?;
        let mut found = false;
        for table in &mut tables {
            if device.is_some_and(|device| device != table.device) {
                continue;
            }
            found |= table.limit(name, most).map_err(|total| Mistake(format!("--allow {name}={most}: there are only {total}")))?;
        }
        if !found {
            return Err(Mistake(format!("--allow: no capability is named \"{name}\"; --capabilities lists them")));
        }
    }
    Ok(tables)
}

/// A whole number, with K, M or G after it for powers of 1024.
fn count(text: &str) -> Option<u64> {
    let (digits, scale) = match text.chars().last()? {
        'K' | 'k' => (&text[..text.len() - 1], 1 << 10),
        'M' | 'm' => (&text[..text.len() - 1], 1 << 20),
        'G' | 'g' => (&text[..text.len() - 1], 1 << 30),
        _ => (text, 1),
    };
    digits.parse::<u64>().ok()?.checked_mul(scale)
}

/// The program's text: from `--run`, or a bare argument, or piped input. `None` if there is none of those.
pub fn program_text(given: &Given) -> Result<Option<String>, Mistake> {
    if let Some(text) = given.value("--run") {
        return Ok(Some(text.to_string()));
    }
    match given.bare.as_slice() {
        [] => {}
        [text] => return Ok(Some(text.clone())),
        _ => {
            return Err(Mistake("one program at a time; quote it to keep it whole".into()));
        }
    }
    let mut input = std::io::stdin();
    if input.is_terminal() {
        return Ok(None);
    }
    let mut text = String::new();
    input.read_to_string(&mut text).map_err(|e| Mistake(format!("reading piped input: {e}")))?;
    Ok(Some(text))
}

/// Print. A reader that has stopped listening, as `head` does, is not an error.
pub fn emit(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

fn main() -> ExitCode {
    match Given::read(ARGS, std::env::args().skip(1)).and_then(|given| dispatch(&given)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(mistake) => {
            eprintln!("wildbang: {mistake}");
            ExitCode::FAILURE
        }
    }
}

// The run: a kernel, a tick at a time, with what it uses of its device.

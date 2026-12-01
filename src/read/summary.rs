//! The gate's summary, written as a `.bangex.md`: a census record (`TOOLS/census/records/<name>/`) said as a page
//! that explains what it holds while it says it, and against another (`--against`), the gate's verdict.
//!
//! The verdict first: what does not hold, what moved that no one said would (`--expect`), and what moved as said.
//! Then tables, then, now and the change: the checks and their times; the walks, their sizes and what moved; the
//! Rust as rust-code-analysis measures it (`TOOLS/coalesce/`); BAG. Then the gallery's mazes, each room said in
//! mathematics from the sentence of atoms it is. Last, an appendix from git: the edits since the last commit, file
//! by file, lines added and taken away (the commits and the diff themselves are git's).
//!
//! `wildbang --gate-summary-to-bangex-md GATE --against BASELINE [--expect 17/5,9] > GATE.bangex.md`; where the
//! gate does not hold, the page is written all the same, and the mode fails after it, saying why.

use std::collections::HashMap;

use crate::census::{Record, Standing, Verdict, What, written};

/// A sentence of atoms as LaTeX's math: powers raised, relations and signs as TeX names them.
fn math(sentence: &str) -> String {
    let mut said = String::new();
    for c in sentence.chars() {
        match c {
            '²' => said += "^2",
            '³' => said += "^3",
            '⁴' => said += "^4",
            '≤' => said += " \\le ",
            '≥' => said += " \\ge ",
            '−' => said += "-",
            '·' => said += " \\cdot ",
            'π' => said += "\\pi ",
            ',' => said += ",\\ ",
            c => said.push(c),
        }
    }
    // A sentence's `or`, between alternatives, is a word.
    said.replace(" or ", "\\ \\text{or}\\ ")
}

/// A room's Hamiltonian, `hamiltonian room: name numbers`, as its maths: the Hamiltonians' library run on symbols
/// (`walk::hamiltonian_said`), so what the page says is what the walk runs, and a Hamiltonian new to the library is
/// said as the others are.
fn hamiltonian_math(line: &str) -> String {
    let (room, said) = line.trim_start_matches("hamiltonian ").split_once(':').unwrap_or(("", line));
    let mut words = said.split_whitespace();
    let name = words.next().unwrap_or("");
    let numbers: Option<Vec<crate::number::Fraction>> = words.map(crate::number::Fraction::parse).collect();
    let equations = numbers.ok_or("its numbers are not numbers".to_string()).and_then(|n| crate::walk::hamiltonian_said(name, &n));
    let by = format!(r"\textbf{{{}}} bends light by {}", escaped(room.trim()), escaped(said.trim()));
    match equations {
        Ok((first, rest)) if rest.is_empty() => format!("{by}:\n\\[ {first} \\]\n"),
        Ok((first, rest)) => format!("{by}:\n\\[ {first} \\]\nwhere\n\\[ {} \\]\n", rest.join(r", \quad ")),
        Err(why) => format!("{by}, whose maths cannot be said: {}\n", escaped(&why)),
    }
}

/// A line of text with LaTeX's own signs escaped, a backslash said as one, and hyphens kept hyphens (`--` is a
/// dash in LaTeX; `-{}-` is two).
fn escaped(text: &str) -> String {
    let signs = text.chars().fold(String::new(), |mut s, c| {
        match c {
            '\\' => s.push_str("\\textbackslash{}"),
            c if "&%$#_{}".contains(c) => {
                s.push('\\');
                s.push(c);
            }
            c => s.push(c),
        }
        s
    });
    signs.replace("--", "-{}-")
}

/// A number said with its thousands grouped, to as many places as it has (two at most).
fn grouped(n: f64) -> String {
    let whole = n.trunc().abs() as u64;
    let digits = whole.to_string();
    let mut said = String::new();
    for (k, c) in digits.chars().enumerate() {
        if k > 0 && (digits.len() - k).is_multiple_of(3) {
            said.push(',');
        }
        said.push(c);
    }
    let fraction = n.abs().fract();
    if fraction > 0.004 {
        said += &format!("{:.2}", fraction)[1..];
    }
    if n < 0.0 { format!("$-${said}") } else { said }
}

/// How far now is from then: an em dash where they are the same, else the change, signed, and as a share where
/// then was not nothing.
fn change(then: Option<f64>, now: Option<f64>) -> String {
    match (then, now) {
        (Some(a), Some(b)) if (a - b).abs() < 1e-9 => "---".into(),
        (Some(a), Some(b)) => {
            let sign = if b > a { "+" } else { "$-$" };
            let by = grouped((b - a).abs());
            match a.abs() > 1e-9 {
                true => format!("{sign}{by} ({sign}{:.1}\\%)", ((b - a) / a * 100.0).abs()),
                false => format!("{sign}{by}"),
            }
        }
        _ => String::new(),
    }
}

/// How a time now stands to the time then: so many times faster, or slower; an em dash within 5%, which a time
/// taken twice can differ by.
fn faster(then: Option<f64>, now: Option<f64>) -> String {
    match (then, now) {
        (Some(a), Some(b)) if a > 0.0 && b > 0.0 => match a / b {
            r if r >= 1.05 => format!("{r:.2} times faster"),
            r if r <= 1.0 / 1.05 => format!("{:.2} times slower", 1.0 / r),
            _ => "---".into(),
        },
        _ => String::new(),
    }
}

/// A table: its columns' letters, its head in bold, its rows; a rule above, under the head, and below.
fn tabular(columns: &str, head: &[&str], rows: &[Vec<String>]) -> String {
    let mut said = format!("\\begin{{tabular}}{{{columns}}}\n\\hline\n");
    said += &head.iter().map(|h| format!("\\textbf{{{h}}}")).collect::<Vec<_>>().join(" & ");
    said += " \\\\\n\\hline\n";
    for row in rows {
        said += &row.join(" & ");
        said += " \\\\\n";
    }
    said + "\\hline\n\\end{tabular}\n\n"
}

/// A number every census says, read from one: what a row of the walks' table is.
type Measure = Box<dyn Fn(&Record) -> Option<f64>>;

/// A number of a record's, as said, or nothing.
fn number(said: &str) -> Option<f64> {
    said.replace(',', "").trim().parse().ok()
}

/// git's output, or nothing where it could not be run.
pub fn git(args: &[&str]) -> String {
    std::process::Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// What the appendix asks of git: the edits since the last commit, counted, then the files new to git. The edits are
/// looked at everywhere but the gate's own page and the census's records, which the gate writes, so the page never
/// says itself. The diff itself is git's to keep, and not said. A recipe's key is of what these say (`recipe`).
pub const GIT: [&[&str]; 2] = [
    &["diff", "HEAD", "--numstat", "--", ".", ":(exclude)GATE.bangex.md", ":(exclude)TOOLS/census/records"],
    &["ls-files", "--others", "--exclude-standard", "--", ".", ":(exclude)GATE.bangex.md", ":(exclude)TOOLS/census/records"],
];

/// The gate's summary of a census, against another where one is named: the page, and whether the gate holds.
/// The gate's summary of a census, against another where one is named: the page, and whether the gate holds.
pub fn told(name: &str, against: Option<&str>, expect: Option<&str>) -> Result<(String, bool), String> {
    let said = Said::of(name, against, expect)?;
    let sections: [fn(&Said) -> String; 10] = [verdict, checks, walks, race, grind, gems, singularities, rust, bag, gallery];
    let page = head(&said, against, expect) + &sections.iter().map(|section| section(&said)).collect::<String>() + &appendix();
    Ok((page, said.holds))
}

/// What every section of the page reads: the census and the one it is held to, the gallery's names, and the verdict
/// (`census::Verdict`) as the page says it.
struct Said<'a> {
    name: &'a str,
    now: Record,
    then: Option<Record>,
    gallery: Vec<crate::maze::Maze>,
    weaves: Vec<String>,
    sentinels: Vec<String>,
    holds: bool,
    fails: Vec<String>,
    moved_as_said: Vec<String>,
    told_only: Vec<String>,
    arrows_moved: Vec<(String, String)>,
    drawn_moved: Vec<(String, String)>,
    kernels_moved: Vec<(String, String)>,
    pictures_moved: Vec<(String, String)>,
}

impl<'a> Said<'a> {
    fn of(name: &'a str, against: Option<&str>, expect: Option<&str>) -> Result<Said<'a>, String> {
        let now = Record::read(name)?;
        let then = against.map(Record::read).transpose()?;
        let gallery = crate::mazes::gallery();
        let weaves = crate::walk::weaves();
        let sentinels: Vec<String> =
            std::fs::read_to_string("TOOLS/census/SENTINELS").unwrap_or_default().lines().map(String::from).collect();
        let walk_name = |maze: &str, weave: &str| walk_named(&gallery, &weaves, &sentinels, maze, weave);
        // The verdict (`census::Verdict`), said.
        let verdict = Verdict::of(&now, then.as_ref(), expect);
        let walk_of = |f: &crate::census::Finding| f.walk.as_ref().map_or(String::new(), |(m, k)| walk_name(m, k));
        let fails: Vec<String> = verdict
            .found(Standing::Fails, |_| true)
            .map(|f| match f.what {
                What::Check => format!("\\textbf{{{}}} does not hold", escaped(&f.said)),
                What::Gone => format!("the walk {} is gone", walk_of(f)),
                What::Refused => format!("the walk {} is refused now: {}", walk_of(f), escaped(&f.said)),
                what => format!("the {} of {} moved, and no one said it would", what.name(), walk_of(f)),
            })
            .collect();
        let moved_as_said: Vec<String> =
            verdict.found(Standing::AsSaid, |_| true).map(|f| format!("the {} of {}", f.what.name(), walk_of(f))).collect();
        let moved =
            |what: What| verdict.findings.iter().filter(|f| f.what == what).map(|f| f.walk.clone().unwrap_or_default()).collect::<Vec<_>>();
        let (arrows_moved, drawn_moved, kernels_moved, pictures_moved) =
            (moved(What::Arrows), moved(What::Drawn), moved(What::Kernels), moved(What::Picture));
        let mut told_only: Vec<String> = Vec::new();
        if !arrows_moved.is_empty() {
            told_only.push(format!(
                "the three arrows of {} of {} walks moved: told, not failed, since a slice may say a walk anew and draw \
    the same",
                arrows_moved.len(),
                verdict.then_walks
            ));
        }
        if !kernels_moved.is_empty() {
            told_only.push(format!(
                "the kernels of {} of {} walks moved: told, not failed, since what is written for a chip may be written \
    anew and draw the same",
                kernels_moved.len(),
                verdict.then_walks
            ));
        }
        for f in verdict.found(Standing::Told, |w| w == What::Expected) {
            told_only.push(format!("said to move: \\textbf{{{}}}", escaped(&f.said)));
        }
        for f in verdict.found(Standing::Told, |w| matches!(w, What::Gems { .. })) {
            let What::Gems { stale, partial } = f.what else { continue };
            let gems = |n: usize| if n == 1 { "1 gem".to_string() } else { format!("{n} gems") };
            told_only.push(format!(
                "{} stale and {} searched in part, their walks taking the default or a best not searched for: \
    \\emph{{wildbang --mine 3m}} would continue them",
                gems(stale),
                gems(partial)
            ));
        }
        let holds = verdict.holds();
        Ok(Said {
            name,
            now,
            then,
            gallery,
            weaves,
            sentinels,
            holds,
            fails,
            moved_as_said,
            told_only,
            arrows_moved,
            drawn_moved,
            kernels_moved,
            pictures_moved,
        })
    }

    /// A walk by its places, said with its maze's name and its weave's, and whether it is a sentinel.
    fn walk_name(&self, maze: &str, weave: &str) -> String {
        walk_named(&self.gallery, &self.weaves, &self.sentinels, maze, weave)
    }
}

/// A walk by its places, said with its maze's name and its weave's, and whether it is a sentinel.
fn walk_named(gallery: &[crate::maze::Maze], weaves: &[String], sentinels: &[String], maze: &str, weave: &str) -> String {
    let m = maze.parse::<usize>().ok().and_then(|m| gallery.get(m - 1)).map_or(maze.to_string(), |m| m.name().to_string());
    let w = weave.parse::<usize>().ok().and_then(|w| weaves.get(w - 1)).cloned().unwrap_or(weave.to_string());
    let sentinel = if sentinels.contains(&m) { ", a sentinel" } else { "" };
    format!("{maze}/{weave}, {} by {}{sentinel}", escaped(&m), escaped(&w))
}

/// The page's head: how it was written, its title, and its abstract.
fn head(said: &Said, against: Option<&str>, expect: Option<&str>) -> String {
    let (name, now, then, gallery, weaves, holds, fails) =
        (said.name, &said.now, &said.then, &said.gallery, &said.weaves, said.holds, &said.fails);
    let commit = now.machine.get("commit").cloned().unwrap_or_default();
    let date = now.machine.get("date").map(|d| d[..d.len().min(10)].to_string()).unwrap_or_default();
    let mut page = String::new();
    let flags = against.map_or(String::new(), |a| format!(" --against {a}")) + &expect.map_or(String::new(), |e| format!(" --expect {e}"));
    page += &format!("% Written by wildbang --gate-summary-to-bangex-md {name}{flags}, from {}/.\n\n", now.path);
    page += "\\title{\n# The gate's summary\n}\n";
    match &then {
        Some(t) => page += &format!("\\subtitle{{the census {} against {}, at {}}}\n", escaped(name), escaped(&t.name), escaped(&commit)),
        None => page += &format!("\\subtitle{{the census {}, at {}}}\n", escaped(name), escaped(&commit)),
    }
    page += &format!("\\author{{wildbang, from \\texttt{{{}}}}}\n\\date{{{date}}}\n\\maketitle\n\n", escaped(&now.path));
    page += "\\begin{abstract}\n";
    page += &format!(
        "A census is everything a pass is held to, at one moment: the checks, every walk's arrows, every walk drawn. \
This one, {}, holds {} of its {} checks, over {} walks of {} mazes by {} ways of walking{}. {} A baseline is not holy: \
a picture that moves may be a fix, and a slice that means one to says so, for maud's eye.\n",
        escaped(name),
        now.checks.iter().filter(|c| c["held"] == "yes").count(),
        now.checks.len(),
        now.walks.len(),
        gallery.len(),
        weaves.len(),
        then.as_ref().map_or(String::new(), |t| format!(", against {}", escaped(&t.name))),
        match (&then, holds) {
            (None, _) => "Held against no other census, only its own checks are a verdict.".to_string(),
            (Some(_), true) => "\\textbf{The gate holds.}".to_string(),
            (Some(_), false) => format!("\\textbf{{The gate does not hold}}: {} things, said first.", fails.len()),
        }
    );
    page += "\\end{abstract}\n\n";
    page
}

/// The verdict: what fails, what moved as said and what is only told, and the pictures that moved, kept for the eye.
fn verdict(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let holds = said.holds;
    let fails = &said.fails;
    let moved_as_said = &said.moved_as_said;
    let told_only = &said.told_only;
    let mut page = String::new();
    page += "\\section{\n## The verdict\n}\n\n";
    if holds {
        page += "\\begin{lemma}\nThe gate holds: every check holds";
        if then.is_some() {
            page += ", no walk is gone or refused, and nothing drawn moved that was not said to";
        }
        page += ".\n\\end{lemma}\n\n";
    } else {
        page += "The gate does not hold:\n\n\\begin{itemize}\n";
        for f in fails {
            page += &format!("\\item {f};\n");
        }
        page += "\\end{itemize}\n\n";
    }
    if !moved_as_said.is_empty() || !told_only.is_empty() {
        page += "Told, and not failed:\n\n\\begin{itemize}\n";
        for m in moved_as_said {
            page += &format!("\\item {m}, as said;\n");
        }
        for t in told_only {
            page += &format!("\\item {t};\n");
        }
        page += "\\end{itemize}\n\n";
    }
    let moved_dir = format!("{}/moved", now.path);
    if let Ok(entries) = std::fs::read_dir(&moved_dir) {
        let mut names: Vec<String> = entries.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        if !names.is_empty() {
            page += &format!(
                "The pictures that moved are kept side by side, for the eye, in \\emph{{{}}}: a sentinel beside what it \
was, then and now; any other, the card's frame beside the reference's.\n\n\\begin{{itemize}}\n",
                escaped(&moved_dir)
            );
            for n in names {
                page += &format!("\\item \\emph{{{}}}\n", escaped(&n));
            }
            page += "\\end{itemize}\n\n";
        }
    }
    page
}

/// What a pass is held to: each check, then and now.
fn checks(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let mut page = String::new();
    page += "\\section{\n## What a pass is held to\n}\n\n";
    page += "Each check is a test or a reading, run on the tree as it is. What holds by construction is not held again by a \
check.\n\n";
    match &then {
        Some(t) => {
            let rows: Vec<Vec<String>> = now
                .checks
                .iter()
                .map(|c| {
                    let before = t.checks.iter().find(|b| b["check"] == c["check"]);
                    let s = |c: &HashMap<String, String>| number(&c["ms"]).map(|ms| ms / 1000.0);
                    vec![
                        escaped(&c["check"]),
                        before.map_or(String::new(), |b| b["held"].clone()),
                        c["held"].clone(),
                        escaped(&c["counted"]),
                        before.and_then(s).map_or(String::new(), |x| format!("{x:.1}")),
                        s(c).map_or(String::new(), |x| format!("{x:.1}")),
                    ]
                })
                .collect();
            page += &tabular("lccrrr", &["check", "held then", "now", "counted now", "s then", "s now"], &rows);
        }
        None => {
            let rows: Vec<Vec<String>> = now
                .checks
                .iter()
                .map(|c| {
                    let s = number(&c["ms"]).map_or(String::new(), |ms| format!("{:.1}", ms / 1000.0));
                    vec![escaped(&c["check"]), c["held"].clone(), escaped(&c["counted"]), s]
                })
                .collect();
            page += &tabular("lcrr", &["check", "held", "counted", "seconds"], &rows);
        }
    }
    page
}

/// The walks, their sizes, and what moved of them.
fn walks(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let walk_name = |maze: &str, weave: &str| said.walk_name(maze, weave);
    let arrows_moved = &said.arrows_moved;
    let drawn_moved = &said.drawn_moved;
    let kernels_moved = &said.kernels_moved;
    let pictures_moved = &said.pictures_moved;
    let mut page = String::new();
    page += "\\section{\n## The walks, and what moved\n}\n\n";
    page += "Every maze by every way of walking: its arrows as written, unrolled and folded as the 5800 is given them, and \
looped, as the card is; its rays' steps; and what moved, by four digests: the three arrows as said (a slice may move \
them and draw the same), the drawn arrow (what the 5800 is given; it moving is a change of meaning), what is written for \
each chip at the default tuning (the 5800's bytes, the 3080's WGSL), and the pictures, the card's and the reference's.\n\n";
    let walk_rows: Vec<(&str, Measure)> = vec![
        ("walks", Box::new(|r: &Record| Some(r.walks.len() as f64))),
        ("operations in all, unrolled", Box::new(|r: &Record| r.total("in all"))),
        ("once folded", Box::new(|r: &Record| r.total("once folded"))),
        ("looped", Box::new(|r: &Record| r.total("looped"))),
        ("looped and folded, as the card is given", Box::new(|r: &Record| r.total("looped folded"))),
        ("a ray's steps, on average over the walks", Box::new(|r: &Record| r.mean("mean steps"))),
        ("turns a warp pays a step, rows of 32", Box::new(|r: &Record| r.mean("rows of 32"))),
        ("in tiles of 8 by 4", Box::new(|r: &Record| r.mean("tiles of 8 by 4"))),
        ("a 5800 group, runs of 8", Box::new(|r: &Record| r.mean("runs of 8"))),
        ("pictures drawn, both columns", Box::new(|r: &Record| Some(r.pictures.len() as f64))),
        (
            "pictures where the card gave the reference's bytes",
            Box::new(|r: &Record| Some(r.pictures.iter().filter(|p| p.get("card") == p.get("reference")).count() as f64)),
        ),
    ];
    let said = |x: Option<f64>| x.map_or(String::new(), grouped);
    match &then {
        Some(t) => {
            let mut rows: Vec<Vec<String>> =
                walk_rows.iter().map(|(k, f)| vec![k.to_string(), said(f(t)), said(f(now)), change(f(t), f(now))]).collect();
            for (k, n) in [
                ("three arrows moved", arrows_moved.len()),
                ("drawn arrows moved", drawn_moved.len()),
                ("kernels moved, either chip's", kernels_moved.len()),
                ("pictures moved", pictures_moved.len()),
            ] {
                rows.push(vec![k.to_string(), String::new(), n.to_string(), String::new()]);
            }
            page += &tabular("lrrr", &["", "then", "now", "change"], &rows);
            for (what, list) in [("drawn arrows", &drawn_moved), ("pictures", &pictures_moved)] {
                if !list.is_empty() {
                    page += &format!("The {what} that moved:\n\n\\begin{{itemize}}\n");
                    for (m, k) in list.iter() {
                        page += &format!("\\item {}\n", walk_name(m, k));
                    }
                    page += "\\end{itemize}\n\n";
                }
            }
            let kernels: Vec<String> = now
                .programs
                .iter()
                .filter(|p| t.programs.iter().any(|q| q["program"] == p["program"] && (q["3080"] != p["3080"] || q["5800"] != p["5800"])))
                .map(|p| escaped(&p["program"]))
                .collect();
            page += &format!(
                "The BAG programs' kernels, each chip's, moved for {}.\n\n",
                if kernels.is_empty() { "none".to_string() } else { kernels.join(", ") }
            );
        }
        None => {
            let rows: Vec<Vec<String>> = walk_rows.iter().map(|(k, f)| vec![k.to_string(), said(f(now))]).collect();
            page += &tabular("lr", &["", "now"], &rows);
        }
    }
    page
}

/// The chips, raced: five walks run each way they can be.
fn race(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let gallery = &said.gallery;
    let mut page = String::new();
    if !now.race.is_empty() {
        page += "\\section{\n## The chips, raced\n}\n\n";
        page += "Five walks, each run every way it can be: \\textbf{interpreted}, its text evaluated a point at a time with \
no arrow written, every turn of every ray taken; by the \\textbf{reference}, the arrow run in f32 eight points at a time, \
a lane each, each ray kept at its end; and on each chip, its kernel made from the looped arrow and run over a picture of 256 \
by 256. \\emph{made} is how long the path took to make (the arrows written; for a chip, the arrow folded and its \
kernel compiled); \\emph{a point} is the time of the run, the kernel's own part on a chip, over its points; \
\\emph{moving} is the time numbers took to reach the chip and come back. The interpreter and the reference run over \
fewer points, spread over the picture.\n\n";
        let gallery_name =
            |maze: &str| maze.parse::<usize>().ok().and_then(|m| gallery.get(m - 1)).map_or(maze.to_string(), |m| m.name().to_string());
        let ns = |r: &HashMap<String, String>| number(&r["ns a point"]);
        let duration = |n: Option<f64>| match n {
            None => String::new(),
            Some(n) if n >= 1e6 => format!("{:.2} ms", n / 1e6),
            Some(n) if n >= 1e3 => format!("{:.1} µs", n / 1e3),
            Some(n) => format!("{n:.1} ns"),
        };
        let mut rows: Vec<Vec<String>> = Vec::new();
        for r in &now.race {
            let before = then
                .as_ref()
                .and_then(|t| t.race.iter().find(|b| b["maze"] == r["maze"] && b["weave"] == r["weave"] && b["path"] == r["path"]));
            let first = r["path"] == "interpreted";
            let walk = if first { format!("\\textbf{{{}}}", escaped(&gallery_name(&r["maze"]))) } else { String::new() };
            let mut row =
                vec![walk, escaped(&r["path"]), number(&r["make ms"]).filter(|&m| m > 0.0).map_or(String::new(), |m| format!("{m:.1} ms"))];
            row.push(duration(ns(r)));
            if then.is_some() {
                row.push(duration(before.and_then(ns)));
                row.push(faster(before.and_then(ns), ns(r)));
            }
            row.push(number(&r["moving ms"]).filter(|&m| m > 0.0).map_or(String::new(), |m| format!("{m:.2} ms")));
            rows.push(row);
        }
        page += &match then.is_some() {
            true => tabular("llrrrrr", &["walk", "path", "made", "a point", "then", "change", "moving"], &rows),
            false => tabular("llrrr", &["walk", "path", "made", "a point", "moving"], &rows),
        };
    }
    page
}

/// The grinder, by maud's eye: this census's, or else the one it is held to.
fn grind(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let mut page = String::new();
    // The grinder is measured by a pass, not every slice: where this census did not measure it, the last that did,
    // which this one is held to, is said, and when.
    let ground = match (&now.grind, &then) {
        (g, _) if !g.is_empty() => Some(now),
        (_, Some(t)) if !t.grind.is_empty() => Some(t),
        _ => None,
    };
    if let Some(record) = ground {
        page += "\\section{\n## The grinder, by maud's eye\n}\n\n";
        page += "The grinder draws without frames: each pixel's walk is kept on the card and taken a few turns further \
each frame, a pixel holding its last colour until its new ray has ended. It is measured as maud's eye reads it: \
at 60 frames a second the eye reads 8 frames as one picture, so it is enough that 75\\% of the pixels are within \
8/255 of the truth over any 8 frames. Two ways: the eye's step (settled, then a fiftieth of a unit on; the share \
by the 8th frame, and frames until 75\\%), and a flight, as the eye flies in cruise (two seconds of a step forward \
and a turn each frame, each frame held to the walk drawn whole from its eye; the share over the flight, and over \
its worst 8 frames running). It holds where both keep 75\\%, each frame within a sixtieth of a second. At 512 by \
512, the plain look, the grinder streaming; \\emph{a frame} is how long a frame of the grinder took, \\emph{whole} a \
frame of the walk drawn whole.\n\n";
        if !std::ptr::eq(record, now) {
            page += &format!(
                "This census did not measure the grinder; a pass does. These are of {}, at {}, {}.\n\n",
                escaped(&record.name),
                escaped(record.machine.get("commit").map_or("", String::as_str)),
                escaped(record.machine.get("date").map_or("", |d| &d[..d.len().min(10)]))
            );
        }
        let rows: Vec<Vec<String>> = record
            .grind
            .iter()
            .filter(|r| r.get("weave").is_some_and(|w| w == "leap"))
            .map(|r| {
                // A census taken before a column was measured has none: said as an em dash.
                let cell = |key: &str, unit: &str| r.get(key).map_or("---".to_string(), |v| format!("{v}{unit}"));
                vec![
                    escaped(&cell("maze", "")),
                    cell("turns", ""),
                    cell("ms a frame", " ms"),
                    cell("within 8 by 8th", "\\%"),
                    cell("to 75", ""),
                    cell("flight mean", "\\%"),
                    cell("flight worst 8", "\\%"),
                    cell("ms whole", " ms"),
                    cell("holds", ""),
                ]
            })
            .collect();
        page += &tabular(
            "lrrrrrrrc",
            &["maze", "turns", "a frame", "step: by the 8th", "to 75\\%", "flight", "worst 8", "whole", "holds"],
            &rows,
        );
        let held = record.grind.iter().filter(|r| r.get("holds").is_some_and(|h| h == "yes")).count();
        page += &format!("Of these walks at every budget, {held} of {} hold by maud's eye.\n\n", record.grind.len());
    }
    page
}

/// The gems: what a search of each chip's knobs found for a walk.
fn gems(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let mut page = String::new();
    // The gems as the census found them: each its standing, how far searched, its best, and its gain then and now.
    if !now.gems.is_empty() {
        page += "\\section{\n## The gems\n}\n\n";
        page += "A gem is what a search of a chip's knobs found for a walk on this machine (\\emph{BAG/GEMS/}): every point \
tried kept with its time, each held to the default's bits, the best few timed again. A walk's pictures and races take \
their gem. It is found by what it depends on, the walk's arrow as the chip is given it, the chip, the machine and the \
threads; a knob it never tried is at its default there, so a knob added leaves it good, and \\emph{--gem} continues \
it, the neighbourhood of its best first. One whose walk's arrow moved is stale: its walk takes the default until it \
is searched again, from its best. \\emph{--gems} lists them; \\emph{--mine} spends a budget on the stale and the \
partial.\n\n";
        let gain_then = |g: &HashMap<String, String>| {
            then.as_ref()
                .and_then(|t| t.gems.iter().find(|b| b["walk"] == g["walk"] && b["chip"] == g["chip"]))
                .map_or("---".to_string(), |b| b["gain"].clone())
        };
        let rows: Vec<Vec<String>> = now
            .gems
            .iter()
            .map(|g| {
                vec![
                    escaped(&g["walk"]),
                    g["chip"].clone(),
                    g["standing"].clone(),
                    format!("{} of {}", g["searched"], g["of"]),
                    escaped(&g["best"]),
                    format!("{} ns", g["ns"]),
                    gain_then(g),
                    g["gain"].clone(),
                ]
            })
            .collect();
        page += &tabular("lllrlrrr", &["walk", "chip", "standing", "searched", "best", "a point", "gain then", "gain now"], &rows);
        let with = |standing: &str| now.gems.iter().filter(|g| g["standing"] == standing).count();
        let partial = now.gems.iter().filter(|g| g["standing"] == "current" && g["searched"] != g["of"]).count();
        page += &format!(
            "Of {} gems, {} are current ({partial} searched in part), {} stale, {} gone, and {} of another machine. The \
gain is how much faster than the default the best is, timed best of seven.\n\n",
            now.gems.len(),
            with("current"),
            with("stale"),
            with("gone"),
            with("elsewhere")
        );
    }
    page
}

/// Where a maze is proved to break, found while writing.
fn singularities(said: &Said) -> String {
    let now = &said.now;
    let gallery = &said.gallery;
    let mut page = String::new();
    // The gallery's singularities, as the census found them.
    if std::path::Path::new(&format!("{}/singularities.tsv", now.path)).is_file() {
        page += "\\section{\n## Singularities\n}\n\n";
        page += "Where a maze is proved to break, found while writing (\\emph{BAG/singular.bang}, \\emph{--singularities}). A \
wall's \\emph{singular points}, where it and every slope of it are nothing, so that the way it faces is no number: each \
proved by Krawczyk's step on intervals, in a box that holds exactly one point where the wall's slope is nothing, and \
said exactly where the simplest point in that box is one, checked in fractions. And where a room's Hamiltonian may \
break, as boxes: a string is a curve, not a point. These are what the walk lights as danger.\n\n";
        // The walk's own arithmetic: how far a hair is proved enough, and where it surely is not, each said from the
        // hair and f32, not by hand.
        let hair = crate::walk::HAIR;
        let edge = hair.over(crate::number::Fraction::of_f32(f32::EPSILON).expect("f32's epsilon is a fraction"));
        if let (Ok(reach), Some(edge)) = (crate::walk::hair_reach(), edge) {
            page += &format!(
                "And the walk's own arithmetic. A \\emph{{hair}}, {}/{}, is a length: how far behind a ray a surface it is \
leaving may be and still be met, and how far back along itself a ray is asked whether it comes through a door's patch. \
It is enough where f32 puts the point a step comes to within a hair of where the step says, and that is proved, by \
Erring's bound of the point, all within {reach} of the middle each way (\\emph{{BAG/steppers.bang}}). Past {edge} the gap \
between neighbouring f32s is itself a hair, and it is not; between the two nothing is proved. What a step's length is \
off by is not in it: where a ray grazes a surface a root's error has no bound, and no hair is proved there.\n\n",
                hair.parts().0,
                hair.parts().1
            );
        }
        let mazes: Vec<String> = gallery.iter().map(|m| m.name().to_string()).collect();
        let with: Vec<&HashMap<String, String>> = now.singularities.iter().collect();
        if with.is_empty() {
            page += "No maze of the gallery has a singularity.\n\n";
        } else {
            let rows: Vec<Vec<String>> = with
                .iter()
                .map(|s| {
                    vec![
                        format!("{}, {}", s["maze"], escaped(&s["name"])),
                        escaped(&s["room"]),
                        escaped(&s["singularity"]),
                        s["proved"].clone(),
                        escaped(&s["where"]),
                    ]
                })
                .collect();
            page += &tabular("llllr", &["maze", "room", "singularity", "proved", "where"], &rows);
            let sought = |s: &HashMap<String, String>| s["singularity"].starts_with("sought");
            let named: std::collections::BTreeSet<&str> = with.iter().filter(|s| !sought(s)).map(|s| s["maze"].as_str()).collect();
            let endless: std::collections::BTreeSet<&str> = with.iter().filter(|s| sought(s)).map(|s| s["maze"].as_str()).collect();
            page += &format!(
                "Of the gallery's {} mazes, {} have a singularity; every other has none: no wall singular, no Hamiltonian that may \
break. Each is sought in its room's own box; {} rooms have no end, and are sought within the box their row says, which \
is all that is said of them.\n\n",
                mazes.len(),
                named.len(),
                endless.len()
            );
        }
    }
    page
}

/// The Rust, as coalesce measures it.
fn rust(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let mut page = String::new();
    page += "\\section{\n## The Rust\n}\n\n";
    page += "The source as rust-code-analysis measures it, summed over \\emph{src/} by coalesce (\\emph{TOOLS/coalesce/}): \
its lines, its functions and closures, their cyclomatic and cognitive complexity, and the tests among them; and the \
house's marks: [adhoc], a debt, which is to stay at nothing; [domain], a sibling that knows our case beside the general \
way; [junction], where the general way is not yet joined in (contributing's words).\n\n";
    match &then {
        Some(t) => {
            let rows: Vec<Vec<String>> = now
                .rust
                .iter()
                .map(|(k, v)| {
                    let before = t.rust.iter().find(|(j, _)| j == k).map(|(_, b)| b.clone());
                    let (a, b) = (before.as_deref().and_then(number), number(v));
                    vec![
                        escaped(k),
                        before.as_deref().and_then(number).map_or(String::new(), grouped),
                        b.map_or(escaped(v), grouped),
                        change(a, b),
                    ]
                })
                .collect();
            page += &tabular("lrrr", &["stat", "then", "now", "change"], &rows);
        }
        None => {
            let rows: Vec<Vec<String>> = now.rust.iter().map(|(k, v)| vec![escaped(k), escaped(v)]).collect();
            page += &tabular("lr", &["stat", "now"], &rows);
        }
    }
    page
}

/// BAG: its texts, and the house's marks in them.
fn bag(said: &Said) -> String {
    let now = &said.now;
    let then = &said.then;
    let mut page = String::new();
    page += "\\section{\n## BAG\n}\n\n";
    page += "The texts the walk and the programs are said in, each by its lines said (not blank, not a remark), the names \
it sets, and the house's marks in its remarks.\n\n";
    {
        let mut rows: Vec<Vec<String>> = Vec::new();
        for f in &now.bag {
            let before = then.as_ref().and_then(|t| t.bag.iter().find(|b| b["file"] == f["file"]));
            let (a, b) = (before.and_then(|b| number(&b["said"])), number(&f["said"]));
            let mut row = vec![escaped(&f["file"])];
            if then.is_some() {
                row.push(a.map_or("new".into(), grouped));
            }
            row.push(b.map_or(String::new(), grouped));
            if then.is_some() {
                row.push(change(a, b));
            }
            row.push(f["names"].clone());
            let marks = ["adhoc", "domain", "junction"].map(|k| f.get(k).filter(|n| *n != "0").cloned().unwrap_or_default());
            row.extend(marks);
            rows.push(row);
        }
        page += &match then.is_some() {
            true => tabular("lrrrrrrr", &["file", "said then", "now", "change", "names", "[adhoc]", "[domain]", "[junction]"], &rows),
            false => tabular("lrrrrr", &["file", "said", "names", "[adhoc]", "[domain]", "[junction]"], &rows),
        };
    }
    // Each mark where it stands, and what it says: where a sibling knows our case, and where a general way waits.
    if !now.bag_marks.is_empty() {
        page += "Each mark where it stands, and the sentence it begins:\n\n\\begin{itemize}\n";
        for m in &now.bag_marks {
            page += &format!(
                "\\item \\textbf{{[{}]}} \\emph{{BAG/{}}}, line {}: {}.\n",
                m["mark"],
                escaped(&m["file"]),
                m["line"],
                escaped(&m["says"])
            );
        }
        page += "\\end{itemize}\n\n";
    }
    page
}

/// The gallery, each maze said in mathematics.
fn gallery(said: &Said) -> String {
    let now = &said.now;
    let gallery = &said.gallery;
    let mut page = String::new();
    page += "\\section{\n## The gallery, said in mathematics\n}\n\n";
    page += "A room is a sentence of atoms, each a polynomial kept normalized, so it is said here as the set it is. A gluing \
joins a patch of one room's surface to another's by a chart; a Hamiltonian, where a room says one, is how light bends there.\n\n";
    for (k, maze) in gallery.iter().enumerate() {
        page += &format!("\\subsection{{\n### {}\n}}\n\n", escaped(maze.name()));
        let said = maze.to_string();
        let rooms: Vec<&str> = said.lines().filter(|l| l.starts_with("room ")).collect();
        page += "\\begin{itemize}\n";
        for room in &rooms {
            let (head, sentence) = room.trim_start_matches("room ").split_once(':').unwrap_or((room, ""));
            page += &format!("\\item \\textbf{{{}}}: $\\{{\\, x : {} \\,\\}}$\n", escaped(head.trim()), math(sentence.trim()));
        }
        page += "\\end{itemize}\n\n";
        for hamiltonian in said.lines().filter(|l| l.starts_with("hamiltonian ")) {
            page += &format!("{}\n", hamiltonian_math(hamiltonian));
        }
        let glued: Vec<&str> = said.lines().filter(|l| l.starts_with("glue ")).collect();
        if !glued.is_empty() {
            page += "\\begin{verbatim}\n";
            for line in glued {
                page += &format!("{line}\n");
            }
            page += "\\end{verbatim}\n\n";
        }
        if let Some(walk) = now.walk(&(k + 1).to_string(), "1").filter(|w| written(w)) {
            let number = |column: &str| walk[column].parse::<f64>().unwrap_or(f64::NAN);
            let went = crate::mazes::Went {
                mean: number("mean steps"),
                most: number("most steps") as f32,
                unended: number("unended") as usize,
                rays: number("rays") as usize,
            };
            page += &format!("Walked by leaps, a step is {} operations, and {}.\n\n", grouped(number("step")), escaped(&went.said()));
        }
    }
    page
}

/// The appendix, from git: the edits since the last commit.
fn appendix() -> String {
    let mut page = String::from("\\section{\n## Appendix: the edits since the last commit\n}\n\n");
    let [numstat, others] = GIT;
    let (numstat, untracked) = (git(numstat), git(others));
    if numstat.trim().is_empty() && untracked.trim().is_empty() {
        page += "None: the tree is its last commit, but for the gate's own page and the census's records.\n";
        return page;
    }
    page += "Each file edited since the last commit, but the gate's own page and the census's records, which the gate \
writes: lines added and taken away. A file new to git is counted whole.\n\n";
    let mut rows: Vec<Vec<String>> = Vec::new();
    let (mut added, mut taken) = (0u64, 0u64);
    for line in numstat.lines() {
        let cells: Vec<&str> = line.split('\t').collect();
        if let [a, t, file] = cells[..] {
            let (a, t) = (a.parse().unwrap_or(0u64), t.parse().unwrap_or(0u64));
            (added, taken) = (added + a, taken + t);
            rows.push(vec![format!("\\emph{{{}}}", escaped(file)), format!("+{a}"), format!("$-${t}")]);
        }
    }
    for file in untracked.lines() {
        let n = std::fs::read_to_string(file).map_or(0, |t| t.lines().count() as u64);
        added += n;
        rows.push(vec![format!("\\emph{{{}}}, new", escaped(file)), format!("+{n}"), "$-$0".into()]);
    }
    rows.push(vec!["\\textbf{in all}".into(), format!("+{added}"), format!("$-${taken}")]);
    page += &tabular("lrr", &["file", "added", "taken"], &rows);

    let files = rows.len() - 1;
    page += &format!(
        "In all, {files} file{} edited since the last commit: {added} lines added and {taken} taken away. The edits \
themselves are git's to keep (\\emph{{git diff HEAD}}).\n",
        if files == 1 { "" } else { "s" }
    );
    page
}

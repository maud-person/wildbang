//! A census as it is kept (`TOOLS/census/records/<name>/`): its tables read, and the verdict of one held to another.
//!
//! A census is everything a pass is held to at one moment, each kind of thing a table of named columns. The verdict
//! is a decision, not a page: what fails, what moved as a slice said it would, and what is only told, a finding a
//! row. The gate's page (`read::summary`) says the census and the verdict to a reader; the verdict's rows
//! (`Verdict::rows`) say it to a tool.

use std::collections::HashMap;

/// A table's rows, each its cells by their column's name.
pub type Rows = Vec<HashMap<String, String>>;

/// A table, as text: its names on the first line, then a row a line, the cells tab-separated.
pub fn rows(text: &str) -> Rows {
    let mut lines = text.lines();
    let head: Vec<String> = lines.next().unwrap_or("").split('\t').map(String::from).collect();
    lines.map(|line| head.iter().cloned().zip(line.split('\t').map(String::from)).collect()).collect()
}

/// A census's table, or none where it was not taken.
fn table(record: &str, name: &str) -> Rows {
    std::fs::read_to_string(format!("{record}/{name}")).map_or_else(|_| Vec::new(), |text| rows(&text))
}

/// A census record, read.
#[derive(Default)]
pub struct Record {
    pub name: String,
    pub path: String,
    pub machine: HashMap<String, String>,
    pub checks: Rows,
    pub walks: Rows,
    pub pictures: Rows,
    pub programs: Rows,
    pub bag: Rows,
    pub race: Rows,
    pub grind: Rows,
    pub gems: Rows,
    pub singularities: Rows,
    pub bag_marks: Rows,
    /// rust-code-analysis's measures of `src/` as coalesce sums them: each stat and its number.
    pub rust: Vec<(String, String)>,
}

impl Record {
    pub fn read(name: &str) -> Result<Record, String> {
        let path = format!("TOOLS/census/records/{name}");
        if !std::path::Path::new(&path).is_dir() {
            return Err(format!("{path}: no census is kept under that name (TOOLS/census/records/)"));
        }
        let machine = std::fs::read_to_string(format!("{path}/machine.txt"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once(' ').map(|(k, v)| (k.to_string(), v.trim().to_string())))
            .collect();
        let rust = std::fs::read_to_string(format!("{path}/rust.txt"))
            .unwrap_or_default()
            .lines()
            .filter(|l| l.starts_with("| ") && !l.starts_with("| stat"))
            .filter_map(|l| {
                let cells: Vec<&str> = l.split('|').map(str::trim).collect();
                (cells.len() > 2).then(|| (cells[1].to_string(), cells[2].to_string()))
            })
            .collect();
        Ok(Record {
            name: name.to_string(),
            machine,
            checks: table(&path, "checks.tsv"),
            walks: table(&path, "walks.tsv"),
            pictures: table(&path, "pictures.tsv"),
            programs: table(&path, "programs.tsv"),
            bag: table(&path, "bag.tsv"),
            race: table(&path, "race.tsv"),
            grind: table(&path, "grind.tsv"),
            gems: table(&path, "gems.tsv"),
            singularities: table(&path, "singularities.tsv"),
            bag_marks: table(&path, "bag-marks.tsv"),
            rust,
            path,
        })
    }

    pub fn walk(&self, maze: &str, weave: &str) -> Option<&HashMap<String, String>> {
        self.walks.iter().find(|w| w["maze"] == maze && w["weave"] == weave)
    }

    pub fn picture(&self, maze: &str, weave: &str) -> Option<&HashMap<String, String>> {
        self.pictures.iter().find(|p| p["maze"] == maze && p["weave"] == weave)
    }

    /// One of a walk's numbers, by its column's name (`mazes::FACTS`), for each walk; nothing where one has none.
    fn each(&self, column: &str) -> Option<Vec<f64>> {
        self.walks.iter().map(|w| w.get(column).and_then(|n| n.parse().ok())).collect::<Option<Vec<f64>>>().filter(|n| !n.is_empty())
    }

    /// The sum over its walks of one of their numbers, where every walk has it.
    pub fn total(&self, column: &str) -> Option<f64> {
        self.each(column).map(|n| n.iter().sum())
    }

    /// The mean over its walks of one of their numbers, where every walk has it.
    pub fn mean(&self, column: &str) -> Option<f64> {
        self.each(column).map(|n| n.iter().sum::<f64>() / n.len() as f64)
    }
}

/// Whether a walk of a census was written, as its row says; a census that does not say is taken to say no.
pub fn written(walk: &HashMap<String, String>) -> bool {
    walk.get("written").is_some_and(|w| w == "yes")
}

/// What a slice says it means to move: walks, `maze/weave`, or a whole maze, `maze`, or `all`.
fn expected(expect: Option<&str>, maze: &str, weave: &str) -> bool {
    expect.is_some_and(|e| e.split(',').map(str::trim).any(|w| w == "all" || w == maze || w == format!("{maze}/{weave}")))
}

/// How a finding stands: it fails the gate; it moved, and a slice said it would; or it is told, and fails nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Fails,
    AsSaid,
    Told,
}

/// What a finding is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// A check that does not hold, by its name.
    Check,
    /// A walk the census held to had, and this one has not.
    Gone,
    /// A walk written then, refused now, and why.
    Refused,
    /// A walk's three arrows as said: a slice may say a walk anew and draw the same, so this is only told.
    Arrows,
    /// A walk's drawn arrow, what a chip is given: it moving is a change of meaning.
    Drawn,
    /// What is written for a chip to run a walk: it may be written anew and draw the same, so this is only told.
    Kernels,
    /// A walk's picture, the card's or the reference's.
    Picture,
    /// What a slice said it means to move.
    Expected,
    /// The gems, so many stale and so many searched only in part.
    Gems { stale: usize, partial: usize },
}

impl What {
    /// Its name in a row of the verdict.
    pub fn name(self) -> &'static str {
        match self {
            What::Check => "check",
            What::Gone => "walk gone",
            What::Refused => "walk refused",
            What::Arrows => "three arrows",
            What::Drawn => "drawn arrow",
            What::Kernels => "kernels",
            What::Picture => "picture",
            What::Expected => "said to move",
            What::Gems { .. } => "gems",
        }
    }
}

/// One thing the gate found: how it stands, what it is of, the walk it is of where it is of one, and what was said
/// of it (a check's name, why a walk is refused, what a slice said would move).
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub standing: Standing,
    pub what: What,
    pub walk: Option<(String, String)>,
    pub said: String,
}

/// The gate's verdict on a census, held to another where one is given: its findings, in the order the page says them.
pub struct Verdict {
    pub findings: Vec<Finding>,
    /// How many walks the census held to had: what moved is counted against them.
    pub then_walks: usize,
}

/// The names of a verdict's rows, in the order a row gives them.
pub const VERDICT: &str = "standing\twhat\tmaze\tweave\tsaid";

impl Verdict {
    /// The verdict on `now`, held to `then` where it is given, a slice having said it means to move `expect`.
    pub fn of(now: &Record, then: Option<&Record>, expect: Option<&str>) -> Verdict {
        let mut findings = Vec::new();
        let mut found = |standing, what, walk: Option<(&String, &String)>, said: &str| {
            findings.push(Finding { standing, what, walk: walk.map(|(m, k)| (m.clone(), k.clone())), said: said.to_string() });
        };
        for c in now.checks.iter().filter(|c| c["held"] != "yes") {
            found(Standing::Fails, What::Check, None, &c["check"]);
        }
        let mut moved: Vec<(What, (&String, &String))> = Vec::new();
        if let Some(then) = then {
            for w in &then.walks {
                let walk = (&w["maze"], &w["weave"]);
                match now.walk(walk.0, walk.1) {
                    None => found(Standing::Fails, What::Gone, Some(walk), ""),
                    Some(n) if !written(n) && written(w) => {
                        found(Standing::Fails, What::Refused, Some(walk), n.get("refused").map_or("", String::as_str))
                    }
                    Some(n) => {
                        if n["digest"] != w["digest"] {
                            moved.push((What::Arrows, walk));
                        }
                        let (a, b) = (w.get("drawn").filter(|d| !d.is_empty()), n.get("drawn").filter(|d| !d.is_empty()));
                        if a.zip(b).is_some_and(|(a, b)| a != b) {
                            moved.push((What::Drawn, walk));
                        }
                        if ["5800 kernel", "3080 kernel"].iter().any(|chip| w.get(*chip) != n.get(*chip)) {
                            moved.push((What::Kernels, walk));
                        }
                    }
                }
            }
            for p in &now.pictures {
                let walk = (&p["maze"], &p["weave"]);
                if let Some(q) = then.picture(walk.0, walk.1)
                    && (q["card"] != p["card"] || q["reference"] != p["reference"])
                {
                    moved.push((What::Picture, walk));
                }
            }
            // What changes what is drawn fails unless it was said to move; the rest is told.
            for what in [What::Drawn, What::Picture, What::Arrows, What::Kernels] {
                for &(_, walk) in moved.iter().filter(|(w, _)| *w == what) {
                    let standing = match what {
                        What::Drawn | What::Picture if expected(expect, walk.0, walk.1) => Standing::AsSaid,
                        What::Drawn | What::Picture => Standing::Fails,
                        _ => Standing::Told,
                    };
                    found(standing, what, Some(walk), "");
                }
            }
            if let Some(e) = expect {
                found(Standing::Told, What::Expected, None, e);
            }
        }
        let stale = now.gems.iter().filter(|g| g["standing"] == "stale").count();
        let partial = now.gems.iter().filter(|g| g["standing"] == "current" && g["searched"] != g["of"]).count();
        if stale + partial > 0 {
            found(Standing::Told, What::Gems { stale, partial }, None, "");
        }
        Verdict { findings, then_walks: then.map_or(0, |t| t.walks.len()) }
    }

    /// Whether the gate holds: nothing fails.
    pub fn holds(&self) -> bool {
        self.findings.iter().all(|f| f.standing != Standing::Fails)
    }

    /// Its findings that stand so, of so, in order.
    pub fn found(&self, standing: Standing, what: impl Fn(What) -> bool) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(move |f| f.standing == standing && what(f.what))
    }

    /// As a tool reads it: `VERDICT`, then a finding a row.
    pub fn rows(&self) -> String {
        let standing = |s: Standing| match s {
            Standing::Fails => "fails",
            Standing::AsSaid => "as said",
            Standing::Told => "told",
        };
        let rows = self.findings.iter().map(|f| {
            let (maze, weave) = f.walk.clone().unwrap_or_default();
            let said = match f.what {
                What::Gems { stale, partial } => format!("{stale} stale, {partial} searched in part"),
                _ => f.said.replace(['\t', '\n'], " "),
            };
            format!("{}\t{}\t{maze}\t{weave}\t{said}\n", standing(f.standing), f.what.name())
        });
        std::iter::once(format!("{VERDICT}\n")).chain(rows).collect()
    }
}

#[cfg(test)]
mod tests {
    //! The verdict, held: what fails, what moved as said, what is only told.

    use super::*;

    const WALKS: &str = "maze\tweave\twritten\trefused\tdigest\tdrawn\t5800 kernel\t3080 kernel";

    /// A census of walks and their pictures, each walk `maze weave written digest drawn kernel`, each picture `maze
    /// weave card reference`, and its checks, `check held`.
    fn census(walks: &[&str], pictures: &[&str], checks: &[&str]) -> Record {
        let walks: Vec<String> = walks
            .iter()
            .map(|w| {
                let c: Vec<&str> = w.split(' ').collect();
                format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    c[0],
                    c[1],
                    c[2],
                    if c[2] == "yes" { "" } else { "a reason" },
                    c[3],
                    c[4],
                    c[5],
                    c[5]
                )
            })
            .collect();
        let table = |head: &str, lines: Vec<String>| rows(&std::iter::once(head.to_string()).chain(lines).collect::<Vec<_>>().join("\n"));
        Record {
            walks: table(WALKS, walks),
            pictures: table("maze\tweave\tcard\treference", pictures.iter().map(|p| p.replace(' ', "\t")).collect()),
            checks: table("check\theld", checks.iter().map(|c| c.replace(' ', "\t")).collect()),
            ..Record::default()
        }
    }

    fn standing(verdict: &Verdict) -> Vec<(Standing, &'static str, String)> {
        let walk = |f: &Finding| f.walk.as_ref().map_or(String::new(), |(m, k)| format!("{m}/{k}"));
        verdict.findings.iter().map(|f| (f.standing, f.what.name(), walk(f))).collect()
    }

    /// The gate's verdict, which nothing else holds. A census holds against itself, and finds nothing. A check that
    /// does not hold, a walk gone, a walk refused now, a drawn arrow or a picture moved unsaid: each fails, and says
    /// what. And what a slice said would move moves as said, by walk, maze or all; arrows and kernels moving are only
    /// told; what was said is told; and what was not said still fails.
    #[test]
    fn a_verdict_fails_what_fails_and_tells_what_was_said() {
        let now = census(&["1 1 yes a d k", "1 2 yes b e l"], &["1 1 c r", "1 2 c r"], &["tests yes"]);
        let verdict = Verdict::of(&now, Some(&now), None);
        assert!(verdict.holds() && verdict.findings.is_empty());

        let then = census(&["1 1 yes a d k", "1 2 yes b e l", "2 1 yes c f m", "2 2 yes g h n"], &["2 2 c r"], &[]);
        let now = census(&["1 1 yes a d k", "2 1 no c f m", "2 2 yes g H n"], &["2 2 C r"], &["tests no"]);
        let verdict = Verdict::of(&now, Some(&then), None);
        assert!(!verdict.holds());
        assert_eq!(
            standing(&verdict),
            [
                (Standing::Fails, "check", String::new()),
                (Standing::Fails, "walk gone", "1/2".into()),
                (Standing::Fails, "walk refused", "2/1".into()),
                (Standing::Fails, "drawn arrow", "2/2".into()),
                (Standing::Fails, "picture", "2/2".into()),
            ]
        );
        assert_eq!(verdict.findings[2].said, "a reason", "a refused walk says why");

        let then = census(&["1 1 yes a d k", "2 1 yes b e l"], &["1 1 c r", "2 1 c r"], &[]);
        let now = census(&["1 1 yes A D K", "2 1 yes B E l"], &["1 1 C r", "2 1 c R"], &[]);
        for expect in ["1/1,2", "1,2", "all"] {
            let verdict = Verdict::of(&now, Some(&then), Some(expect));
            assert!(verdict.holds(), "{expect}");
            assert_eq!(
                standing(&verdict),
                [
                    (Standing::AsSaid, "drawn arrow", "1/1".into()),
                    (Standing::AsSaid, "drawn arrow", "2/1".into()),
                    (Standing::AsSaid, "picture", "1/1".into()),
                    (Standing::AsSaid, "picture", "2/1".into()),
                    (Standing::Told, "three arrows", "1/1".into()),
                    (Standing::Told, "three arrows", "2/1".into()),
                    (Standing::Told, "kernels", "1/1".into()),
                    (Standing::Told, "said to move", String::new()),
                ],
                "{expect}"
            );
        }
        let verdict = Verdict::of(&now, Some(&then), Some("1"));
        assert_eq!(verdict.found(Standing::Fails, |_| true).count(), 2, "maze 2's drawn arrow and picture were not said");
    }
}

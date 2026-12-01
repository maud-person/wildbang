//! A page that says how it is made. A `.bangex.md` whose first line is a recipe,
//!
//! ```text
//! % recipe: --gate-summary-to-bangex-md GATE --against BASELINE
//! % inputs: 6c1f0a93d2b4e817
//! ```
//!
//! names one of wildbang's own generators and its arguments, and its second line a key: a hash of everything the
//! recipe reads, as it was when the page was written. Opened in the reader, the key is taken again. The same, the
//! page is read as written; else it is read from a memo kept under its key (`$XDG_CACHE_HOME`, or `~/.cache`, then
//! `wildbang/bangex/`), or written afresh, in this process, and kept there. The file itself is never written over,
//! so opening a page never moves git; `TOOLS/gate/gate.sh` writes it, and its key with it.
//!
//! Only wildbang's own generators are run, each named here with the arguments it takes: a page read never runs
//! anything else, and never a shell. What a recipe reads is said beside it (`inputs`), and the key is of all of it:
//! the binary that writes the page (its size and when it was built, which stand for every text compiled into it, the
//! gallery and BAG among them), the recipe, every file of the census records it reads and the sentinels, and the
//! git it says in its appendix (the diff, the files new to git). A recipe that cannot run
//! (a record not here, say) leaves the page as written, and says why.

use std::hash::{Hash, Hasher};
use std::path::Path;

/// What the reader did with a page's recipe.
#[derive(Clone, Debug, PartialEq)]
pub enum Made {
    /// Its inputs are as they were when it was written: read as written.
    AsWritten,
    /// Its inputs moved, and a memo of it written from them was kept: read from that.
    Memo,
    /// Its inputs moved, and it was written afresh, and kept as a memo.
    Afresh,
    /// Its recipe could not be run: read as written. Why.
    Stale(String),
}

impl Made {
    /// As the reader says it, after the page's name.
    pub fn said(&self) -> String {
        match self {
            Made::AsWritten => "read as written, its inputs unmoved".into(),
            Made::Memo => "read from its memo, its inputs moved".into(),
            Made::Afresh => "written afresh, its inputs moved".into(),
            Made::Stale(why) => format!("read as written, its recipe could not run: {why}"),
        }
    }
}

/// A generator of wildbang's a recipe may name, and what it was given.
enum Recipe {
    /// `--gate-summary-to-bangex-md NAME [--against NAME] [--expect WALKS]`
    Gate { name: String, against: Option<String>, expect: Option<String> },
}

impl Recipe {
    /// A recipe said as arguments, if it is one of the generators a page may name, with the arguments it takes.
    fn of(args: &[String]) -> Result<Recipe, String> {
        let [mode, name, rest @ ..] = args else { return Err("a recipe names a generator and what it is given".into()) };
        if mode != "--gate-summary-to-bangex-md" {
            return Err(format!("{mode} is not a generator a page may name (only --gate-summary-to-bangex-md)"));
        }
        let (mut against, mut expect) = (None, None);
        for pair in rest.chunks(2) {
            match pair {
                [flag, value] if flag == "--against" => against = Some(value.clone()),
                [flag, value] if flag == "--expect" => expect = Some(value.clone()),
                _ => return Err(format!("{} is not given to --gate-summary-to-bangex-md", pair.join(" "))),
            }
        }
        let safe = |n: &String| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c)) && n != "..";
        if !safe(name) || against.as_ref().is_some_and(|a| !safe(a)) {
            return Err("a census is named by letters, digits, - _ and .".into());
        }
        Ok(Recipe::Gate { name: name.clone(), against, expect })
    }

    /// The page, written.
    fn written(&self) -> Result<String, String> {
        match self {
            Recipe::Gate { name, against, expect } => {
                let (page, _) = super::summary::told(name, against.as_deref(), expect.as_deref())?;
                Ok(page)
            }
        }
    }

    /// Everything it reads, said into a hash: the files it reads, and the git it says.
    fn inputs(&self, hasher: &mut impl Hasher) {
        match self {
            Recipe::Gate { name, against, .. } => {
                for record in std::iter::once(name).chain(against) {
                    files(Path::new(&format!("TOOLS/census/records/{record}")), hasher);
                }
                files(Path::new("TOOLS/census/SENTINELS"), hasher);
                for args in super::summary::GIT.iter() {
                    let said = super::summary::git(args);
                    said.hash(hasher);
                    // A file new to git is counted whole, so it is read too.
                    if args.contains(&"--others") {
                        for file in said.lines() {
                            files(Path::new(file), hasher);
                        }
                    }
                }
            }
        }
    }
}

/// Every file at a path, its name and its bytes, in order: a directory's files and those under it.
fn files(path: &Path, hasher: &mut impl Hasher) {
    path.to_string_lossy().hash(hasher);
    if path.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(path).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        entries.sort();
        entries.iter().for_each(|entry| files(entry, hasher));
    } else {
        std::fs::read(path).ok().hash(hasher);
    }
}

/// The key of a recipe's inputs as they are now: the binary, the recipe, and everything it reads.
fn key(args: &[String], recipe: &Recipe) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    let binary = std::env::current_exe().and_then(std::fs::metadata);
    binary.as_ref().map(|m| m.len()).ok().hash(&mut hasher);
    binary.ok().and_then(|m| m.modified().ok()).hash(&mut hasher);
    args.hash(&mut hasher);
    recipe.inputs(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The two lines a page written by a recipe begins with: the recipe, and the key of its inputs as they are now.
pub fn head(args: &[String]) -> Result<String, String> {
    let recipe = Recipe::of(args)?;
    Ok(format!("% recipe: {}\n% inputs: {}\n", args.join(" "), key(args, &recipe)))
}

/// Where memos are kept.
fn memos() -> Option<std::path::PathBuf> {
    let cache = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache")))?;
    Some(cache.join("wildbang").join("bangex"))
}

/// A page as it is to be read: where its first line is a recipe and its inputs have moved since it was written,
/// from a memo or written afresh; else as it is. What was done, where it has a recipe.
pub fn fresh(text: String) -> (String, Option<Made>) {
    fresh_among(text, memos())
}

/// As `fresh`, its memos kept in a directory given, or nowhere.
fn fresh_among(text: String, memos: Option<std::path::PathBuf>) -> (String, Option<Made>) {
    let mut lines = text.lines();
    let Some(said) = lines.next().and_then(|l| l.strip_prefix("% recipe:")) else { return (text, None) };
    let args: Vec<String> = said.split_whitespace().map(String::from).collect();
    let recipe = match Recipe::of(&args) {
        Ok(recipe) => recipe,
        Err(why) => return (text, Some(Made::Stale(why))),
    };
    let was = lines.next().and_then(|l| l.strip_prefix("% inputs:")).map(str::trim).unwrap_or("");
    let now = key(&args, &recipe);
    if now == was {
        return (text, Some(Made::AsWritten));
    }
    let memo = memos.map(|dir| dir.join(format!("{now}.bangex.md")));
    if let Some(kept) = memo.as_ref().and_then(|m| std::fs::read_to_string(m).ok()) {
        return (kept, Some(Made::Memo));
    }
    match recipe.written() {
        Ok(page) => {
            let page = format!("% recipe: {}\n% inputs: {now}\n{page}", args.join(" "));
            if let Some(memo) = memo {
                // A memo not kept is written afresh again next time: nothing is lost but the time.
                let _ = memo.parent().map(std::fs::create_dir_all).transpose().and_then(|_| std::fs::write(&memo, &page));
            }
            (page, Some(Made::Afresh))
        }
        Err(why) => (text, Some(Made::Stale(why))),
    }
}

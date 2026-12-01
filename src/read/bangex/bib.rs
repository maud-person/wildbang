//! A `.bib` file, BibTeX's own form, read and set as LaTeX: what a page's `\bibliography{…}` lists.
//!
//! ```text
//! @book{sicp,
//!   author    = {Harold Abelson and Gerald Jay Sussman and Julie Sussman},
//!   title     = {Structure and Interpretation of Computer Programs},
//!   edition   = {2}, publisher = {MIT Press}, year = {1996},
//!   file      = {references/sicp},
//! }
//! ```
//!
//! An entry is a kind (`book`, `article`, `manual`, `inproceedings`, `incollection`, `phdthesis`, `techreport`,
//! `misc`, `online`), a key, and fields between braces, each `name = {value}`, `"value"` or a bare number. `@comment`, `@string` and
//! `@preamble` are passed over. What is read here is what BibTeX's plain styles set: the authors (or editors, or the
//! organization), the title, where it was published, and the year; then a note, the work's place on the shelf
//! (`file`, a path under `references/`) and, where an entry says `checked = {no}`, a dagger: entered from memory, not
//! from its own pages. A value is LaTeX: a command and its argument are kept; any other brace is BibTeX's own and is
//! dropped; a URL or a path is set with LaTeX's signs escaped.

use std::collections::BTreeMap;

use super::latex::group;

/// An entry of a `.bib` file: its kind, its key, and its fields by name (in lower case).
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub kind: String,
    pub key: String,
    pub fields: BTreeMap<String, String>,
}

/// A `.bib` text read as its entries, in order; what is not an entry, between them, is passed over.
pub fn read(text: &str) -> Vec<Entry> {
    let chars: Vec<char> = text.chars().collect();
    let mut entries = Vec::new();
    let mut k = 0;
    while let Some(at) = (k..chars.len()).find(|&j| chars[j] == '@') {
        let mut j = at + 1;
        while j < chars.len() && chars[j].is_alphanumeric() {
            j += 1;
        }
        let kind: String = chars[at + 1..j].iter().collect::<String>().to_lowercase();
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        let Some((body, end)) = group(&chars, j) else {
            k = j;
            continue;
        };
        k = end;
        if matches!(kind.as_str(), "comment" | "string" | "preamble") {
            continue;
        }
        let body: Vec<char> = body.chars().collect();
        let Some(comma) = body.iter().position(|&c| c == ',') else { continue };
        let key: String = body[..comma].iter().collect::<String>().trim().to_string();
        entries.push(Entry { kind, key, fields: fields(&body[comma + 1..]) });
    }
    entries
}

/// An entry's fields: `name = value`, split by commas outside any value.
fn fields(body: &[char]) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    let mut k = 0;
    loop {
        while k < body.len() && (body[k].is_whitespace() || body[k] == ',') {
            k += 1;
        }
        let Some(equals) = (k..body.len()).find(|&j| body[j] == '=') else { break };
        let name: String = body[k..equals].iter().collect::<String>().trim().to_lowercase();
        let mut j = equals + 1;
        while j < body.len() && body[j].is_whitespace() {
            j += 1;
        }
        let (value, after) = match body.get(j) {
            Some('{') => group(body, j).unwrap_or_else(|| (body[j + 1..].iter().collect(), body.len())),
            Some('"') => {
                let end = (j + 1..body.len()).find(|&e| body[e] == '"').unwrap_or(body.len());
                (body[j + 1..end].iter().collect::<String>(), end + 1)
            }
            _ => {
                let end = (j..body.len()).find(|&e| body[e] == ',').unwrap_or(body.len());
                (body[j..end].iter().collect::<String>(), end)
            }
        };
        if !name.is_empty() {
            fields.insert(name, value.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        k = after;
    }
    fields
}

/// A value as LaTeX: a command and its group kept, any other brace (BibTeX's, keeping a word's case) dropped.
fn latex(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut said = String::new();
    let mut k = 0;
    while k < chars.len() {
        let c = chars[k];
        if c == '\\' && chars.get(k + 1).is_some_and(|n| n.is_ascii_alphabetic()) {
            let mut j = k + 1;
            while j < chars.len() && chars[j].is_ascii_alphabetic() {
                j += 1;
            }
            if let Some((_, after)) = group(&chars, j) {
                j = after;
            }
            said.extend(&chars[k..j]);
            k = j;
            continue;
        }
        if c == '\\' && k + 1 < chars.len() {
            said.extend(&chars[k..k + 2]);
            k += 2;
            continue;
        }
        if c != '{' && c != '}' {
            said.push(c);
        }
        k += 1;
    }
    said
}

/// A URL or a path, its LaTeX signs escaped so that it is set as it is.
fn escaped(value: &str) -> String {
    value.chars().map(|c| if "%#&_$".contains(c) { format!("\\{c}") } else { c.to_string() }).collect()
}

/// Names joined as a sentence says them: "A", "A and B", "A, B and C".
fn names(said: &str) -> String {
    let names: Vec<String> = said.split(" and ").map(|n| latex(n.trim())).collect();
    match names.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// An entry set as LaTeX, as BibTeX's plain styles set it: who, what, where, when; then its note, its place on the
/// shelf, and a dagger where it was entered from memory.
pub fn set(entry: &Entry) -> String {
    let field = |name: &str| entry.fields.get(name).map(|v| latex(v)).filter(|v| !v.is_empty());
    let who = match (entry.fields.get("author"), entry.fields.get("editor")) {
        (Some(authors), _) => Some(names(authors)),
        (None, Some(editors)) => Some(format!("{} (ed.)", names(editors))),
        _ => field("organization").or_else(|| field("institution")),
    };
    let title = field("title").unwrap_or_else(|| entry.key.clone());
    let quoted = matches!(entry.kind.as_str(), "article" | "inproceedings" | "incollection");
    let mut parts: Vec<String> = Vec::new();
    if let Some(who) = who {
        parts.push(who);
    }
    let mut what = if quoted { title } else { format!("\\emph{{{title}}}") };
    if let Some(edition) = field("edition") {
        what += &format!(", edition {edition}");
    }
    if let Some(version) = field("version") {
        what += &format!(", version {version}");
    }
    if let Some(number) = field("number").filter(|_| entry.kind == "manual" || entry.kind == "techreport") {
        what += &format!(", no. {number}");
    }
    parts.push(what);
    let mut place: Vec<String> = Vec::new();
    if quoted && let Some(within) = field("journal").or_else(|| field("booktitle")) {
        let mut within = format!("{}\\emph{{{within}}}", if entry.kind == "article" { "" } else { "In " });
        if let Some(volume) = field("volume") {
            within += &format!(" {volume}");
            if let Some(number) = field("number") {
                within += &format!("({number})");
            }
        }
        if let Some(pages) = field("pages") {
            within += &format!(", pages {pages}");
        }
        place.push(within);
    }
    if entry.kind == "phdthesis" {
        place.push("PhD thesis".into());
    }
    for name in ["publisher", "school", "institution", "howpublished"] {
        if let Some(value) = field(name) {
            place.push(value);
        }
    }
    if entry.kind == "manual"
        && let Some(organization) = field("organization").filter(|o| !parts[0].contains(o.as_str()))
    {
        place.push(organization);
    }
    let when = [field("month"), field("year")].into_iter().flatten().collect::<Vec<_>>().join(" ");
    if !when.is_empty() {
        place.push(when);
    }
    if !place.is_empty() {
        parts.push(place.join(", "));
    }
    let mut said = parts.join(". ") + ".";
    if let Some(note) = field("note") {
        said += &format!(" {note}.");
    }
    if let Some(url) = entry.fields.get("url") {
        said += &format!(" \\texttt{{{}}}.", escaped(url));
    }
    if let Some(file) = entry.fields.get("file") {
        said += &format!(" On the shelf: \\texttt{{{}}}.", escaped(file));
    }
    if entry.fields.get("checked").is_some_and(|c| c.trim() == "no") {
        said += " \\dag{}";
    }
    said
}

//! LaTeX's text, a little of it: a group between braces, a command's name, a line of text as runs, and the one walk
//! through a text that every pass of the reader goes by (`walked`).

use crate::read::page::{Run, Style};

/// The marks a formula is kept between inside a run of text, until it is set.
pub const OPEN: char = '\u{e000}';
pub const SHUT: char = '\u{e001}';

/// Signs said by a command's name, each with or without a `{}` after it.
const SIGNS: [(&str, char); 9] = [
    ("S", '§'),
    ("P", '¶'),
    ("textless", '<'),
    ("textgreater", '>'),
    ("ldots", '…'),
    ("dag", '†'),
    ("copyright", '©'),
    ("textbar", '|'),
    ("textbackslash", '\\'),
];

/// The text of a group that begins at `at` with `{`, to its matching `}`, and where after it reading goes on.
pub fn group(chars: &[char], at: usize) -> Option<(String, usize)> {
    if chars.get(at) != Some(&'{') {
        return None;
    }
    let (mut depth, mut k) = (0usize, at);
    while k < chars.len() {
        match chars[k] {
            '\\' => k += 1,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((chars[at + 1..k].iter().collect(), k + 1));
                }
            }
            _ => {}
        }
        k += 1;
    }
    None
}

/// A command's name, its letters after a backslash at `at`, and where it ends.
pub fn command(chars: &[char], at: usize) -> (String, usize) {
    let name: String = chars[at + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
    let end = at + 1 + name.chars().count();
    (name, end)
}

/// Where an environment begun before `from` ends: past its `\end{env}`, or at the text's end.
pub fn ended(chars: &[char], env: &str, from: usize) -> (usize, usize) {
    let ending: Vec<char> = format!("\\end{{{env}}}").chars().collect();
    let close = (from..chars.len()).find(|&j| chars[j..].starts_with(&ending)).unwrap_or(chars.len());
    (close, (close + ending.len()).min(chars.len()))
}

/// A heading's text as a markdown reader would see it too: `\section{` on one line, `## Name` on the next and `}` on
/// the one after, so that an editor that colours markdown colours the headings; the `#`s are its, and are dropped.
pub fn unmarked(text: &str) -> String {
    text.trim().trim_start_matches('#').trim().to_string()
}

/// What a walk hands each command it meets: its name, the text, and where its name ends. It says what to write in its
/// place and where to go on from; or nothing, to keep it as written and go on past its name.
pub type Met<'a> = dyn FnMut(&str, &[char], usize) -> Option<(String, usize)> + 'a;

/// A text walked through, kept as it is written but where `met` says what to write in a command's place. A remark,
/// and what is kept as written (a verbatim or a bang block), is passed over whole. Every pass over a page before it is
/// read is this walk (`book`).
pub fn walked(text: &str, met: &mut Met) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut said = String::new();
    let mut k = 0;
    while k < chars.len() {
        let escaped = chars[..k].iter().rev().take_while(|&&b| b == '\\').count() % 2 == 1;
        let to = match chars[k] {
            '%' if !escaped => (k..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len()),
            '\\' if chars.get(k + 1).is_some_and(|n| n.is_ascii_alphabetic()) => {
                let (name, end) = command(&chars, k);
                match group(&chars, end) {
                    Some((env, after)) if name == "begin" && (env == "verbatim" || env == "bang") => ended(&chars, &env, after).1,
                    _ => match met(&name, &chars, end) {
                        Some((written, after)) => {
                            said += &written;
                            k = after;
                            continue;
                        }
                        None => end,
                    },
                }
            }
            _ => k + 1,
        };
        said.extend(&chars[k..to]);
        k = to;
    }
    said
}

/// Text read as runs: `\textbf`, `\emph`, `\textit` and the signs; a line broken said as a `\n`; a formula kept
/// whole between `OPEN` and `SHUT`, to be laid out as one word; anything else kept as written.
pub fn inline(text: &str) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    set_inline(&text.chars().collect::<Vec<_>>(), Style::Plain, true, &mut runs);
    runs
}

/// Paragraphs, split at a blank line, each as runs.
pub fn paragraphs(text: &str) -> Vec<Vec<Run>> {
    text.split("\n\n")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| inline(&p.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect()
}

fn push(runs: &mut Vec<Run>, c: char, style: Style) {
    match runs.last_mut() {
        Some(last) if last.style == style => last.text.push(c),
        _ => runs.push(Run { text: c.to_string(), style }),
    }
}

/// Text set as runs in a style, its dashes and quotes joined (`--` an en dash, ``` `` ``` an opening quote), unless it is
/// typewriter's, whose faces join nothing.
fn set_inline(chars: &[char], style: Style, joined: bool, runs: &mut Vec<Run>) {
    let mut k = 0;
    while k < chars.len() {
        let (c, next) = (chars[k], chars.get(k + 1).copied());
        // A group a command styles, read in that style.
        if c == '\\' {
            let (name, end) = command(chars, k);
            if let (Some(inner), Some((text, after))) = (styled(&name, style), group(chars, end)) {
                set_inline(&text.chars().collect::<Vec<_>>(), inner, joined && name != "texttt", runs);
                k = after;
                continue;
            }
        }
        // A formula, kept whole between two marks, to be laid out as one word.
        if c == '$'
            && let Some(close) = chars[k + 1..].iter().position(|&c| c == '$')
        {
            [OPEN].iter().chain(&chars[k + 1..k + 1 + close]).chain(&[SHUT]).for_each(|&c| push(runs, c, style));
            k += close + 2;
            continue;
        }
        // Anything else: what it is set as, if anything, and how many characters it takes.
        let (said, took) = match c {
            '%' => (None, (k..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len()) - k),
            '\\' if next == Some('\\') => (Some('\n'), 2),
            '\\' if next.is_some_and(|n| "&%$#_{}".contains(n)) => (next, 2),
            '\\' => {
                let (name, end) = command(chars, k);
                match SIGNS.iter().find(|(said, _)| *said == name) {
                    // `\S{}` and `\S ` take nothing more.
                    Some(&(_, sign)) => (Some(sign), end - k + if chars[end..].starts_with(&['{', '}']) { 2 } else { 0 }),
                    // Kept as written.
                    None => (Some('\\'), 1),
                }
            }
            // Bare braces group, and are not seen: `-{}-` is two hyphens, not a dash.
            '{' | '}' => (None, 1),
            '~' => (Some('\u{a0}'), 1),
            '-' if joined && next == Some('-') && chars.get(k + 2) == Some(&'-') => (Some('—'), 3),
            '-' if joined && next == Some('-') => (Some('–'), 2),
            '`' if joined && next == Some('`') => (Some('“'), 2),
            '\'' if joined && next == Some('\'') => (Some('”'), 2),
            c if c.is_whitespace() => (Some(' '), 1),
            c => (Some(c), 1),
        };
        if let Some(c) = said {
            push(runs, c, style);
        }
        k += took;
    }
}

/// The style a command sets its group in: bold, italic, or (`\texttt`, there being no mono in a line of roman yet)
/// the style it is already in.
fn styled(name: &str, style: Style) -> Option<Style> {
    match name {
        "textbf" => Some(Style::Bold),
        "emph" | "textit" => Some(Style::Italic),
        "texttt" | "textrm" | "text" | "mbox" => Some(style),
        _ => None,
    }
}

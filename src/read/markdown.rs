//! The reduced reader: a markdown text read as the blocks a page is set from (`bangex::Block`), the little of markdown
//! a page needs and nothing more.
//!
//! A heading is `#` to `######` and a space; an item is `-`, `*` or `+`, or a number and `.` or `)`, and a space, its
//! depth by its indent; a quote is `>`, read as an item whose marker is `>`; a fence is from a line of three
//! backticks to the next; a table is a run of lines beginning `|`; a rule is three or more of one of `-`, `*`, `_`;
//! everything else, between blank lines, is a paragraph. Inside a heading, an item or a paragraph only `**…**` is
//! read, as bold; every other mark is kept as written. A fence and a table are kept whole, line for line.
//!
//! A heading is unnumbered: `#` a chapter's, `##` a section's, deeper a subsection's. Items in a row are one list,
//! `-`, `*` and `+` bulleted. Reading never fails: an unclosed fence runs to the end, an unclosed `**` is kept as two
//! stars, and an empty text is no blocks.

use super::bangex::Block;
use super::page::{Run, Style};

/// A text read as blocks.
pub fn read(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut k = 0;
    while k < lines.len() {
        let line = lines[k];
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            k += 1;
        } else if trimmed.starts_with("```") || trimmed.starts_with('|') {
            // Kept as written: a fence, to the line that closes it; a table, its run of lines.
            let fence = trimmed.starts_with("```");
            let mut kept = vec![line.to_string()];
            k += 1;
            while k < lines.len() && (fence || lines[k].trim_start().starts_with('|')) {
                kept.push(lines[k].to_string());
                k += 1;
                if fence && lines[k - 1].trim_start().starts_with("```") {
                    break;
                }
            }
            blocks.push(Block::Verbatim(kept));
        } else if let Some((level, rest)) = heading(trimmed) {
            blocks.push(Block::Heading { level: (level - 1).min(2), number: String::new(), runs: runs(rest.trim()) });
            k += 1;
        } else if rule(trimmed) {
            blocks.push(Block::Rule);
            k += 1;
        } else if let Some((marker, rest)) = item(trimmed) {
            let indent = line.len() - trimmed.len();
            let mut said = rest.trim().to_string();
            k += 1;
            // Lines that go on the item: not blank, and not a block of their own.
            while k < lines.len() && continues(lines[k]) && lines[k].len() - lines[k].trim_start().len() > indent {
                said.push(' ');
                said += lines[k].trim();
                k += 1;
            }
            let marker = if ["-", "*", "+"].contains(&marker.as_str()) { "•".to_string() } else { marker };
            let item = (marker, indent / 2, runs(&said));
            match blocks.last_mut() {
                Some(Block::List(items)) => items.push(item),
                _ => blocks.push(Block::List(vec![item])),
            }
        } else {
            let mut said = trimmed.trim_end().to_string();
            k += 1;
            while k < lines.len() && continues(lines[k]) {
                said.push(' ');
                said += lines[k].trim();
                k += 1;
            }
            blocks.push(Block::Paragraph(runs(&said)));
        }
    }
    blocks
}

/// A heading's level and its text, if the line is one.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|&c| c == '#').count();
    let rest = &line[level..];
    ((1..=6).contains(&level) && (rest.is_empty() || rest.starts_with(' '))).then_some((level, rest))
}

/// Whether a line is a rule: three or more of one of `-`, `*`, `_`, and spaces.
fn rule(line: &str) -> bool {
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3 && ['-', '*', '_'].iter().any(|&m| marks.iter().all(|&c| c == m))
}

/// An item's marker and its text, if the line (its indent taken off) begins one.
fn item(line: &str) -> Option<(String, &str)> {
    for marker in ["- ", "* ", "+ ", "> "] {
        if let Some(rest) = line.strip_prefix(marker) {
            return Some((marker.trim().to_string(), rest));
        }
    }
    if line == ">" {
        return Some((">".into(), ""));
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    let rest = &line[digits..];
    match (digits, rest.chars().next(), rest.get(1..2)) {
        (1..=9, Some('.' | ')'), Some(" ")) => Some((line[..digits + 1].to_string(), &rest[2..])),
        _ => None,
    }
}

/// Whether a line goes on the paragraph or item before it: not blank, and beginning no block of its own.
fn continues(line: &str) -> bool {
    let trimmed = line.trim_start();
    !trimmed.is_empty()
        && !trimmed.starts_with("```")
        && !trimmed.starts_with('|')
        && heading(trimmed).is_none()
        && !rule(trimmed)
        && item(trimmed).is_none()
}

/// Text read as runs: what lies between a pair of `**` is bold; a `**` with no other is kept as written.
pub fn runs(text: &str) -> Vec<Run> {
    let pieces: Vec<&str> = text.split("**").collect();
    let paired = if pieces.len() % 2 == 1 { pieces.len() } else { pieces.len() - 1 };
    let mut runs: Vec<Run> = Vec::new();
    let mut push = |text: String, style: Style| match runs.last_mut() {
        Some(last) if last.style == style => last.text += &text,
        _ if text.is_empty() => {}
        _ => runs.push(Run { text, style }),
    };
    for (k, piece) in pieces[..paired].iter().enumerate() {
        push(piece.to_string(), if k % 2 == 1 { Style::Bold } else { Style::Plain });
    }
    if paired < pieces.len() {
        push(format!("**{}", pieces[paired]), Style::Plain);
    }
    runs
}

//! A page evaluated, as text: what the reader would set, written out so that it can be read without the window.
//!
//! `--evaluate BOOK.bangex.md` writes `EVALUATED-BOOK.bangex.md` beside it: the page's includes said in place; every
//! number the book gives written where it is given, and every reference and citation as its number; each form of
//! its bangscript with what it came to under it, after `=>`; each figure drawn a character a patch of dots, `#`
//! where most of the patch is inked; each note under its section, after its number in brackets; and the contents
//! by line, each heading with the line of this file it stands on, so that a reader with no pages can go to it.
//!
//! It is a copy for reading, and says so on its first line: nothing reads it back, and the page it was made from
//! is the source. A heading is said as markdown says one, by its hashes, with its number; the rest is the page's
//! own LaTeX, as written, since that is what a formula is clearest as.

use std::path::Path;

use super::latex::{command, ended, group, unmarked};
use super::said::{self, Answer, Session, Written};
use super::{FORMS, HEADINGS, book, captioned, counts};
use crate::read::ink::Picture;

/// Characters across a figure drawn as text.
const ACROSS: usize = 72;

/// The line that stands for the contents until every heading's line is known.
const CONTENTS: &str = "\u{e002}contents\u{e002}";

/// A page evaluated: its text, written out (see the module's head); and what of it the reader would set in red, each
/// said in a line: a formula that cannot be laid out, a form of bangscript refused, a reference with no label.
pub fn evaluated(path: &Path, text: &str) -> (String, Vec<String>) {
    let (text, book, first) = book::whole(path, text);
    let text = book::written(&text, &book);
    let mut writer = Writer { numbers: book.numbers[first.min(book.numbers.len())..].iter(), ..Writer::default() };
    writer.text(&text.chars().collect::<Vec<_>>());
    writer.end_notes();
    let head = format!("% evaluated from {} by wildbang --evaluate: a copy to read as text, never a source\n\n", path.display());
    let written = contents_written(&(head + &squeezed(&writer.out)), &writer.headings);
    let mut red = std::mem::take(&mut writer.red);
    // A reference with no label is written `??`, after a space or a tie.
    let unreferred = |line: &str| line.contains(" ??") || line.contains("~??") || line.starts_with("??");
    red.extend(
        written.lines().enumerate().filter(|(_, line)| unreferred(line)).map(|(k, line)| format!("line {}: {}", k + 1, line.trim())),
    );
    (written, red)
}

/// A text with no more than one blank line running.
fn squeezed(text: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in text.lines() {
        blank = if line.trim().is_empty() { blank + 1 } else { 0 };
        if blank <= 1 {
            out += line.trim_end();
            out.push('\n');
        }
    }
    out
}

/// The contents written where they stand: each heading (a chapter, a section, a subsection) with its line. The
/// contents are as many lines as there are headings, so every line after them is known before they are written.
fn contents_written(text: &str, headings: &[String]) -> String {
    let listed: Vec<&String> = headings.iter().filter(|h| !h.starts_with("####")).collect();
    let lines: Vec<&str> = text.lines().collect();
    let Some(at) = lines.iter().position(|line| *line == CONTENTS) else { return text.to_string() };
    // The contents take the place of one line: a line for their name, and one a heading.
    let moved = listed.len();
    let mut found = Vec::new();
    let mut from = 0;
    for heading in &listed {
        let line = (from..lines.len()).find(|&k| lines[k] == heading.as_str()).unwrap_or(from);
        from = line + 1;
        found.push(if line > at { line + moved + 1 } else { line + 1 });
    }
    let mut out: Vec<String> = lines[..at].iter().map(|line| line.to_string()).collect();
    out.push("Contents, by line of this file:".into());
    for (heading, line) in listed.iter().zip(found) {
        let depth = heading.chars().take_while(|c| *c == '#').count();
        out.push(format!("{line:>6}  {}{}", "  ".repeat(depth - 1), heading.trim_start_matches('#').trim()));
    }
    out.extend(lines[at + 1..].iter().map(|line| line.to_string()));
    out.join("\n") + "\n"
}

/// A text being written out: what is written so far, the page's bangscript session, the book's numbers (each
/// numbered thing takes the next), the headings as they were written, and the notes said since the section began.
#[derive(Default)]
struct Writer<'b> {
    out: String,
    session: Session,
    numbers: std::slice::Iter<'b, String>,
    headings: Vec<String>,
    notes: Vec<String>,
    noted: usize,
    red: Vec<String>,
}

impl Writer<'_> {
    /// A form's number: the book's next, where the book numbers it; else none.
    fn number(&mut self, form: &str, body: &str) -> String {
        match counts(form, body) {
            Some(_) => self.numbers.next().cloned().unwrap_or_else(|| "??".into()),
            None => String::new(),
        }
    }

    /// The notes said since the section began, each after its number, where the section ends.
    fn end_notes(&mut self) {
        if !self.notes.is_empty() {
            self.out += "\n\n";
            for note in std::mem::take(&mut self.notes) {
                self.out += &note;
                self.out += "\n\n";
            }
        }
    }

    /// A text written out: remarks dropped (a `% bang:` line done), commands as `command` says, all else as written.
    fn text(&mut self, chars: &[char]) {
        let mut k = 0;
        while k < chars.len() {
            let escaped = chars[..k].iter().rev().take_while(|&&b| b == '\\').count() % 2 == 1;
            k = match chars[k] {
                '%' if !escaped => {
                    let end = (k..chars.len()).find(|&j| chars[j] == '\n').unwrap_or(chars.len());
                    let remark: String = chars[k..end].iter().collect();
                    if let Some(said) = remark.trim_start_matches('%').trim().strip_prefix("bang:")
                        && let Err(why) = self.session.line(said)
                    {
                        self.out += &format!("\\begin{{verbatim}}\n{}\n  => refused: {why}\n\\end{{verbatim}}\n", remark.trim());
                    }
                    end
                }
                '\\' if chars.get(k + 1).is_some_and(|n| n.is_ascii_alphabetic()) => self.command(chars, k),
                // A formula, in a line or displayed: as written, and said where it cannot be laid out.
                '$' if !escaped => {
                    let close = (k + 1..chars.len()).find(|&j| chars[j] == '$').unwrap_or(chars.len() - 1);
                    self.formula(&chars[k + 1..close]);
                    self.out.extend(&chars[k..=close]);
                    close + 1
                }
                '\\' if chars.get(k + 1) == Some(&'[') => {
                    let close = (k + 2..chars.len() - 1).find(|&j| chars[j] == '\\' && chars[j + 1] == ']').unwrap_or(chars.len() - 2);
                    self.formula(&chars[k + 2..close]);
                    self.out.extend(&chars[k..close + 2]);
                    close + 2
                }
                c => {
                    self.out.push(c);
                    k + 1
                }
            };
        }
    }

    /// A formula held to the layout: one that cannot be laid out is said.
    fn formula(&mut self, source: &[char]) {
        let source: String = source.iter().collect();
        if !super::setter::lays_out(&source) {
            self.red.push(format!("a formula not laid out: {}", source.trim()));
        }
    }

    /// A command written out, and where the text goes on; one that is not this module's, as written.
    fn command(&mut self, chars: &[char], k: usize) -> usize {
        let (name, end) = command(chars, k);
        let said = group(chars, end);
        match (name.as_str(), said) {
            ("chapter" | "section" | "subsection" | "paragraph", Some((text, after))) => {
                let level = HEADINGS.iter().position(|l| *l == name).expect("a heading");
                if level < 3 {
                    self.end_notes();
                }
                if level == 0 {
                    self.noted = 0;
                }
                let number = self.number(&name, "");
                let title = [number.as_str(), unmarked(&text).as_str()].join(" ");
                let heading = format!("{} {}", "#".repeat(level + 1), title.trim());
                self.out += &format!("\n\n{heading}\n\n");
                self.headings.push(heading);
                after
            }
            ("begin", Some((env, after))) if FORMS.iter().any(|(form, _)| *form == env) => {
                let (close, past) = ended(chars, &env, after);
                self.environment(&env, &chars[after..close].iter().collect::<String>());
                past
            }
            ("footnote", Some((text, after))) => {
                self.noted += 1;
                self.out += &format!("[^{}]", self.noted);
                // A note's own text is written out as the page's is: its references are numbers already.
                let mut inner = Writer::default();
                inner.text(&text.trim().chars().collect::<Vec<_>>());
                self.red.append(&mut inner.red);
                self.notes.push(format!("[^{}] {}", self.noted, inner.out.split_whitespace().collect::<Vec<_>>().join(" ")));
                after
            }
            ("tableofcontents", _) => {
                self.out += &format!("\n\n{CONTENTS}\n\n");
                end
            }
            ("page", Some((_, after))) => {
                self.end_notes();
                self.session = Session::default();
                after
            }
            _ => {
                self.out.extend(&chars[k..end]);
                end
            }
        }
    }

    /// An environment written out: bangscript said, a figure drawn, a claim numbered; any other as it is written.
    fn environment(&mut self, env: &str, body: &str) {
        match env {
            "bang" => {
                let (provides, body) = match body.strip_prefix('[').and_then(|rest| rest.split_once(']')) {
                    Some((option, rest)) => (Some(option.trim().to_string()), rest),
                    None => (None, body),
                };
                self.out += "\\begin{verbatim}\n";
                if let Some(provides) = provides {
                    self.out += &format!("; {provides}\n");
                }
                for part in said::said(body, &mut self.session) {
                    match (&part.written, &part.answer) {
                        (Written::Form(form), Some(Answer::Said(said))) => self.out += &format!("{form}\n  => {said}\n"),
                        (Written::Form(form), Some(Answer::Refused(why))) => {
                            self.red.push(format!("refused: {} ({why})", form.lines().next().unwrap_or_default()));
                            self.out += &format!("{form}\n  => refused: {why}\n");
                        }
                        (Written::Form(form), Some(Answer::Drawn(picture))) => self.out += &format!("{form}\n{}", drawn(picture)),
                        (Written::Form(form), None) | (Written::Remark(form), _) => self.out += &format!("{form}\n"),
                    }
                }
                self.out += "\\end{verbatim}\n";
            }
            "figure" => {
                let (caption, code) = captioned(body);
                let parts = said::said(&code, &mut self.session);
                let picture = parts.iter().rev().find_map(|part| match &part.answer {
                    Some(Answer::Drawn(picture)) => Some(drawn(picture)),
                    Some(Answer::Refused(why)) => Some(format!("  => refused: {why}\n")),
                    _ => None,
                });
                let number = self.number("figure", body);
                self.out += &format!("\\begin{{verbatim}}\n{}\n", code.trim());
                self.out += &picture.unwrap_or_else(|| "  => a figure's bangscript draws no picture\n".into());
                self.out += "\\end{verbatim}\n";
                let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
                if !caption.is_empty() {
                    self.out += &format!("Figure {number}. {caption}\n");
                }
            }
            "verbatim" => self.out += &format!("\\begin{{verbatim}}{body}\\end{{verbatim}}"),
            "lemma" | "theorem" | "definition" | "exercise" => {
                let number = self.number(env, body);
                let name = format!("{}{}", env[..1].to_uppercase(), &env[1..]);
                self.out += &format!("\\textbf{{{name} {number}.}} ");
                self.text(&body.trim().chars().collect::<Vec<_>>());
                self.out.push('\n');
            }
            other => {
                self.out += &format!("\\begin{{{other}}}");
                self.text(&body.chars().collect::<Vec<_>>());
                self.out += &format!("\\end{{{other}}}");
            }
        }
    }
}

/// A picture as text: a character a patch of its dots, twice as tall as wide as a character is, `#` where at least
/// half the patch is inked, `+` where a fifth is, and else nothing.
fn drawn(picture: &Picture) -> String {
    let (width, height) = (picture.width as usize, picture.height as usize);
    if width == 0 || height == 0 {
        return "  => a picture of no dots\n".into();
    }
    let across = ACROSS.min(width);
    let down = ((height * across) / (width * 2)).max(1);
    let mut out = format!("  => a picture, {} by {} ems:\n", picture.ems[0], picture.ems[1]);
    for row in 0..down {
        let (y0, y1) = (row * height / down, ((row + 1) * height / down).max(row * height / down + 1));
        let mut line = String::from("  |");
        for column in 0..across {
            let (x0, x1) = (column * width / across, ((column + 1) * width / across).max(column * width / across + 1));
            // A patch is sampled, eight dots each way at most: a picture has millions.
            let (dy, dx) = (((y1 - y0) / 8).max(1), ((x1 - x0) / 8).max(1));
            let (mut inked, mut all) = (0usize, 0usize);
            for y in (y0..y1.min(height)).step_by(dy) {
                for x in (x0..x1.min(width)).step_by(dx) {
                    inked += usize::from(picture.ink[y * width + x] > 127);
                    all += 1;
                }
            }
            line.push(if inked * 2 >= all.max(1) {
                '#'
            } else if inked * 5 >= all.max(1) {
                '+'
            } else {
                ' '
            });
        }
        out += line.trim_end();
        out.push('\n');
    }
    out
}

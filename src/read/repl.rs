//! The REPL: bangscript said a line at a time, in the window as a page (F1's third mode), or anywhere a REPL is
//! wanted. The top row is the line being said, the cursor in it; under it, each line said before and its answer,
//! the newest first: what it means, or why it could not be said, in red.
//!
//! A line is said on `Float32`, after `std` (said in the book, `BOOK/1-arrows.bangex.md`): a number said stays as it was said, exactly, until an
//! operation takes it; then it is an f32, as the reference has it. `(set name value)` says a name for the lines
//! after, once, as a text says it; `(use library)` uses a library of `BAG/`. Up and Down bring back a line said
//! before; Enter says the line; Escape clears it.
//!
//! A line is said in a session, as a page's bangscript is (`bangex::said`).

use super::bangex::said::Session;
use super::page::{COLUMNS, Ink, Row, Style};

/// A line said, and its answer: what it means, or why it could not be said.
pub struct Said {
    pub line: String,
    pub answer: Result<String, String>,
}

/// A REPL: the line being said and where its cursor is, the lines said before, and what they have said.
pub struct Repl {
    pub input: Vec<char>,
    pub cursor: usize,
    pub said: Vec<Said>,
    /// Which line said before is brought back, counted back from the newest, while Up and Down are pressed.
    recalled: Option<usize>,
    session: Session,
}

impl Repl {
    /// A REPL with `std` used.
    pub fn new() -> Repl {
        let mut session = Session::default();
        let _ = session.using(&["std"]);
        Repl { input: Vec::new(), cursor: 0, said: Vec::new(), recalled: None, session }
    }

    /// Text typed at the cursor: what is not a character a line holds (a line ended, a tab) is said as a space.
    pub fn typed(&mut self, text: &str) {
        for c in text.chars() {
            let c = if c.is_control() { ' ' } else { c };
            self.input.insert(self.cursor, c);
            self.cursor += 1;
        }
        self.recalled = None;
    }

    /// The character before the cursor taken out (Backspace), or the one after it (Delete).
    pub fn erase(&mut self, before: bool) {
        match before {
            true if self.cursor > 0 => {
                self.cursor -= 1;
                self.input.remove(self.cursor);
            }
            false if self.cursor < self.input.len() => {
                self.input.remove(self.cursor);
            }
            _ => {}
        }
    }

    /// The cursor moved by so many characters, held to the line.
    pub fn moved(&mut self, by: isize) {
        self.cursor = self.cursor.saturating_add_signed(by).min(self.input.len());
    }

    /// The cursor at the line's start, or its end.
    pub fn jump(&mut self, end: bool) {
        self.cursor = if end { self.input.len() } else { 0 };
    }

    /// The line cleared.
    pub fn clear(&mut self) {
        (self.input, self.cursor, self.recalled) = (Vec::new(), 0, None);
    }

    /// A line said before brought back: one older (Up), or newer (Down), past the newest an empty line.
    pub fn recall(&mut self, older: bool) {
        let count = self.said.len();
        let next = match (self.recalled, older) {
            (None, true) if count > 0 => Some(0),
            (Some(k), true) => Some((k + 1).min(count.saturating_sub(1))),
            (Some(0), false) | (None, false) => None,
            (Some(k), false) => Some(k - 1),
            (None, true) => None,
        };
        self.recalled = next;
        self.input = next.map_or(Vec::new(), |k| self.said[count - 1 - k].line.chars().collect());
        self.cursor = self.input.len();
    }

    /// The line said (Enter): its answer kept, the line cleared. An empty line says nothing.
    pub fn enter(&mut self) {
        let line: String = self.input.iter().collect();
        if line.trim().is_empty() {
            return;
        }
        let answer = self.session.say(&line);
        self.said.push(Said { line, answer });
        self.clear();
    }

    /// The page's rows: the line being said, its cursor a bar; then each line said, newest first, its answer under
    /// it, an error in red; and, before anything is said, how to say it.
    pub fn rows(&self) -> Vec<Row> {
        let plain = |text: &str, style: Style| text.chars().map(|c| (c, style)).collect::<Vec<_>>();
        let mut rows = Vec::new();
        let mut cells = plain("» ", Style::Bold);
        for (k, &c) in self.input.iter().enumerate() {
            if k == self.cursor {
                cells.push(('|', Style::Bold));
            }
            cells.push((c, Style::Plain));
        }
        if self.cursor == self.input.len() {
            cells.push(('|', Style::Bold));
        }
        rows.extend(wrapped(cells, Ink::Text));
        rows.push(Row { scale: 1.0, ink: Ink::Text, cells: Vec::new() });
        if self.said.is_empty() {
            for line in [
                "bangscript, said a line at a time: (+ 1 2), (sqrt 2), (set x 3), (map square (list 1 2 x)).",
                "std is used; (use geometry) uses another library of BAG/. Enter says the line, Up and Down",
                "bring back the lines said before, Escape clears it. F1 goes on to flying.",
            ] {
                rows.push(Row { scale: 1.0, ink: Ink::Text, cells: plain(line, Style::Italic) });
            }
        }
        for said in self.said.iter().rev() {
            rows.extend(wrapped(plain(&format!("» {}", said.line), Style::Bold), Ink::Text));
            match &said.answer {
                Ok(answer) => rows.extend(wrapped(plain(&format!("  {answer}"), Style::Plain), Ink::Text)),
                Err(why) => rows.extend(wrapped(plain(&format!("  {why}"), Style::Plain), Ink::Heading)),
            }
        }
        rows
    }
}

impl Default for Repl {
    fn default() -> Repl {
        Repl::new()
    }
}

/// Cells as rows of a page's width at most, broken where they run past it.
fn wrapped(cells: Vec<(char, Style)>, ink: Ink) -> Vec<Row> {
    if cells.is_empty() {
        return vec![Row { scale: 1.0, ink, cells }];
    }
    cells.chunks(COLUMNS).map(|chunk| Row { scale: 1.0, ink, cells: chunk.to_vec() }).collect()
}

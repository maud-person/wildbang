//! What the window reads, and which of its three modes it is in, cycled by F1:
//!
//! - **index**: the markdown files under the working directory as a tree (`read::index`); j and k move a bar from
//!   file to file (PageUp and PageDown a window of them, Home and End the first and last), Enter opens the one under
//!   it and reads it;
//! - **read**: the file opened, as a page (`read`), moved as `sight` says;
//! - **REPL**: bangscript said a line at a time (`read::repl`): the top row the line being said, under it each line
//!   said before and its answer, the newest first;
//! - **fly**: no page; the keys steer the eye through the maze, as they did before there was anything to read.
//!
//! F1 goes index, read, REPL, fly, and round; read is passed by while no file has been opened. In index and read the page
//! lies over the walk, the wheel zooms it, the right button drags and throws it, and no key steers the eye.

use std::path::Path;

use super::sight::{Motion, Sight};
use crate::read::font::Faces;
use crate::read::page::{PICKED, bar};
use crate::read::{POINTS, Reading};

/// What the window is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Index,
    Read,
    Repl,
    Fly,
}

/// How long the zoom is still before the page is drawn again at its size.
const SETTLED: std::time::Duration = std::time::Duration::from_millis(200);

/// A page being shown: its name, the page, how it is seen (once the window's size is known), how it moves, and when
/// it was last zoomed.
pub(super) struct Shown {
    pub name: String,
    pub reading: Reading,
    pub sight: Option<Sight>,
    pub motion: Motion,
    pub zoomed: Option<std::time::Instant>,
}

impl Shown {
    fn of(name: String, reading: Reading) -> Shown {
        Shown { name, reading, sight: None, motion: Motion::default(), zoomed: None }
    }

    /// How it is seen, its top if it has not been seen yet.
    pub fn seen(&mut self, screen: [f32; 2]) -> Sight {
        let (page, zoom) = (&self.reading.page, self.reading.points);
        *self.sight.get_or_insert_with(|| Sight::top(page, zoom, screen))
    }
}

/// The index, the file read if one is, which file of the index is picked, and the mode. `changed` counts every
/// change of what is shown, so that the card knows when to take the page again.
pub(super) struct Reader {
    pub mode: Mode,
    pub index: Shown,
    pub files: Vec<(std::path::PathBuf, usize)>,
    pub picked: usize,
    pub file: Option<Shown>,
    /// The REPL, and its page.
    pub repl: crate::read::repl::Repl,
    pub said: Shown,
    pub changed: u64,
    faces: Faces,
}

impl Reader {
    /// The index of the working directory; with a file given, that file read, else the eye flying.
    pub fn new(read: Option<&str>) -> Result<Reader, String> {
        let faces = Faces::new();
        let index = crate::read::index::of(Path::new("."));
        let mut reading = Reading::of_rows(index.rows, &faces, POINTS);
        reading.quads.insert(1, bar(&reading.page, 0, PICKED));
        let mut reader = Reader {
            mode: Mode::Fly,
            index: Shown::of("the index".into(), reading),
            files: index.files,
            picked: 0,
            file: None,
            repl: crate::read::repl::Repl::new(),
            said: Shown::of("the REPL".into(), Reading::of_rows(crate::read::repl::Repl::new().rows(), &faces, POINTS)),
            changed: 0,
            faces,
        };
        reader.mark();
        if let Some(path) = read {
            reader.open(path)?;
            if let Some(k) = reader.files.iter().position(|(p, _)| Path::new(path).canonicalize().ok() == p.canonicalize().ok()) {
                reader.picked = k;
                reader.mark();
            }
        }
        Ok(reader)
    }

    /// The bar put under the picked file's row (the index's second quad, over the paper).
    fn mark(&mut self) {
        let page = &self.index.reading.page;
        let row = self.files.get(self.picked).map_or(0, |(_, row)| *row);
        self.index.reading.quads[1] = bar(page, row, PICKED);
        self.changed += 1;
    }

    /// F1 pressed: index, read (if a file is open), REPL, fly, and round.
    pub fn cycle(&mut self) {
        self.mode = match (self.mode, self.file.is_some()) {
            (Mode::Index, true) => Mode::Read,
            (Mode::Index, false) | (Mode::Read, _) => Mode::Repl,
            (Mode::Repl, _) => Mode::Fly,
            (Mode::Fly, _) => Mode::Index,
        };
        self.changed += 1;
    }

    /// The REPL's page set again from what it holds now, seen where it was.
    pub fn repl_changed(&mut self) {
        self.said.reading = Reading::of_rows(self.repl.rows(), &self.faces, POINTS);
        self.changed += 1;
    }

    /// The page shown drawn again at the size it is seen, where it is seen at another and its zoom has been still a
    /// moment (`SETTLED`): glyphs drawn at that size, pictures shrunk again from their dots (`Reading::at`). Whether it
    /// was. The index's bar is laid again over its paper.
    pub fn settle(&mut self) -> bool {
        let index = self.mode == Mode::Index;
        let faces = &self.faces;
        let shown = match self.mode {
            Mode::Index => &mut self.index,
            Mode::Read => match self.file.as_mut() {
                Some(file) => file,
                None => return false,
            },
            Mode::Repl => &mut self.said,
            Mode::Fly => return false,
        };
        let Some(sight) = shown.sight else { return false };
        let still = shown.zoomed.is_none_or(|at| at.elapsed() >= SETTLED);
        if !still || (sight.zoom - shown.reading.points).abs() < 0.01 {
            return false;
        }
        shown.reading.at(faces, sight.zoom);
        if index {
            shown.reading.quads.insert(1, bar(&shown.reading.page, 0, PICKED));
            self.mark();
        }
        self.changed += 1;
        true
    }

    /// The page shown in this mode, if one is.
    pub fn shown(&mut self) -> Option<&mut Shown> {
        match self.mode {
            Mode::Index => Some(&mut self.index),
            Mode::Read => self.file.as_mut(),
            Mode::Repl => Some(&mut self.said),
            Mode::Fly => None,
        }
    }

    /// The bar moved to another file, by so many, held to the first and the last; the index eased to keep its row
    /// in the window.
    pub fn pick(&mut self, by: isize, screen: [f32; 2]) {
        if self.files.is_empty() {
            return;
        }
        let picked = (self.picked as isize + by).clamp(0, self.files.len() as isize - 1) as usize;
        if picked == self.picked {
            return;
        }
        self.picked = picked;
        self.mark();
        let row = self.files[picked].1;
        let index = &mut self.index;
        let sight = index.seen(screen);
        let page = &index.reading.page;
        let [top, height] = page.lines[row];
        let going = index.motion.going(sight);
        let half = screen[1] / 2.0 / sight.zoom;
        let room = 3.0 * height;
        let down = if top - room < going[1] - half {
            top - room + half
        } else if top + height + room > going[1] + half {
            top + height + room - half
        } else {
            return;
        };
        index.motion.eased_to(sight, Sight { pan: [going[0], down], ..sight }, page);
    }

    /// How many files of the index a window holds.
    pub fn a_window_of_files(&mut self, screen: [f32; 2]) -> isize {
        let zoom = self.index.seen(screen).zoom;
        ((screen[1] / zoom / crate::read::page::LEADING) as isize - 2).max(1)
    }

    /// The picked file opened, and read.
    pub fn open_picked(&mut self) -> Result<(), String> {
        let Some((path, _)) = self.files.get(self.picked) else {
            return Err("there is no markdown file here to read".into());
        };
        let path = path.to_string_lossy().to_string();
        self.open(&path)
    }

    /// A file opened (if it may be read) and read.
    pub fn open(&mut self, path: &str) -> Result<(), String> {
        let (_, text, made) = crate::read::opened(path)?;
        // Where the page says how it is made, the title says how it was read: as written, or afresh.
        let name = made.map_or(path.to_string(), |made| format!("{path}, {}", made.said()));
        self.file = Some(Shown::of(name, Reading::of_file(path, &text, &self.faces, POINTS)));
        self.mode = Mode::Read;
        self.changed += 1;
        Ok(())
    }
}

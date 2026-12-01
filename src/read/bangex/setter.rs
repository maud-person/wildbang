//! The setter: blocks set as a page, as a LaTeX article sets its pages, in Latin Modern; and rows laid as a page of
//! rows (the index, the REPL).
//!
//! Words are set in the roman face of their style, each as wide as its glyphs' advances; a line is filled with as many
//! words as fit the measure and its spaces stretched to fill it, but the last of a paragraph and one broken by `\\`; a
//! paragraph's first line is indented, but the first after a heading. A heading and the title are red. A formula is
//! one word, never broken, laid out by TeX's rules; one that cannot be is kept as written, in red. What is kept as
//! written (code, verbatim, a row) is set in the mono face a cell a character, a sign from another face centred in its
//! cell. Sizes are in ems of the text, as LaTeX's are of its ten points.

use super::Block;
use super::latex::{OPEN, SHUT};
use super::said::{Answer, Part, Written};
use crate::read::font::{Faces, Found, SCRIPT, Which};
use crate::read::ink::Picture;
use crate::read::page::{self, Ink, Page, Row, Run, Set, Style};

/// The page's width, its margins, and the measure a line is set to, in ems of the text.
pub const WIDTH: f32 = 40.0;
const MARGIN: f32 = 4.5;
const MEASURE: f32 = WIDTH - 2.0 * MARGIN;
/// How much narrower than the text an abstract, a quotation and a caption are set, each side.
const NARROWER: f32 = 3.0;
/// The abstract's measure, in ems: how wide a picture is, unless it says otherwise (`ink`).
pub const ABSTRACT: f32 = MEASURE - 2.0 * NARROWER;
/// A note's size against the text's: \footnotesize, eight points to ten.
const FOOTNOTE: f32 = 0.8;
/// A paragraph's indent; a line's height, of its size; how large code is set.
const INDENT: f32 = 1.5;
const LEADING: f32 = 1.25;
const CODE: f32 = 0.9;

/// How a line is set: flush to both margins, flush left (a paragraph's last line, or one broken by `\\`), flush
/// right, or centred.
#[derive(Clone, Copy, PartialEq)]
enum Align {
    Justified,
    Left,
    Right,
    Centred,
}

/// How runs are set: their size, the left margin and the measure, the alignment, the first line's indent, the ink.
#[derive(Clone, Copy)]
struct How {
    size: f32,
    left: f32,
    measure: f32,
    align: Align,
    indent: f32,
    ink: Ink,
}

impl How {
    /// At a size, across the text's measure, justified, in the text's ink.
    fn text(size: f32) -> How {
        How { size, left: MARGIN, measure: MEASURE, align: Align::Justified, indent: 0.0, ink: Ink::Text }
    }

    fn aligned(self, align: Align) -> How {
        How { align, ..self }
    }

    /// As an abstract, a quotation or a caption: narrower on both sides.
    fn narrow(self) -> How {
        How { left: self.left + NARROWER, measure: self.measure - 2.0 * NARROWER, ..self }
    }

    /// Begun further in.
    fn inset(self, by: f32) -> How {
        How { left: self.left + by, measure: self.measure - by, ..self }
    }

    fn indented(self, indent: f32) -> How {
        How { indent, ..self }
    }

    fn red(self) -> How {
        How { ink: Ink::Heading, ..self }
    }
}

/// Text in one style, as runs.
fn said(text: &str, style: Style) -> Vec<Run> {
    vec![Run { text: text.into(), style }]
}

/// Runs restyled, each by what its style was.
fn restyled(runs: &[Run], style: impl Fn(Style) -> Style) -> Vec<Run> {
    runs.iter().map(|run| Run { text: run.text.clone(), style: style(run.style) }).collect()
}

/// A glyph of a word: what it is, its style, where it is from, and how far it moves the pen (ems at size 1).
type Glyph = (char, Style, Which, u16, Found, f32);

/// A word: its glyphs, or a formula laid out (or kept as its source where it could not be), and its width in ems
/// at size 1.
struct Word {
    glyphs: Vec<Glyph>,
    math: Option<latex_rust::MathBox>,
    width: f32,
    /// Whether it touches the word before, with no space between (text against a formula): no gap, no break.
    joined: bool,
}

/// Blocks set as a page, and its lines said back as rows.
pub fn set(blocks: &[Block], faces: &Faces) -> (Vec<Row>, Page) {
    let mut setter = Setter {
        faces,
        glyphs: Vec::new(),
        rules: Vec::new(),
        rows: Vec::new(),
        lines: Vec::new(),
        pictures: Vec::new(),
        y: MARGIN,
        after_heading: true,
    };
    for block in blocks {
        setter.block(block);
    }
    // A whole number of points high at the reader's own size, so that the paper covers its last row.
    let height = ((setter.y + MARGIN) * crate::read::POINTS).ceil() / crate::read::POINTS;
    (setter.rows, Page { width: WIDTH, height, glyphs: setter.glyphs, lines: setter.lines, rules: setter.rules, pictures: setter.pictures })
}

/// Rows laid as a page of rows: every cell one mono advance wide, `page::COLUMNS` to a row.
pub fn rows(rows: &[Row], faces: &Faces) -> Page {
    let (mut glyphs, mut lines, mut y) = (Vec::new(), Vec::with_capacity(rows.len()), page::MARGIN);
    for row in rows {
        let height = page::LEADING * row.scale;
        glyphs.extend(mono(faces, &row.cells, page::MARGIN, y + height * 0.78, row.scale, row.ink, f32::INFINITY));
        lines.push([y, height]);
        y += height;
    }
    let width = 2.0 * page::MARGIN + page::COLUMNS as f32 * faces.cell();
    Page { width, height: y + page::MARGIN, glyphs, lines, rules: Vec::new(), pictures: Vec::new() }
}

/// Cells set in the mono face from a left margin on a baseline, at a size, in an ink, until the right edge: each a
/// cell wide, but a sign from another face as wide as it is, at its own size.
fn mono(faces: &Faces, cells: &[(char, Style)], left: f32, baseline: f32, size: f32, ink: Ink, edge: f32) -> Vec<Set> {
    let cell = faces.cell() * size;
    let (mut glyphs, mut x) = (Vec::new(), left);
    for &(c, style) in cells {
        let c = if c == '\t' { ' ' } else { c };
        let (which, id, found) = faces.glyph(c, style);
        let (mut y, mut size) = (baseline, size);
        if let Found::Script(shift) = found {
            (size, y) = (size * SCRIPT, y - shift * size);
        }
        let advance = (faces.advance(which, id) * size).max(cell);
        if x + advance > edge {
            break;
        }
        if c != ' ' {
            glyphs.push(Set { c, which, id: id.0, found, ink, x, y, size });
        }
        x += advance;
    }
    glyphs
}

/// The setter: the page's glyphs, rules and pictures, its rows (for saying back) and where each lies, where the pen is
/// down the page, and whether the last thing set was a heading (so that a paragraph after it is not indented).
struct Setter<'f> {
    faces: &'f Faces,
    glyphs: Vec<Set>,
    rules: Vec<[f32; 4]>,
    rows: Vec<Row>,
    lines: Vec<[f32; 2]>,
    pictures: Vec<(Picture, [f32; 4])>,
    y: f32,
    after_heading: bool,
}

impl Setter<'_> {
    /// A block set.
    fn block(&mut self, block: &Block) {
        let heads =
            matches!(block, Block::Title { .. } | Block::Abstract(_) | Block::Quote { .. } | Block::Contents(_) | Block::Heading { .. });
        match block {
            Block::Title { title, subtitle, author, date } => {
                let centred = |size| How::text(size).aligned(Align::Centred);
                self.skip(2.0);
                self.set(title, centred(2.07).red());
                self.skip(0.4);
                self.set(subtitle, centred(1.44));
                self.skip(1.2);
                self.set(author, centred(1.2));
                self.skip(0.3);
                self.set(date, centred(1.0));
                self.skip(1.5);
            }
            Block::Abstract(paragraphs) => {
                self.set(&said("Abstract", Style::Bold), How::text(0.9).aligned(Align::Centred));
                self.skip(0.3);
                self.paragraphs(paragraphs, How::text(0.9).narrow());
                self.skip(1.5);
            }
            Block::Quote { paragraphs, source } => {
                // In italic; what is emphasised in it, upright, as LaTeX turns an emphasis inside italic.
                let flipped = |style| match style {
                    Style::Italic => Style::Plain,
                    Style::Plain => Style::Italic,
                    other => other,
                };
                self.skip(0.6);
                self.paragraphs(&paragraphs.iter().map(|runs| restyled(runs, flipped)).collect::<Vec<_>>(), How::text(0.95).narrow());
                if let Some(source) = source {
                    self.skip(0.3);
                    self.set(source, How::text(0.9).narrow().aligned(Align::Right));
                }
                self.skip(0.8);
            }
            Block::Contents(headings) => {
                self.skip(1.0);
                self.set(&said("Contents", Style::Bold), How::text(1.44).aligned(Align::Left).red());
                self.skip(0.5);
                for (level, number, runs) in headings {
                    let (style, inset) = if *level == 0 { (Style::Bold, 0.0) } else { (Style::Plain, 2.0 * *level as f32) };
                    self.skip(if *level == 0 { 0.4 } else { 0.0 });
                    self.set(
                        &[said(&format!("{number}  "), style), restyled(runs, |_| style)].concat(),
                        How::text(1.0).aligned(Align::Left).inset(inset),
                    );
                }
                self.skip(1.0);
            }
            Block::Heading { level: 0, number, runs } => {
                self.skip(2.5);
                // An unnumbered chapter (the references) has no label over its title.
                if !number.is_empty() {
                    let word = if number.starts_with(|c: char| c.is_ascii_digit()) { "Chapter" } else { "Appendix" };
                    self.set(&said(&format!("{word} {number}"), Style::Bold), How::text(1.2).aligned(Align::Left).red());
                    self.skip(0.5);
                }
                self.set(&restyled(runs, |_| Style::Bold), How::text(2.07).aligned(Align::Left).red());
                self.skip(1.2);
            }
            Block::Heading { level, number, runs } => {
                let size = [1.44, 1.2, 1.0][(*level).clamp(1, 3) - 1];
                self.skip([1.2, 0.8, 0.6][(*level).clamp(1, 3) - 1]);
                let numbered = if number.is_empty() { Vec::new() } else { said(&format!("{number} "), Style::Bold) };
                self.set(&[numbered, restyled(runs, |_| Style::Bold)].concat(), How::text(size).aligned(Align::Left).red());
                self.skip(if *level == 3 { 0.3 } else { 0.5 });
            }
            Block::Paragraph(runs) => self.set(runs, How::text(1.0).indented(if self.after_heading { 0.0 } else { INDENT })),
            Block::Display(source) => self.display(source),
            Block::List(items) => {
                self.skip(0.3);
                for (marker, depth, runs) in items {
                    let at = 2.0 * *depth as f32;
                    // An item is set flush left: a narrow measure, justified, stretches its spaces too far.
                    self.hung(&said(marker, Style::Plain), runs, How::text(1.0).aligned(Align::Left).inset(at), 0.5, 2.0);
                }
                self.skip(0.3);
            }
            Block::Claim { name, number, runs } => {
                let upright = name == "Exercise";
                let body = restyled(runs, |style| if style == Style::Bold || upright { style } else { Style::Italic });
                self.skip(0.4);
                self.set(&[said(&format!("{name} {number}. "), Style::Bold), body].concat(), How::text(1.0));
                self.skip(0.4);
            }
            Block::Verbatim(lines) => {
                self.skip(0.4);
                lines.iter().for_each(|line| self.code(line, ["", ""], Style::Plain, Ink::Text));
                self.skip(0.4);
            }
            Block::Table { columns, rows } => self.table(columns, rows),
            Block::Bang { provides, parts } => {
                self.skip(0.4);
                if let Some(name) = provides {
                    self.set(&said(&format!("said in {name}"), Style::Italic), How::text(0.8).aligned(Align::Left).inset(INDENT));
                }
                parts.iter().for_each(|part| self.part(part));
                self.skip(0.4);
            }
            Block::Figure { number, picture, caption } => {
                self.skip(0.4);
                match picture {
                    Ok(picture) => self.picture(picture),
                    Err(why) => self.code(why, ["", ""], Style::Plain, Ink::Heading),
                }
                if !number.is_empty() {
                    self.set(
                        &[said(&format!("Figure {number}. "), Style::Bold), caption.clone()].concat(),
                        How::text(0.9).narrow().aligned(Align::Centred),
                    );
                }
                self.skip(0.6);
            }
            Block::Bibliography(works) => {
                for (label, runs, missing) in works {
                    let how = How { ink: if *missing { Ink::Heading } else { Ink::Text }, ..How::text(0.9).aligned(Align::Left) };
                    self.hung(&said(label, Style::Plain), runs, how, 0.0, 2.5);
                    self.skip(0.3);
                }
                if works.iter().any(|(_, runs, _)| runs.iter().any(|run| run.text.contains('†'))) {
                    self.skip(0.4);
                    let note = "† Entered from memory, not from the work's own pages: to be checked.";
                    self.set(&said(note, Style::Italic), How::text(0.8).aligned(Align::Left));
                }
            }
            Block::Rule => {
                self.skip(0.6);
                self.rules.push([MARGIN, self.y, MEASURE, 0.04]);
                self.skip(0.6);
            }
            // As LaTeX's book class sets them: \footnotesize, eight points to the text's ten, under \footnoterule, a rule
            // two fifths of the measure.
            Block::Notes(notes) => {
                self.skip(0.6);
                self.rules.push([MARGIN, self.y, MEASURE * 0.4, 0.04]);
                self.skip(0.4);
                for (number, runs) in notes {
                    self.hung(&said(number, Style::Plain), runs, How::text(FOOTNOTE).aligned(Align::Left), 0.3, 1.4);
                }
                self.skip(0.4);
            }
        }
        self.after_heading = heads;
    }

    /// Paragraphs set as one: each after the first indented.
    fn paragraphs(&mut self, paragraphs: &[Vec<Run>], how: How) {
        for (k, runs) in paragraphs.iter().enumerate() {
            self.set(runs, how.indented(if k == 0 { 0.0 } else { INDENT * how.size }));
        }
    }

    /// A label hung in the margin left of what it labels (a list's marker, a work's number): the runs set from `at` in,
    /// the label from `label` in, on the runs' first line.
    fn hung(&mut self, label: &[Run], runs: &[Run], how: How, label_at: f32, at: f32) {
        let top = self.y;
        self.set(runs, how.inset(at));
        let below = self.y;
        let (rows, lines) = (self.rows.len(), self.lines.len());
        self.y = top;
        self.set(label, How { measure: at - label_at - 0.1, ..how.inset(label_at) });
        self.rows.truncate(rows);
        self.lines.truncate(lines);
        self.y = below.max(self.y);
    }

    /// A part of a bang block: the form as written, after the REPL's mark, and what it came to under it; a remark as
    /// written.
    fn part(&mut self, part: &Part) {
        match &part.written {
            Written::Form(form) => self.code(form, ["» ", "  "], Style::Bold, Ink::Text),
            Written::Remark(remark) => self.code(remark, ["", ""], Style::Plain, Ink::Text),
        }
        match &part.answer {
            Some(Answer::Said(answer)) => self.code(answer, ["  ", "  "], Style::Plain, Ink::Text),
            Some(Answer::Refused(why)) => self.code(why, ["  ", "  "], Style::Plain, Ink::Heading),
            Some(Answer::Drawn(picture)) => self.picture(picture),
            None => {}
        }
    }

    /// A picture in ink, centred on the measure, as large as it says in ems, shrunk to the measure where it is wider.
    /// Said back as a row that says its size.
    fn picture(&mut self, picture: &Picture) {
        let scale = (MEASURE / picture.ems[0]).min(1.0);
        let [width, height] = picture.ems.map(|em| em * scale);
        self.skip(0.5);
        self.pictures.push((picture.clone(), [MARGIN + (MEASURE - width) / 2.0, self.y, width, height]));
        let said = format!("[a picture, {} by {} ems]", picture.ems[0], picture.ems[1]);
        self.row(said.chars().map(|c| (c, Style::Plain)).collect(), 1.0, Ink::Text, height);
        self.skip(0.5);
    }

    /// Text kept as written, a line at a time in the mono face, each line after a mark (the first line's, then the
    /// rest's): a line past the page's edge broken at its last space that fits, else where it must be, and the rest
    /// hung under its mark, or, with none, two spaces past its own indent. Nothing said is cut.
    fn code(&mut self, text: &str, marks: [&str; 2], style: Style, ink: Ink) {
        let left = MARGIN + INDENT;
        let columns = (((WIDTH - MARGIN / 2.0 - left) / (self.faces.cell() * CODE)) as usize).max(8);
        for (k, line) in text.split('\n').enumerate() {
            let mark: Vec<char> = marks[usize::from(k > 0)].chars().collect();
            let chars: Vec<char> = line.chars().collect();
            let indent = chars.iter().take_while(|c| **c == ' ').count();
            let hang = vec![' '; if mark.is_empty() { indent + 2 } else { mark.len() }];
            let (mut lead, mut rest) = (mark, &chars[..]);
            loop {
                let (now, after) = broken(rest, columns.saturating_sub(lead.len()).max(1), indent);
                self.mono_row(lead.iter().chain(now).map(|&c| (c, style)).collect(), left, ink);
                if after.is_empty() {
                    break;
                }
                (lead, rest) = (hang.clone(), after);
            }
        }
    }

    /// A row in the mono face at code's size, from a margin.
    fn mono_row(&mut self, cells: Vec<(char, Style)>, left: f32, ink: Ink) {
        let height = LEADING * CODE;
        self.glyphs.extend(mono(self.faces, &cells, left, self.y + height * 0.78, CODE, ink, WIDTH - MARGIN / 2.0));
        self.row(cells, CODE, ink, height);
    }

    /// A row said back, so high down the page.
    fn row(&mut self, cells: Vec<(char, Style)>, scale: f32, ink: Ink, height: f32) {
        self.rows.push(Row { scale, ink, cells });
        self.lines.push([self.y, height]);
        self.y += height;
    }

    /// A glyph of a word, each character in its own style.
    fn spelled(&self, text: &[(char, Style)]) -> Word {
        let mut word = Word { glyphs: Vec::new(), math: None, width: 0.0, joined: false };
        for &(c, style) in text {
            let shown = if c == '\u{a0}' { ' ' } else { c };
            let (which, id, found) = self.faces.roman(shown, style);
            let advance = self.faces.advance(which, id);
            word.glyphs.push((shown, style, which, id.0, found, advance));
            word.width += advance;
        }
        word
    }

    /// Runs as words, broken at spaces and at a line broken (`\n`, said as no word); a formula a word of its own.
    fn words(&self, runs: &[Run]) -> Vec<Option<Word>> {
        let mut words: Vec<Option<Word>> = Vec::new();
        let mut text: Vec<(char, Style)> = Vec::new();
        let mut math: Option<String> = None;
        // Whether what comes next touches the word before: after a formula, until a space.
        let (mut touching, mut text_joined, mut math_joined) = (false, false, false);
        let end = |text: &mut Vec<(char, Style)>, joined: bool, words: &mut Vec<Option<Word>>| {
            if !text.is_empty() {
                words.push(Some(Word { joined, ..self.spelled(text) }));
                text.clear();
            }
        };
        for run in runs {
            for c in run.text.chars() {
                if let Some(source) = &mut math {
                    if c != SHUT {
                        source.push(c);
                        continue;
                    }
                    let source = math.take().expect("in a formula");
                    words.push(Some(match laid_out(&source, latex_rust::MathStyle::Text) {
                        Some(b) => Word { glyphs: Vec::new(), width: em(&b.width), math: Some(b), joined: math_joined },
                        None => {
                            let said: Vec<(char, Style)> = format!("${source}$").chars().map(|c| (c, Style::Plain)).collect();
                            let mut kept = Word { joined: math_joined, ..self.spelled(&said) };
                            kept.glyphs.iter_mut().for_each(|g| g.4 = Found::Missing);
                            kept
                        }
                    }));
                    touching = true;
                    continue;
                }
                match c {
                    ' ' | '\n' => {
                        end(&mut text, text_joined, &mut words);
                        if c == '\n' {
                            words.push(None);
                        }
                        touching = false;
                    }
                    OPEN => {
                        math_joined = !text.is_empty() || touching;
                        end(&mut text, text_joined, &mut words);
                        math = Some(String::new());
                    }
                    c => {
                        if text.is_empty() {
                            text_joined = touching;
                        }
                        text.push((c, run.style));
                    }
                }
            }
        }
        end(&mut text, text_joined, &mut words);
        words
    }

    /// A space's width in ems at size 1, in the roman face.
    fn space(&self) -> f32 {
        let (which, id, _) = self.faces.roman(' ', Style::Plain);
        self.faces.advance(which, id)
    }

    /// Runs' widths, set on one line: each word's, and the space's, in ems at a size.
    fn natural(&self, words: &[Word], size: f32) -> f32 {
        let gaps = words.iter().skip(1).filter(|w| !w.joined).count();
        (words.iter().map(|w| w.width).sum::<f32>() + self.space() * gaps as f32) * size
    }

    /// Runs set as lines.
    fn set(&mut self, runs: &[Run], how: How) {
        let How { size, left, measure, align, indent, ink } = how;
        let space = self.space() * size;
        // The words broken into lines: each its words, whether it ends a paragraph or a line broken, and its indent.
        let mut lines: Vec<(Vec<Word>, bool, f32)> = Vec::new();
        let (mut line, mut width) = (Vec::<Word>::new(), 0.0);
        for word in self.words(runs) {
            let inset = if lines.is_empty() { indent } else { 0.0 };
            let Some(word) = word else {
                lines.push((std::mem::take(&mut line), true, inset));
                width = 0.0;
                continue;
            };
            let (wide, gap) = (word.width * size, if word.joined { 0.0 } else { space });
            if !line.is_empty() && !word.joined && width + gap + wide > measure - inset {
                lines.push((std::mem::take(&mut line), false, inset));
                width = 0.0;
            }
            width += if line.is_empty() { wide } else { gap + wide };
            line.push(word);
        }
        if !line.is_empty() {
            lines.push((line, true, if lines.is_empty() { indent } else { 0.0 }));
        }
        for (words, last, inset) in lines {
            let gaps = words.iter().skip(1).filter(|w| !w.joined).count();
            let free = measure - inset - self.natural(&words, size);
            let (start, gap) = match (align, last) {
                (Align::Centred, _) => (left + free / 2.0, space),
                (Align::Right, _) => (left + free, space),
                (Align::Justified, false) if gaps > 0 => (left + inset, space + free / gaps as f32),
                _ => (left + inset, space),
            };
            let height = LEADING * size;
            let baseline = self.y + height * 0.78;
            let (mut x, mut cells) = (start, Vec::new());
            for (k, word) in words.iter().enumerate() {
                if k > 0 && !word.joined {
                    x += gap;
                    cells.push((' ', Style::Plain));
                }
                if let Some(b) = &word.math {
                    walk(b, x, baseline, size, &mut self.glyphs, &mut self.rules);
                    cells.push(('$', Style::Plain));
                    x += word.width * size;
                    continue;
                }
                for &(c, style, which, id, found, advance) in &word.glyphs {
                    if c != ' ' {
                        let ink = if found == Found::Missing { Ink::Heading } else { ink };
                        self.glyphs.push(Set { c, which, id, found, ink, x, y: baseline, size });
                    }
                    cells.push((c, style));
                    x += advance * size;
                }
            }
            self.row(cells, size, ink, height);
        }
    }

    /// A formula displayed: laid out in display style and centred on the measure, or kept as written, in red.
    fn display(&mut self, source: &str) {
        let Some(b) = laid_out(source, latex_rust::MathStyle::Display) else {
            return self.set(&said(&format!("\\[{source}\\]"), Style::Plain), How::text(1.0).aligned(Align::Centred).red());
        };
        let (width, height, depth) = (em(&b.width), em(&b.height), em(&b.depth));
        self.skip(0.6);
        walk(&b, MARGIN + (MEASURE - width) / 2.0, self.y + height, 1.0, &mut self.glyphs, &mut self.rules);
        self.row(source.chars().map(|c| (c, Style::Plain)).collect(), 1.0, Ink::Text, height + depth);
        self.skip(0.6);
    }

    /// A table: each column as wide as its widest cell and a gap between, the whole centred and shrunk to the
    /// measure where it is wider (to 0.7 of its size, past which its cells wrap); a row's cells set side by side,
    /// each as its column's letter says, and said back as one row; a rule across under `\hline`.
    fn table(&mut self, columns: &[char], rows: &[Option<Vec<Vec<Run>>>]) {
        let gap = 1.2;
        let count = rows.iter().flatten().map(Vec::len).max().unwrap_or(0).max(columns.len());
        let widths = |size: f32| {
            let mut widths = vec![0.0f32; count];
            for row in rows.iter().flatten() {
                for (k, cell) in row.iter().enumerate() {
                    let words: Vec<Word> = self.words(cell).into_iter().flatten().collect();
                    widths[k] = widths[k].max(self.natural(&words, size));
                }
            }
            widths
        };
        let total = |widths: &[f32], size: f32| widths.iter().sum::<f32>() + gap * size * count.saturating_sub(1) as f32;
        let mut size = 0.9;
        let wide = total(&widths(size), size);
        if wide > MEASURE {
            size = (size * MEASURE / wide).max(0.7 * size);
        }
        let mut widths = widths(size);
        let over = total(&widths, size) - MEASURE;
        if over > 0.0 {
            // Still too wide at its smallest: the widest columns give up the rest, and their cells wrap.
            let most = widths.iter().cloned().fold(0.0, f32::max);
            let shared = widths.iter().filter(|&&w| w > most / 2.0).count() as f32;
            widths.iter_mut().filter(|w| **w > most / 2.0).for_each(|w| *w -= over / shared);
        }
        let whole = total(&widths, size);
        let left = MARGIN + (MEASURE - whole).max(0.0) / 2.0;
        self.skip(0.4);
        for row in rows {
            let Some(cells) = row else {
                self.rules.push([left, self.y + 0.1, whole, 0.04]);
                self.skip(0.25);
                continue;
            };
            let (top, rows_before, lines_before) = (self.y, self.rows.len(), self.lines.len());
            let (mut bottom, mut x) = (top, left);
            for (k, cell) in cells.iter().enumerate() {
                let align = match columns.get(k) {
                    Some('r') => Align::Right,
                    Some('c') => Align::Centred,
                    _ => Align::Left,
                };
                self.y = top;
                // A hair more room than the widest cell's, so it is never broken by rounding.
                self.set(cell, How { size, left: x, measure: widths[k] + 0.01, align, indent: 0.0, ink: Ink::Text });
                bottom = bottom.max(self.y);
                x += widths[k] + gap * size;
            }
            // The row said back as one: its cells side by side.
            let said = self.rows.drain(rows_before..).map(|row| row.cells).collect::<Vec<_>>().join(&[(' ', Style::Plain); 2][..]);
            self.lines.truncate(lines_before);
            self.y = top;
            self.row(said, size, Ink::Text, bottom - top);
        }
        self.skip(0.4);
    }

    /// Room down the page, in ems.
    fn skip(&mut self, by: f32) {
        self.y += by;
    }
}

/// A line kept as written, broken to fit so many cells: at its last space that fits (but not in its indent), else
/// where it must be. What fits, and what is left.
fn broken(line: &[char], room: usize, indent: usize) -> (&[char], &[char]) {
    if line.len() <= room {
        return (line, &[]);
    }
    match line[..room].iter().rposition(|c| *c == ' ').filter(|&k| k > indent) {
        Some(k) => (&line[..k], &line[k + 1..]),
        None => line.split_at(room),
    }
}

/// The face formulas are laid out in: Latin Modern Math, read once a run.
fn math_face() -> Option<&'static latex_rust::MathFont> {
    static FACE: std::sync::OnceLock<Option<latex_rust::MathFont>> = std::sync::OnceLock::new();
    FACE.get_or_init(|| latex_rust::MathFont::from_bytes(crate::read::font::MATH).ok()).as_ref()
}

/// A formula laid out in a style, or nothing where it cannot be.
fn laid_out(source: &str, style: latex_rust::MathStyle) -> Option<latex_rust::MathBox> {
    let ast = latex_rust::parse(source).ok()?;
    latex_rust::layout(&ast, math_face()?, style).ok()
}

/// Whether a formula can be laid out; one that cannot is kept as written, in red.
pub fn lays_out(source: &str) -> bool {
    laid_out(source, latex_rust::MathStyle::Text).is_some()
}

/// A dimension of the layout, in ems: exact there, an f32 here.
fn em(d: &latex_rust::Dim) -> f32 {
    match d.as_ratio() {
        Some((top, bottom)) if bottom != 0 => (top as f64 / bottom as f64) as f32,
        _ => d.to_dec_string().parse().unwrap_or(0.0),
    }
}

/// A formula's boxes drawn: from a pen on a baseline, at a size, its glyphs and its rules onto the page's.
fn walk(b: &latex_rust::MathBox, x: f32, parent: f32, size: f32, glyphs: &mut Vec<Set>, rules: &mut Vec<[f32; 4]>) {
    use latex_rust::BoxContent;
    let baseline = parent - em(&b.shift) * size;
    match &b.content {
        BoxContent::Glyph { ch, glyph_id, scale, .. } => {
            let (which, found, ink) = (Which::Math, Found::Own, Ink::Text);
            glyphs.push(Set { c: *ch, which, id: *glyph_id, found, ink, x, y: baseline, size: size * em(scale) });
        }
        BoxContent::Rule => {
            let (w, h, d) = (em(&b.width) * size, em(&b.height) * size, em(&b.depth) * size);
            if w > 0.0 && h + d > 0.0 {
                rules.push([x, baseline - h, w, h + d]);
            }
        }
        BoxContent::Line { x1, y1, x2, y2, thickness } => {
            let half = em(thickness) * size / 2.0;
            let [x1, y1, x2, y2] = [x1, y1, x2, y2].map(|v| em(v) * size);
            rules.push([x + x1.min(x2) - half, baseline - y1.max(y2) - half, (x1 - x2).abs() + 2.0 * half, (y1 - y2).abs() + 2.0 * half]);
        }
        BoxContent::HList(kids) => {
            let mut at = x;
            for kid in kids {
                walk(kid, at, baseline, size, glyphs, rules);
                at += em(&kid.width) * size;
            }
        }
        BoxContent::VList(kids) => {
            let mut below = 0.0;
            for (k, kid) in kids.iter().enumerate() {
                let base = if k == 0 { baseline } else { baseline + below + em(&kid.height) * size };
                walk(kid, x, base, size, glyphs, rules);
                below += if k == 0 { em(&kid.depth) * size } else { (em(&kid.height) + em(&kid.depth)) * size };
            }
        }
        BoxContent::Overlap(kids) => kids.iter().for_each(|kid| walk(kid, x, baseline, size, glyphs, rules)),
        BoxContent::Color(_, inner) | BoxContent::BackColor(_, inner) => walk(inner, x, baseline, size, glyphs, rules),
        _ => {}
    }
}

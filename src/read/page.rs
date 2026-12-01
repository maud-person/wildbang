//! A page: its glyphs set (`bangex::setter`), as quads of the atlas, and the quads drawn into a picture, which is
//! the reference the window's page is held to.
//!
//! Positions are in ems of the page's text, x rightward and y downward from the page's corner.

use std::collections::BTreeMap;

use super::font::{Atlas, Found, Key, SOLID, Which};

/// How a run of text is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Style {
    Plain,
    Bold,
    Italic,
}

/// Text set one way.
#[derive(Clone, PartialEq, Debug)]
pub struct Run {
    pub text: String,
    pub style: Style,
}

/// A row of a page as it is said back, or as a page of rows is laid (the index, the REPL): each cell a character
/// and its style, at a scale, in an ink.
#[derive(Clone, PartialEq, Debug)]
pub struct Row {
    pub scale: f32,
    pub ink: Ink,
    pub cells: Vec<(char, Style)>,
}

/// A page of rows: cells to a row, its margin, and a row's height (times its scale), in ems.
pub const COLUMNS: usize = 80;
pub const MARGIN: f32 = 2.0;
pub const LEADING: f32 = 1.3;

/// What a glyph is coloured: the text's ink, or a heading's red.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Ink {
    Text,
    Heading,
}

/// A glyph set on the page: what it is, where its pen stands on the baseline (in ems), and how large it is set
/// (in ems of its own face).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Set {
    pub c: char,
    pub which: Which,
    pub id: u16,
    pub found: Found,
    pub ink: Ink,
    pub x: f32,
    pub y: f32,
    pub size: f32,
}

/// A page: its width and height in ems, its glyphs, where each row lies down it (its top and its height), and its
/// rules, solid rectangles (a fraction's bar, a root's), left, top, width and height in ems.
pub struct Page {
    pub width: f32,
    pub height: f32,
    pub glyphs: Vec<Set>,
    pub lines: Vec<[f32; 2]>,
    pub rules: Vec<[f32; 4]>,
    /// Pictures in ink, each with where it lies: left, top, width and height, in ems.
    pub pictures: Vec<(super::ink::Picture, [f32; 4])>,
}

/// The points of the atlas an em of a glyph is drawn at, for a page drawn at so many points an em.
pub fn ppem(glyph: &Set, points: f32) -> u16 {
    (glyph.size * points).round().clamp(1.0, 400.0) as u16
}

/// The glyphs a page drawn at so many points an em asks of the atlas.
pub fn keys(page: &Page, points: f32) -> Vec<Key> {
    page.glyphs.iter().map(|g| (g.which, g.id, ppem(g, points))).collect()
}

/// A rectangle of the page (left, top, width, height, in ems) drawn from one of the atlas (in points), in a colour
/// by the atlas's coverage. The paper is drawn from the atlas's solid corner, stretched.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quad {
    pub at: [f32; 4],
    pub from: [u32; 4],
    pub colour: [f32; 3],
}

pub const PAPER: [f32; 3] = [0.93, 0.88, 0.76];
pub const TEXT: [f32; 3] = [0.10, 0.07, 0.05];
pub const RED: [f32; 3] = [0.55, 0.06, 0.04];
/// How dark a picture's ink is: its share of the way from the paper to the text's ink. Lighter than the text, so a
/// picture's wide inked fields lie quieter on the page than its letters; on white, black at 3/4 is 63 of 255.
pub const DARK: f32 = 0.75;
/// A picture's ink: the paper, `DARK` of the way to the text's.
pub const PICTURE: [f32; 3] =
    [PAPER[0] + DARK * (TEXT[0] - PAPER[0]), PAPER[1] + DARK * (TEXT[1] - PAPER[1]), PAPER[2] + DARK * (TEXT[2] - PAPER[2])];
/// What lies under a row picked out.
pub const PICKED: [f32; 3] = [0.84, 0.70, 0.48];

/// A bar under a row, across the page's text, drawn solid from the atlas's corner.
pub fn bar(page: &Page, row: usize, colour: [f32; 3]) -> Quad {
    let middle = SOLID / 2 - 1;
    let [top, height] = page.lines[row];
    Quad { at: [MARGIN / 2.0, top, page.width - MARGIN, height], from: [middle, middle, 2, 2], colour }
}

/// The page as quads: its paper first, then a quad a glyph drawn at so many points an em.
pub fn quads(page: &Page, atlas: &Atlas, points: f32) -> Vec<Quad> {
    let middle = SOLID / 2 - 1;
    let mut quads = vec![Quad { at: [0.0, 0.0, page.width, page.height], from: [middle, middle, 2, 2], colour: PAPER }];
    // A rule is put on whole points, as a glyph's corner is, and is at least a point thick.
    for &[x, y, w, h] in &page.rules {
        let [left, top] = [(x * points).round(), (y * points).round()];
        let [across, down] = [(w * points).round().max(1.0), (h * points).round().max(1.0)];
        quads.push(Quad { at: [left / points, top / points, across / points, down / points], from: [middle, middle, 2, 2], colour: TEXT });
    }
    // A picture in ink, from its place in the atlas, its corner on a whole point.
    for (&(_, [x, y, w, h]), &from) in page.pictures.iter().zip(&atlas.pictures) {
        let [left, top] = [(x * points).round(), (y * points).round()];
        quads.push(Quad { at: [left / points, top / points, w, h], from, colour: PICTURE });
    }
    for glyph in &page.glyphs {
        let ppem = ppem(glyph, points);
        let placed = atlas.glyphs[&(glyph.which, glyph.id, ppem)];
        if placed.rect[2] == 0 {
            continue;
        }
        // An atlas point is a point of the page drawn at `points` an em: the glyph was drawn at the size nearest
        // its own, to a whole point an em, and is laid on the page's points one for one, its pen put on a whole
        // point, so that where its corner falls is never a half for the window and the reference to round apart.
        let em = 1.0 / points;
        let pen = [(glyph.x * points).round(), (glyph.y * points).round()];
        let colour = match glyph.ink {
            Ink::Text => TEXT,
            Ink::Heading => RED,
        };
        quads.push(Quad {
            at: [
                (pen[0] + placed.left as f32) * em,
                (pen[1] + placed.top as f32) * em,
                placed.rect[2] as f32 * em,
                placed.rect[3] as f32 * em,
            ],
            from: placed.rect,
            colour,
        });
    }
    quads
}

/// The quads drawn at so many points an em, as the window draws them at that zoom: each quad's corner put on a
/// whole point, its picture laid on the points (one for one where it is as large as its place in the atlas, as a
/// glyph is; else stretched, the nearest point of the atlas taken, as the solid corner and a picture zoomed are), its
/// colour over what is beneath by its coverage. Bytes of red, green and blue, row by row.
pub fn composite(page: &Page, quads: &[Quad], atlas: &Atlas, points: f32) -> (usize, usize, Vec<u8>) {
    let width = (page.width * points).ceil() as usize;
    let height = (page.height * points).ceil() as usize;
    let mut picture = vec![[0.0f32; 3]; width * height];
    for quad in quads {
        let [left, top, across, down] = quad.at.map(|v| (v * points + 0.5).floor() as i64);
        let [fx, fy, fw, fh] = quad.from.map(i64::from);
        for row in 0..down {
            for col in 0..across {
                let (x, y) = (left + col, top + row);
                if x < 0 || y < 0 || x >= width as i64 || y >= height as i64 {
                    continue;
                }
                let at = (fy + (row * fh / down).min(fh - 1)) * atlas.width as i64 + fx + (col * fw / across).min(fw - 1);
                let cover = atlas.bytes[at as usize] as f32 / 255.0;
                let point = &mut picture[y as usize * width + x as usize];
                for k in 0..3 {
                    point[k] = point[k] * (1.0 - cover) + quad.colour[k] * cover;
                }
            }
        }
    }
    let bytes = picture.iter().flat_map(|p| p.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
    (width, height, bytes)
}

/// The characters a page set from the math face, and those it set as `?`, each once, with how often.
pub fn fell_back(page: &Page) -> (BTreeMap<char, usize>, BTreeMap<char, usize>) {
    let (mut math, mut missing) = (BTreeMap::new(), BTreeMap::new());
    for glyph in &page.glyphs {
        match glyph.found {
            Found::Own | Found::Script(_) => {}
            Found::Math => *math.entry(glyph.c).or_insert(0) += 1,
            Found::Missing => *missing.entry(glyph.c).or_insert(0) += 1,
        }
    }
    (math, missing)
}

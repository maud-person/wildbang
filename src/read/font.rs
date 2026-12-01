//! The faces a page is set in, and the atlas of just the glyphs a page uses.
//!
//! Latin Modern, the TeX fonts' own, from GUST (`fonts/lm/`, their licence beside them), read by `ttf-parser` and
//! held in the binary: the mono faces for the reduced page, the roman ones (upright, bold, italic) for the page
//! set as LaTeX sets it (`bangex`). A character is set in the face of its style; where that face has no glyph for it, in
//! Latin Modern Math, which has most of mathematics' signs (≤ → ∘ ² ·); where neither has, as a `?`, and said so.
//!
//! The atlas is the font's shadow over one page: the glyphs the page uses, at the sizes it uses them, and nothing
//! else. Each is drawn from its outline (cubic curves, in the font's units, y upward) by `ab_glyph_rasterizer` into
//! a coverage of 0 to 255, and laid on shelves in one picture of bytes. Its corner holds a few bytes that are
//! wholly covered, for what is drawn solid (the paper).

use std::collections::BTreeMap;

use ab_glyph_rasterizer::{Rasterizer, point};
use ttf_parser::{Face, GlyphId, OutlineBuilder};

use super::page::Style;

static MONO: &[u8] = include_bytes!("../../fonts/lm/lmmono10-regular.otf");
static MONO_BOLD: &[u8] = include_bytes!("../../fonts/lm/lmmonolt10-bold.otf");
/// Latin Modern Math, which formulas are laid out in too (`bangex`, by the vendored `latex-rust`).
pub static MATH: &[u8] = include_bytes!("../../fonts/lm/latinmodern-math.otf");
static ROMAN: &[u8] = include_bytes!("../../fonts/lm/lmroman10-regular.otf");
static ROMAN_BOLD: &[u8] = include_bytes!("../../fonts/lm/lmroman10-bold.otf");
static ROMAN_ITALIC: &[u8] = include_bytes!("../../fonts/lm/lmroman10-italic.otf");

/// Which face a glyph is from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Which {
    Mono,
    MonoBold,
    Math,
    Roman,
    RomanBold,
    RomanItalic,
}

/// What a character was set as: its own glyph in its style's face, a glyph of the math face, another character
/// made small and raised or lowered (a script), or a `?`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Found {
    Own,
    Math,
    /// Raised by so many ems of its own size, or lowered where it is less than nothing.
    Script(f32),
    Missing,
}

/// How large a script is set, of the text it is in.
pub const SCRIPT: f32 = 0.62;

/// A superscript or subscript the faces have no glyph for, as the character it is a script of and how far it is
/// raised, in ems of the text: the faces' math sets them by a feature of the font, not as characters of their own.
fn script(c: char) -> Option<(char, f32)> {
    const UP: f32 = 0.38;
    const DOWN: f32 = -0.16;
    let raised = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱᵀᵏᵃᵇᶜᵈᵉᶠᵍʰʲˡᵐᵒᵖʳˢᵗᵘᵛʷˣʸᶻ";
    let base = "0123456789+-=()niTkabcdefghjlmoprstuvwxyz";
    let lowered = "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₒₓₔₕₖₗₘₙₚₛₜᵢⱼᵣᵤᵥ";
    let under = "0123456789+-=()aeoxəhklmnpstijruv";
    let find = |set: &str, of: &str, shift: f32| set.chars().position(|s| s == c).and_then(|k| of.chars().nth(k)).map(|b| (b, shift));
    find(raised, base, UP).or_else(|| find(lowered, under, DOWN))
}

/// The faces, read.
pub struct Faces {
    mono: Face<'static>,
    bold: Face<'static>,
    math: Face<'static>,
    roman: Face<'static>,
    roman_bold: Face<'static>,
    roman_italic: Face<'static>,
}

impl Faces {
    pub fn new() -> Faces {
        let face = |data: &'static [u8]| Face::parse(data, 0).expect("a font held in the binary reads");
        Faces {
            mono: face(MONO),
            bold: face(MONO_BOLD),
            math: face(MATH),
            roman: face(ROMAN),
            roman_bold: face(ROMAN_BOLD),
            roman_italic: face(ROMAN_ITALIC),
        }
    }

    pub fn face(&self, which: Which) -> &Face<'static> {
        match which {
            Which::Mono => &self.mono,
            Which::MonoBold => &self.bold,
            Which::Math => &self.math,
            Which::Roman => &self.roman,
            Which::RomanBold => &self.roman_bold,
            Which::RomanItalic => &self.roman_italic,
        }
    }

    /// The glyph a character is set as in a style of the mono faces (there is no mono italic: it is upright), and
    /// how it was found.
    pub fn glyph(&self, c: char, style: Style) -> (Which, GlyphId, Found) {
        self.set_in(
            c,
            match style {
                Style::Plain | Style::Italic => Which::Mono,
                Style::Bold => Which::MonoBold,
            },
        )
    }

    /// The glyph a character is set as in a style of the roman faces, and how it was found.
    pub fn roman(&self, c: char, style: Style) -> (Which, GlyphId, Found) {
        self.set_in(
            c,
            match style {
                Style::Plain => Which::Roman,
                Style::Bold => Which::RomanBold,
                Style::Italic => Which::RomanItalic,
            },
        )
    }

    /// The glyph a character is set as in a face: its own; else from the math face; else a script made of the
    /// character it is a script of; else a `?`, said so.
    pub fn set_in(&self, c: char, own: Which) -> (Which, GlyphId, Found) {
        let visible = |face: &Face, id: GlyphId| id.0 != 0 && (c == ' ' || face.glyph_bounding_box(id).is_some());
        if let Some(id) = self.face(own).glyph_index(c).filter(|&id| visible(self.face(own), id)) {
            return (own, id, Found::Own);
        }
        if let Some(id) = self.math.glyph_index(c).filter(|&id| visible(&self.math, id)) {
            return (Which::Math, id, Found::Math);
        }
        if let Some((base, shift)) = script(c) {
            let (which, id, found) = self.set_in(base, own);
            if found != Found::Missing {
                return (which, id, Found::Script(shift));
            }
        }
        (own, self.face(own).glyph_index('?').expect("the text faces have a question mark"), Found::Missing)
    }

    /// How far a glyph moves the pen, in ems.
    pub fn advance(&self, which: Which, id: GlyphId) -> f32 {
        let face = self.face(which);
        face.glyph_hor_advance(id).unwrap_or(0) as f32 / face.units_per_em() as f32
    }

    /// The mono faces' one advance, a cell's width, in ems.
    pub fn cell(&self) -> f32 {
        self.advance(Which::Mono, self.mono.glyph_index('M').expect("the mono face has an M"))
    }
}

/// A glyph at a size: its face, its id, and how many points of the atlas an em of it is.
pub type Key = (Which, u16, u16);

/// Where a glyph lies in the atlas, and where its picture lies from the pen, in the atlas's points.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Placed {
    /// Left, top, width, height in the atlas.
    pub rect: [u32; 4],
    /// From the pen on the baseline to the picture's left and top, y downward.
    pub left: i32,
    pub top: i32,
}

/// The glyphs a page uses, drawn, in one picture of coverage.
pub struct Atlas {
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
    pub glyphs: BTreeMap<Key, Placed>,
    /// Where each of the page's pictures lies, in the page's order: left, top, width and height, in points.
    pub pictures: Vec<[u32; 4]>,
}

/// The solid corner: its side, in points; its middle is wholly covered for any filtering.
pub const SOLID: u32 = 4;

/// The atlas's width, in points, unless it must be wider to stay within `MOST` (many glyphs drawn large) or to hold a
/// picture.
const WIDE: u32 = 1024;

/// The longest side of a texture the window's device takes (wgpu's default limits, which the window asks for): no
/// atlas is longer.
pub const MOST: u32 = 8192;

/// An outline traced into a rasterizer: the font's units scaled, y turned downward, moved by an offset.
struct Tracer<'a> {
    raster: &'a mut Rasterizer,
    scale: f32,
    offset: (f32, f32),
    at: (f32, f32),
    begun: (f32, f32),
}

impl Tracer<'_> {
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.scale + self.offset.0, -y * self.scale + self.offset.1)
    }
}

impl OutlineBuilder for Tracer<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.at = self.point(x, y);
        self.begun = self.at;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let to = self.point(x, y);
        self.raster.draw_line(point(self.at.0, self.at.1), point(to.0, to.1));
        self.at = to;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (c, to) = (self.point(x1, y1), self.point(x, y));
        self.raster.draw_quad(point(self.at.0, self.at.1), point(c.0, c.1), point(to.0, to.1));
        self.at = to;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (c1, c2, to) = (self.point(x1, y1), self.point(x2, y2), self.point(x, y));
        self.raster.draw_cubic(point(self.at.0, self.at.1), point(c1.0, c1.1), point(c2.0, c2.1), point(to.0, to.1));
        self.at = to;
    }
    fn close(&mut self) {
        if self.at != self.begun {
            self.raster.draw_line(point(self.at.0, self.at.1), point(self.begun.0, self.begun.1));
        }
        self.at = self.begun;
    }
}

impl Atlas {
    /// Draw each glyph asked for, once, and lay them on shelves.
    pub fn bake(faces: &Faces, keys: impl IntoIterator<Item = Key>) -> Atlas {
        let mut drawn: Vec<(Key, u32, u32, i32, i32, Vec<u8>)> = Vec::new();
        let mut keys: Vec<Key> = keys.into_iter().collect();
        keys.sort();
        keys.dedup();
        for key @ (which, id, ppem) in keys {
            let face = faces.face(which);
            let scale = ppem as f32 / face.units_per_em() as f32;
            let Some(bounds) = face.glyph_bounding_box(GlyphId(id)) else {
                drawn.push((key, 0, 0, 0, 0, Vec::new()));
                continue;
            };
            // A point of room on each side, so that filtering finds nothing at the edge.
            let left = (bounds.x_min as f32 * scale).floor() as i32 - 1;
            let top = (-bounds.y_max as f32 * scale).floor() as i32 - 1;
            let width = ((bounds.x_max as f32 * scale).ceil() as i32 + 1 - left).max(1) as u32;
            let height = ((-bounds.y_min as f32 * scale).ceil() as i32 + 1 - top).max(1) as u32;
            let mut raster = Rasterizer::new(width as usize, height as usize);
            let mut tracer = Tracer { raster: &mut raster, scale, offset: (-left as f32, -top as f32), at: (0.0, 0.0), begun: (0.0, 0.0) };
            face.outline_glyph(GlyphId(id), &mut tracer);
            let mut coverage = vec![0u8; (width * height) as usize];
            raster.for_each_pixel(|k, v| coverage[k] = (v.clamp(0.0, 1.0) * 255.0).round() as u8);
            drawn.push((key, width, height, left, top, coverage));
        }
        // The tallest first, the solid corner before all, on shelves as wide as they must be to stay within MOST.
        drawn.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        let sizes: Vec<[u32; 2]> = drawn.iter().map(|d| [d.1, d.2]).collect();
        let (wide, places, height) = shelved(&sizes, [SOLID + 1, 0, SOLID], WIDE, MOST / 2);
        let mut atlas =
            Atlas { width: wide, height: height.max(SOLID + 1), bytes: Vec::new(), glyphs: BTreeMap::new(), pictures: Vec::new() };
        atlas.bytes = vec![0u8; (atlas.width * atlas.height) as usize];
        atlas.lay([0, 0, SOLID, SOLID], &[255; (SOLID * SOLID) as usize]);
        for ((key, width, height, left, top, coverage), [x, y]) in drawn.iter().zip(places) {
            atlas.glyphs.insert(*key, Placed { rect: [x, y, *width, *height], left: *left, top: *top });
            atlas.lay([x, y, *width, *height], coverage);
        }
        atlas
    }

    /// The atlas with pictures laid under its glyphs, on shelves of their own: each shown so many ems wide and high,
    /// drawn at so many points an em, its dots shrunk to its points (`shrunk`). The atlas is widened where its
    /// pictures would not fit within `MOST` else; where even so they would not, they are laid smaller, and the window
    /// stretches them.
    pub fn with_pictures(mut self, pictures: &[(&super::ink::Picture, [f32; 2])], points: f32) -> Atlas {
        if pictures.is_empty() {
            return self;
        }
        let mut scale = 1.0;
        let (sizes, (wide, places, height)) = loop {
            let side = |em: f32| ((em * points * scale).round() as u32).clamp(1, MOST);
            let sizes: Vec<[u32; 2]> = pictures.iter().map(|(_, [w, h])| [side(*w), side(*h)]).collect();
            let laid = shelved(&sizes, [0, self.height + 1, 0], self.width, MOST);
            if laid.2 <= MOST {
                break (sizes, laid);
            }
            scale *= 0.8;
        };
        // Wider: each row of what was laid moved to its place in the wider atlas.
        let mut bytes = vec![0u8; (wide * height) as usize];
        for row in 0..self.height as usize {
            bytes[row * wide as usize..][..self.width as usize]
                .copy_from_slice(&self.bytes[row * self.width as usize..][..self.width as usize]);
        }
        (self.bytes, self.width, self.height) = (bytes, wide, height);
        for (((picture, _), [width, height]), [x, y]) in pictures.iter().zip(sizes).zip(places) {
            self.lay([x, y, width, height], &shrunk(picture, width, height));
            self.pictures.push([x, y, width, height]);
        }
        self
    }

    /// A rectangle's coverage, row by row, laid in the atlas at its place.
    fn lay(&mut self, [x, y, width, height]: [u32; 4], coverage: &[u8]) {
        for row in 0..height {
            let from = (row * width) as usize;
            let to = ((y + row) * self.width + x) as usize;
            self.bytes[to..to + width as usize].copy_from_slice(&coverage[from..from + width as usize]);
        }
    }
}

/// Rectangles laid on shelves, left to right, a new shelf when one is full, from where the first begins (its x, its
/// shelf's top, and how high that shelf already is); the atlas widened, doubling from `wide`, until it is no higher
/// than `high`, or as wide as `MOST`. How wide it is, where each lies, and how high it is.
fn shelved(sizes: &[[u32; 2]], [x0, y0, shelf0]: [u32; 3], wide: u32, high: u32) -> (u32, Vec<[u32; 2]>, u32) {
    let laid = |wide: u32| {
        let (mut x, mut y, mut shelf) = (x0, y0, shelf0);
        let mut places = Vec::new();
        for &[width, height] in sizes {
            if x + width > wide {
                (x, y, shelf) = (0, y + shelf + 1, 0);
            }
            places.push([x, y]);
            x += width + 1;
            shelf = shelf.max(height);
        }
        (places, y + shelf + 1)
    };
    let mut wide = wide.max(sizes.iter().map(|s| s[0]).max().unwrap_or(0));
    loop {
        let (places, height) = laid(wide);
        if height <= high || wide >= MOST {
            return (wide, places, height);
        }
        wide = (wide * 2).min(MOST);
    }
}

/// A picture's dots shrunk to so many points across and down: a point the share of the dots under it that are inked;
/// where a point is smaller than a dot, the dot under its corner.
fn shrunk(picture: &super::ink::Picture, width: u32, height: u32) -> Vec<u8> {
    let span = |k: u32, of: u32, dots: u32| {
        let from = (k as u64 * dots as u64 / of as u64) as usize;
        from..(((k as u64 + 1) * dots as u64 / of as u64) as usize).max(from + 1)
    };
    let mut points = Vec::with_capacity((width * height) as usize);
    for row in 0..height {
        for col in 0..width {
            let (rows, cols) = (span(row, height, picture.height), span(col, width, picture.width));
            let count = (rows.len() * cols.len()) as u32;
            let inked: u32 = rows.flat_map(|r| cols.clone().map(move |c| picture.ink[r * picture.width as usize + c] as u32)).sum();
            points.push((inked / count) as u8);
        }
    }
    points
}

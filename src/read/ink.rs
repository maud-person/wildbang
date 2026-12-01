//! A picture in ink: what a page's bangscript says to draw (`BAG/binding.bang`), drawn as a coverage, as a glyph is,
//! so that it lies in the page's atlas and is drawn by the window and the reference as a glyph is.
//!
//! A picture is a record, of one of two kinds, and its size, `(size (list width height))`, in ems of the text, as
//! LaTeX sizes a figure; with none, it is as wide as the abstract and three quarters as high. It is drawn at
//! `read::DOTS` dots an em, a point of it a dot, and shrunk to the size it is shown at as the page's atlas is laid
//! (`font::Atlas::with_pictures`), which smooths its edges as it does.
//!
//! - **a field seen straight on**: `(ink field)`, a function of a point of the plane to a brightness, and `(area
//!   (record (x (list x0 x1)) (y (list y0 y1))))`, the part of the plane it covers at least. The field is lowered
//!   once, with everything the page said before it, to an arrow from `x` and `y` to a number, and run over the grid
//!   on the 5800: the plane seen straight on, each dot at its own point.
//! - **a walk**: `(walk (list maze weaving))`, a maze of the gallery and a way of walking it, by their places from 1
//!   (`wildbang --maze list`), seen by the maze's own eye in perspective, and run on the 5800
//!   (`mazes::seen_on_5800`); its brightness is its colour's luminance (Rec. 709's weights).
//!
//! A picture is wholly said by its text (what the page said before it, and its own form), so one drawn in a run is
//! kept by that text, and a page read again, or another page that says the same picture, is given it at once; two
//! readers asking for one picture at the same moment share the drawing.
//!
//! Each is run on every thread of the machine, a band of rows at a time, so that the dots' points are never all held
//! at once.
//!
//! What is inked is the darkest quarter, or as near it as the field's values allow: the brightness at or under which
//! is inked is the one of the field's own values (not its brightest) whose share at or under it is nearest a
//! quarter. So a field of two values, a set, is inked exactly where it is darker, whatever its share.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::device::{Device, Kernel};
use crate::expr::{Expr, Program};
use crate::lang::Meaning;
use crate::represent::Float32;

/// A picture drawn: its size on the page, in ems; and its dots, so many across and down, each inked or not (255 or
/// 0), row by row from the top left.
#[derive(Clone, PartialEq, Debug)]
pub struct Picture {
    pub ems: [f32; 2],
    pub width: u32,
    pub height: u32,
    pub ink: Vec<u8>,
}

/// The most dots a picture has across or down.
const WIDEST: u32 = 8000;

/// Where a dot of a picture, by its column and row, is put to its kernel.
type Placing = Box<dyn Fn(usize, usize) -> [f32; 2]>;

/// Rows of dots run at once.
const BAND: usize = 512;

/// Whether a meaning is a picture to draw: a record with a field or a walk to ink.
pub fn is_picture(meaning: &Meaning<Float32>) -> bool {
    matches!(meaning, Meaning::Record(fields) if fields.iter().any(|(key, _)| key == "ink" || key == "walk"))
}

/// A picture drawn: the form that said it (`form`), after what the page said before it (`said`, its sets and uses
/// in order), and what it meant there; or, where that text was drawn before in this run, the picture it was.
pub fn drawn(said: &[Expr], form: &Expr, meaning: &Meaning<Float32>) -> Result<Picture, String> {
    type Kept = Arc<OnceLock<Result<Picture, String>>>;
    static KEPT: OnceLock<Mutex<HashMap<String, Kept>>> = OnceLock::new();
    let key: String = said.iter().map(|e| e.to_string() + "\n").chain([form.to_string()]).collect();
    let kept = KEPT.get_or_init(Default::default).lock().map_err(|e| e.to_string())?.entry(key).or_default().clone();
    kept.get_or_init(|| draw(said, form, meaning)).clone()
}

/// A picture drawn afresh.
fn draw(said: &[Expr], form: &Expr, meaning: &Meaning<Float32>) -> Result<Picture, String> {
    let Meaning::Record(fields) = meaning else { return Err("a picture is a record".into()) };
    let field = |key: &str| fields.iter().find(|(k, _)| k == key).map(|(_, v)| v);
    let pair = |value: Option<&Meaning<Float32>>, what: &str| -> Result<[f32; 2], String> {
        match value {
            Some(Meaning::List(items)) if items.len() == 2 => Ok([number(&items[0])?, number(&items[1])?]),
            _ => Err(format!("a picture's {what} is a list of two numbers")),
        }
    };
    let wide = super::bangex::ABSTRACT;
    let ems = match field("size") {
        Some(size) => pair(Some(size), "size")?,
        None => [wide, wide * 3.0 / 4.0],
    };
    if !(ems[0] > 0.0 && ems[1] > 0.0) {
        return Err("a picture's size is more than nothing, across and down".into());
    }
    let dots = |em: f32| (em * super::DOTS).round().clamp(1.0, WIDEST as f32) as u32;
    let (width, height) = (dots(ems[0]), dots(ems[1]));
    // A kernel, and where each dot of a band of rows is put to it.
    let (mut kernel, at): (Kernel, Placing) = match field("walk") {
        Some(walk) => {
            let [maze, weaving] = pair(Some(walk), "walk")?;
            let place = |k: f32| (k.round() as usize).to_string();
            let kernel = crate::mazes::seen_on_5800(&place(maze), &place(weaving), width as f32 / height as f32)?;
            let at = move |col: usize, row: usize| [(col as f32 + 0.5) / width as f32, (row as f32 + 0.5) / height as f32];
            (kernel, Box::new(at))
        }
        None => {
            let (kernel, middle, side) = field_kernel(said, form, &field, width, height)?;
            let at = move |col: usize, row: usize| {
                [middle[0] + (col as f32 + 0.5 - width as f32 / 2.0) * side, middle[1] - (row as f32 + 0.5 - height as f32 / 2.0) * side]
            };
            (kernel, Box::new(at))
        }
    };
    let walk = field("walk").is_some();
    let (across, down) = (width as usize, height as usize);
    let mut values = Vec::with_capacity(across * down);
    for top in (0..down).step_by(BAND) {
        let rows = top..(top + BAND).min(down);
        let (mut xs, mut ys) = (Vec::new(), Vec::new());
        for row in rows {
            for col in 0..across {
                let [x, y] = at(col, row);
                xs.push(x);
                ys.push(y);
            }
        }
        let gave = kernel.run(&[xs, ys])?;
        match walk {
            true => values.extend((0..gave[0].len()).map(|k| 0.2126 * gave[0][k] + 0.7152 * gave[1][k] + 0.0722 * gave[2][k])),
            false => values.extend_from_slice(&gave[0]),
        }
    }
    let under = threshold(&values);
    let ink = values.iter().map(|&v| if under.is_some_and(|under| v <= under) { 255 } else { 0 }).collect();
    Ok(Picture { ems, width, height, ink })
}

/// A field's kernel on the 5800, lowered with what the page said before it; and where a picture so many dots across
/// and down puts its middle and how far apart its dots are, so that they are square and it covers the area.
fn field_kernel<'m>(
    said: &[Expr], form: &Expr, field: &dyn Fn(&str) -> Option<&'m Meaning<Float32>>, width: u32, height: u32,
) -> Result<(Kernel, [f32; 2], f32), String> {
    let area = match field("area") {
        Some(Meaning::Record(area)) => area.clone(),
        _ => return Err("a picture's area is (over x0 x1 y0 y1)".into()),
    };
    let ends = |key: &str| -> Result<[f32; 2], String> {
        match area.iter().find(|(k, _)| k == key).map(|(_, v)| v) {
            Some(Meaning::List(items)) if items.len() == 2 => Ok([number(&items[0])?, number(&items[1])?]),
            _ => Err(format!("a picture's area says its {key} from and to")),
        }
    };
    let ([x0, x1], [y0, y1]) = (ends("x")?, ends("y")?);
    if !(x1 > x0 && y1 > y0) {
        return Err("a picture's area goes from less to more, across and up".into());
    }
    let side = ((x1 - x0) / width as f32).max((y1 - y0) / height as f32);
    let lambda = format!("(lambda (x y) ((get {form} ink) x y))");
    let mut forms = said.to_vec();
    forms.extend(crate::expr::parse(&lambda).map_err(|e| e.to_string())?.forms);
    let arrow = crate::lang::lower(&Program { forms })?;
    if arrow.inputs().len() != 2 || arrow.outputs().len() != 1 {
        return Err("a picture's field is a function of a point (x y) to one number".into());
    }
    let mut kernel = Kernel::new(Device::Ryzen5800x, &arrow)?;
    let cpu = crate::mazes::Cpu::all();
    kernel.allow(cpu.threads, cpu.cores);
    Ok((kernel, [(x0 + x1) / 2.0, (y0 + y1) / 2.0], side))
}

/// The brightness at or under which a field is inked: of its own values but its brightest, the one whose share at or
/// under it is nearest a quarter; none where it has one value only. What is no number is never inked. Found without
/// sorting: the value a quarter of the way up, and the greatest under it, are the only two that can be nearest.
pub fn threshold(values: &[f32]) -> Option<f32> {
    let mut numbers: Vec<f32> = values.iter().copied().filter(|v| !v.is_nan()).collect();
    if numbers.is_empty() {
        return None;
    }
    let count = values.len() as f32;
    let brightest = numbers.iter().copied().fold(f32::MIN, f32::max);
    let quarter = (numbers.len() / 4).min(numbers.len() - 1);
    let at = *numbers.select_nth_unstable_by(quarter, f32::total_cmp).1;
    let share = |v: f32| numbers.iter().filter(|&&n| n <= v).count() as f32 / count;
    let below = numbers.iter().copied().filter(|&n| n < at).fold(None, |most: Option<f32>, n| Some(most.map_or(n, |m| m.max(n))));
    let candidates = [Some(at).filter(|&v| v < brightest), below];
    candidates.into_iter().flatten().map(|v| (v, (share(v) - 0.25).abs())).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(v, _)| v)
}

/// A number of a picture's record, said or run.
fn number(meaning: &Meaning<Float32>) -> Result<f32, String> {
    match meaning {
        Meaning::Known(k) => Ok(k.to_f32()),
        Meaning::Number(n) => Ok(*n),
        _ => Err("a picture's sizes and ends are numbers".into()),
    }
}

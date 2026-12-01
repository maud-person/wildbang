//! A picture: an arrow from a point (x, y) to a colour (red, green, blue), drawn over a square on a device, held to
//! the reference as the device is held (`device::Holding`), and written to a file. And how long steps took, which
//! the reports here and in `main.rs` both say.

use std::time::{Duration, Instant};

use crate::arrow::Arrow;
use crate::device::{self, Kernel};
use crate::number::Fraction;

/// The time a step took, with what it made.
pub fn timed<T>(step: impl FnOnce() -> T) -> (T, Duration) {
    let started = Instant::now();
    let made = step();
    (made, started.elapsed())
}

pub fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

/// A picture: an arrow from a point to a colour, run on a chip at every point of a square, each point held to the
/// reference, and written to a file. What was done, in lines.
///
/// The points are the middles of the square's cells: x from left to right and y from top to bottom, each from 0
/// to 1. The file is a PPM: a short heading, then a byte each of red, green and blue for every point, a colour's
/// 0 to 1 being the byte's 0 to 255.
///
/// Drawn by a kernel, it is held to the reference at every `every`-th point; with no kernel, it is the reference's
/// own picture. The reference is what the arrow gives on `Float32` at each of many points, given as a function, so
/// that a walk can be run as the window runs it, its turns after the end not taken (`represent::by_reference`). What
/// the device may give is asked of the arrow only where it gave other bits than the reference: the reference's own
/// answer is one the device may give.
/// The points of a picture `side` a side, in the order a kernel is given them, and the pixel each is (row by row
/// from the top left): row by row; or in tiles (`tiles`), each 8 by 4 (a warp of the card's 32 lanes), of four
/// blocks of 4 by 2 (a group of the 5800's eight), so that the rays a chip runs together lie together on the picture
/// and go much alike. Each point at the middle of its pixel, lowered once from the fraction it is.
pub fn points(side: usize, tiles: bool) -> (Vec<f32>, Vec<f32>, Vec<usize>) {
    let middle = |k: usize| Fraction::new(2 * k as i128 + 1, 2 * side as i128).expect("a small fraction").to_f32();
    let along: Vec<f32> = (0..side).map(middle).collect();
    let pixels: Vec<usize> = match tiles {
        false => (0..side * side).collect(),
        true => {
            let mut pixels = Vec::with_capacity(side * side);
            for ty in (0..side).step_by(4) {
                for tx in (0..side).step_by(8) {
                    for block in 0..4 {
                        let (bx, by) = (tx + 4 * (block % 2), ty + 2 * (block / 2));
                        for k in 0..8 {
                            let (x, y) = (bx + k % 4, by + k / 4);
                            if x < side && y < side {
                                pixels.push(y * side + x);
                            }
                        }
                    }
                }
            }
            pixels
        }
    };
    let xs = pixels.iter().map(|&p| along[p % side]).collect();
    let ys = pixels.iter().map(|&p| along[p / side]).collect();
    (xs, ys, pixels)
}

/// What a kernel gave, a run a colour in the order its points were given, put back row by row.
pub fn in_place(gave: &[Vec<f32>], pixels: &[usize]) -> Vec<Vec<f32>> {
    gave.iter()
        .map(|run| {
            let mut placed = vec![0.0; pixels.len()];
            for (&value, &pixel) in run.iter().zip(pixels) {
                placed[pixel] = value;
            }
            placed
        })
        .collect()
}

/// The reference at many points, each point its inputs: what it gives at each (`represent::by_reference`).
pub type Reference<'a> = dyn Fn(&[Vec<f32>]) -> Vec<Vec<f32>> + 'a;

pub fn picture(
    arrow: &Arrow, reference: &Reference<'_>, kernel: Option<&mut Kernel>, side: usize, file: &str, every: usize, tiles: bool,
) -> Result<Drawn, String> {
    if arrow.inputs().len() != 2 || arrow.outputs().len() != 3 {
        return Err(format!(
            "a picture is an arrow from two numbers to three, and this takes {} and gives {}",
            arrow.inputs().len(),
            arrow.outputs().len()
        ));
    }
    let points = side * side;
    let (xs, ys, pixels) = self::points(side, tiles);
    let given = [xs, ys];
    let Some(kernel) = kernel else {
        let (gave, running) = timed(|| {
            let each = reference(&(0..points).map(|point| vec![given[0][point], given[1][point]]).collect::<Vec<_>>());
            (0..3).map(|colour| each.iter().map(|c| c[colour]).collect()).collect::<Vec<Vec<f32>>>()
        });
        write_picture(file, side, &in_place(&gave, &pixels))?;
        let said = format!(
            "picture    {file}: {side} by {side}, {points} points\nthe run    {:.3} ms by the reference, {} points at a time\n",
            ms(running),
            crate::represent::LANES
        );
        return Ok(Drawn { said, held: None });
    };
    let (gave, running) = timed(|| kernel.run(&given));
    let gave = gave?;
    let [xs, ys] = &given;

    // Every `every`-th point, every colour, against the reference, as the device is held to it.
    let holding = kernel.device().holding();
    let (mut part, mut farthest) = (None, 0);
    let checked: Vec<usize> = (0..points).step_by(every.max(1)).collect();
    let references = reference(&checked.iter().map(|&point| vec![xs[point], ys[point]]).collect::<Vec<_>>());
    for (&point, reference) in checked.iter().zip(&references) {
        let at = [xs[point], ys[point]];
        let same = (0..3).all(|colour| gave[colour][point].to_bits() == reference[colour].to_bits());
        if same {
            continue;
        }
        let allowed = holding.allowed(arrow, &at);
        for colour in 0..3 {
            let gave = gave[colour][point];
            if !allowed[colour].admits(gave) {
                part = part.or(Some(point));
            } else if gave.is_finite() {
                farthest = farthest.max(device::f32s_apart(reference[colour], gave));
            }
        }
    }
    let held = Held { every: every.max(1), points, part: part.map(|p| (xs[p], ys[p])), farthest, holding: holding.to_string() };
    write_picture(file, side, &in_place(&gave, &pixels))?;

    let told = format!(
        "picture    {file}: {side} by {side}, {points} points\nkernel     {} instructions; registers {}\nthe run    {:.3} ms on {:?}: {:.3} ms in the kernel, {:.1} ns a point, and {:.3} ms moving numbers to it and back\nreference  {}\n",
        kernel.instructions(),
        kernel.registers(),
        ms(running),
        kernel.device(),
        ms(kernel.spent().kernel),
        kernel.spent().kernel.as_nanos() as f64 / points as f64,
        ms(kernel.spent().moving),
        held.said(),
    );
    Ok(Drawn { said: told, held: Some(held) })
}

/// A picture drawn: what is said of it, and, where a device drew it, how it held to the reference.
pub struct Drawn {
    pub said: String,
    pub held: Option<Held>,
}

/// How a device's picture held to the reference, at every `every`-th of its points: the first that parted from it,
/// if one did, and how far the farthest that did not was, in f32s, as the device is held (`holding`).
pub struct Held {
    pub every: usize,
    pub points: usize,
    pub part: Option<(f32, f32)>,
    pub farthest: u64,
    pub holding: String,
}

/// The census's names for how a picture held, in the order a row gives them.
pub const HELD: &str = "held\tbit for bit\tchecked\tfarthest";

impl Held {
    /// Whether every point checked is an answer its device could give.
    pub fn holds(&self) -> bool {
        self.part.is_none()
    }

    /// As the report says it.
    pub fn said(&self) -> String {
        let which = match self.every {
            1 => "every point".to_string(),
            every => format!("every {every}th point, {} of them,", self.points.div_ceil(every)),
        };
        match (self.part, self.farthest) {
            (None, 0) => format!("{which} agrees, in every colour, bit for bit"),
            (None, far) => format!(
                "{which} in every colour an answer its device could give, {}: the farthest {} from the reference",
                self.holding,
                device::f32s(far)
            ),
            (Some((x, y)), _) => format!("DIFFERS at x={x}, y={y}"),
        }
    }

    /// As the census keeps it, under `HELD`, its names first.
    pub fn rows(&self) -> String {
        let yes = |b: bool| if b { "yes" } else { "no" };
        let checked = self.points.div_ceil(self.every);
        format!("{HELD}\n{}\t{}\t{checked}\t{}\n", yes(self.holds()), yes(self.holds() && self.farthest == 0), self.farthest)
    }
}

/// A picture written as a PPM: a short heading, then a byte each of red, green and blue for every point. A NaN is
/// nothing, and what lies outside 0 to 1 is held to its nearer end.
fn write_picture(file: &str, side: usize, gave: &[Vec<f32>]) -> Result<(), String> {
    let byte = |colour: usize, point: usize| (gave[colour][point].clamp(0.0, 1.0) * 255.0).round() as u8;
    let rgb: Vec<u8> = (0..side * side).flat_map(|point| [byte(0, point), byte(1, point), byte(2, point)]).collect();
    write_ppm(file, side, side, &rgb)
}

/// Bytes of red, green and blue, row by row, written as a PPM of a width and a height.
pub fn write_ppm(file: &str, width: usize, height: usize, rgb: &[u8]) -> Result<(), String> {
    let mut bytes = format!("P6\n{width} {height}\n255\n").into_bytes();
    bytes.extend_from_slice(rgb);
    std::fs::write(file, bytes).map_err(|e| format!("{file}: {e}"))
}

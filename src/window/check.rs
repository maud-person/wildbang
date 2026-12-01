//! The window's shader held to the reference, offscreen: every maze, every way of walking; and the page laid over
//! the walk, held to the page `read` draws.

use super::drawer::*;
use crate::mazes::{self, Pose};
use crate::space::Space;
use std::time::Instant;

/// The window's pipeline for every maze by every way of walking it, made on the card offscreen, and a frame of each
/// drawn, read back, and held to what the card may give at every point (`device::Holding`), to the byte: a byte
/// drawn is allowed where it lies within a byte of the bytes of the least and the greatest answers there could be.
/// With a directory, each frame and its reference are written there, `M-W-card.ppm` and `M-W-reference.ppm` (the
/// maze's and the weave's places from 1): the gallery drawn on both columns, as the census keeps it.
pub fn check(side: u32, frames: Option<&str>) -> Result<Checked, String> {
    use crate::device::{Allowed, Device};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let card = crate::device::rtx_3080::card()?;
    let (device, queue) = (&card.device, &card.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as i32;
    let mut checked = Checked { frames: Vec::new(), pages: Vec::new() };
    if let Some(dir) = frames {
        std::fs::create_dir_all(dir).map_err(|e| format!("{dir}: {e}"))?;
    }
    // Every walk at once, shared among the machine's threads, each thread with a drawer of its own (so an eye of its
    // own on the card); each maze's space made once, its dangers reckoned once by whichever walk asks first.
    let mazes = mazes::gallery();
    let spaces: Vec<Space> = mazes.iter().map(Space::of).collect();
    let weaves = crate::walk::weaves();
    let walks: Vec<(usize, usize)> = (0..mazes.len()).flat_map(|m| (0..weaves.len()).map(move |w| (m, w))).collect();
    // One walk's frame on the card, drawn by this drawer, held to the reference at every point.
    let framed = |drawer: &Drawer, m: usize, w: usize| -> Result<Framed, String> {
        let (maze, space, weaving) = (&mazes[m], &spaces[m], &weaves[w]);
        let eye = Pose::of(maze.eye()).seen(1.0);
        let (_, arrows) = mazes::woven(space, weaving)?;
        let numbers: Vec<f32> = eye.numbers().into_iter().chain(arrows.still.iter().copied()).collect();
        let made = Instant::now();
        let pipeline = drawer.pipeline(device, format, &arrows).map_err(|e| format!("{}, {}: {e}", maze.name(), weaving))?;
        let making = made.elapsed();
        drawer.frame(queue, &eye, &arrows.still, side as f32, side as f32);
        let extent = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 };
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("frame"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let row = (side * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("back"),
            size: (row * side) as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        drawer.draw(&mut encoder, &target.create_view(&Default::default()), &pipeline);
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &back,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
            },
            extent,
        );
        queue.submit([encoder.finish()]);
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let bytes: Vec<u8> = back.slice(..).get_mapped_range().map_err(|e| e.to_string())?.to_vec();
        // At each point's middle: what the card may give, against the byte it drew.
        // The whole walk, looped, by the reference at every point, its turns after the end not taken.
        let whole = arrows.whole()?;
        let points: Vec<Vec<f32>> = (0..side * side)
            .map(|k| {
                [((k % side) as f32 + 0.5) / side as f32, ((k / side) as f32 + 0.5) / side as f32]
                    .into_iter()
                    .chain(numbers.iter().copied())
                    .collect()
            })
            .collect();
        let references = crate::represent::by_reference(&whole, &points);
        let (mut parted, mut farthest) = (0, 0);
        let (mut card_bytes, mut reference_bytes) = (Vec::new(), Vec::new());
        for j in 0..side {
            for i in 0..side {
                let (given, reference) = (&points[(j * side + i) as usize], &references[(j * side + i) as usize]);
                let drew = |c: usize| bytes[(j * row + i * 4) as usize + c] as i32;
                if frames.is_some() {
                    card_bytes.extend((0..3).map(|c| drew(c) as u8));
                    reference_bytes.extend((0..3).map(|c| byte(reference[c]) as u8));
                }
                let apart: [i32; 3] = std::array::from_fn(|c| (drew(c) - byte(reference[c])).abs());
                farthest = apart.into_iter().fold(farthest, i32::max);
                // The reference's answer is one the card may give, so a byte within one of its byte is held:
                // only where one is farther are the answers there could be asked for.
                let off: Vec<usize> = (0..3).filter(|&c| apart[c] > 1).collect();
                if off.is_empty() {
                    continue;
                }
                let allowed = Device::Rtx3080.holding().allowed(&whole, given);
                for c in off {
                    let held = match allowed[c] {
                        Allowed::Among(spread) if !spread.anything => byte(spread.lo) - 1 <= drew(c) && drew(c) <= byte(spread.hi) + 1,
                        Allowed::Among(_) => true,
                        Allowed::Bits(bits) => (drew(c) - byte(bits)).abs() <= 1,
                    };
                    parted += !held as usize;
                }
            }
        }
        if let Some(dir) = frames {
            let side = side as usize;
            crate::picture::write_ppm(&format!("{dir}/{}-{}-card.ppm", m + 1, w + 1), side, side, &card_bytes)?;
            crate::picture::write_ppm(&format!("{dir}/{}-{}-reference.ppm", m + 1, w + 1), side, side, &reference_bytes)?;
        }
        Ok(Framed {
            maze: m + 1,
            named: maze.name().to_string(),
            weave: w + 1,
            weaving: weaving.clone(),
            ms: making.as_secs_f64() * 1000.0,
            parted,
            farthest,
        })
    };
    let next = AtomicUsize::new(0);
    let had: Vec<std::sync::Mutex<Option<Result<Framed, String>>>> = walks.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            scope.spawn(|| {
                let drawer = Drawer::new(device);
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(m, w)) = walks.get(k) else { break };
                    *had[k].lock().expect("a walk's slot is not poisoned") = Some(framed(&drawer, m, w));
                }
            });
        }
    });
    // In the gallery's order, as one walk after another would have found them: up to the first that parts.
    for slot in had {
        let frame = slot.into_inner().expect("a walk's slot is not poisoned").expect("every walk is had")?;
        let parts = frame.parted > 0;
        checked.frames.push(frame);
        if parts {
            return Ok(checked);
        }
    }
    checked.pages = page(device, queue, format)?;
    Ok(checked)
}

/// What the window's check found: each walk's frame, and each page laid over the walk, held to the reference.
pub struct Checked {
    pub frames: Vec<Framed>,
    pub pages: Vec<Paged>,
}

/// A walk's frame on the card, held to the reference at every point: how long its shader took to make, how many
/// colours of points were not an answer the card may give, and the farthest any was, in bytes.
pub struct Framed {
    pub maze: usize,
    pub named: String,
    pub weave: usize,
    pub weaving: String,
    pub ms: f64,
    pub parted: usize,
    pub farthest: i32,
}

/// A page laid over the walk, held to `read`'s drawing of it: at which zoom (`None`, the reader's own), how many
/// glyphs over how many points, how many colours of points were not within a byte, and the farthest.
pub struct Paged {
    pub zoom: Option<f32>,
    pub glyphs: usize,
    pub width: usize,
    pub height: usize,
    pub parted: usize,
    pub farthest: i32,
}

/// The census's names for what the window's check found, a frame or a page a row: a page's row says `page`, and its
/// zoom, where a frame's says its maze and its weave.
pub const CHECKED: &str = "maze\tweave\theld\tparted\tfarthest\tms";

impl Checked {
    /// Whether every frame and every page held, and there was a frame to hold.
    pub fn holds(&self) -> bool {
        !self.frames.is_empty() && self.frames.iter().all(|f| f.parted == 0) && self.pages.iter().all(|p| p.parted == 0)
    }

    /// As the check says it: a line a frame, then the pages.
    pub fn said(&self) -> String {
        let frames = self.frames.iter().map(|f| {
            format!(
                "{:<26} {:<16} made in {:>6.1} ms; {}, the farthest {} of 255 from the reference\n",
                f.named,
                f.weaving,
                f.ms,
                match f.parted {
                    0 => "every point an answer the card may give".to_string(),
                    n => format!("{n} colours of points NOT an answer the card may give"),
                },
                f.farthest
            )
        });
        let pages = self.pages.iter().map(|p| {
            let zoom = p.zoom.map_or(String::new(), |z| format!("drawn again at {z} points an em, "));
            format!(
                "{zoom}a page of {} glyphs, {}×{} points: {}, the farthest {} of 255 from read's drawing\n",
                p.glyphs,
                p.width,
                p.height,
                match p.parted {
                    0 => "every point within a byte".to_string(),
                    n => format!("{n} colours of points NOT within a byte"),
                },
                p.farthest
            )
        });
        frames.chain(pages).collect()
    }

    /// As the census keeps it, under `CHECKED`.
    pub fn rows(&self) -> String {
        let held = |parted: usize| if parted == 0 { "yes" } else { "no" };
        let frames =
            self.frames.iter().map(|f| format!("{}\t{}\t{}\t{}\t{}\t{:.1}\n", f.maze, f.weave, held(f.parted), f.parted, f.farthest, f.ms));
        let pages = self.pages.iter().map(|p| {
            format!(
                "page\t{}\t{}\t{}\t{}\t\n",
                p.zoom.map_or("its own".to_string(), |z| z.to_string()),
                held(p.parted),
                p.parted,
                p.farthest
            )
        });
        std::iter::once(format!("{CHECKED}\n")).chain(frames).chain(pages).collect()
    }
}

/// A page that tries what a page can hold: headings, bold, signs from the math face, a script, an item, a fence.
const PAGE: &str = "# A page\n\nText with **bold**, signs ≤ → ∘ ² from another face, a script in stepⁿ, and a word \
longer than a row: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.\n\n\
## Two\n\n- an item, and **its bold**\n  1. a deeper one\n\n```\nkept   as   written\n```\n";

/// A page in LaTeX with a picture in ink, drawn again at another size, as the window draws a page whose zoom has
/// settled.
const ZOOMED: &str = "% bang: use std binding\n\\section{A disc}\n\nA disc of radius one, in ink.\n\n\\begin{figure}\n\
(sized 6 3 (ink-set (lambda (x y) (above 1 (+ (square x) (square y)))) (over -2 2 -1 1)))\n\\caption{A disc, $x^2 + y^2 \\le 1$.}\n\\end{figure}\n";

/// Points an em the page in LaTeX is drawn again at.
const ZOOM: f32 = 33.0;

/// The pages laid over the walk, each drawn offscreen at the zoom it was drawn for, read back, and held to `read`'s
/// drawing of it within a byte at every point: the card blends into bytes as it goes, the reference only at the end.
/// The reduced page at the reader's own size; the page in LaTeX, with a picture, drawn again at another
/// (`Reading::at`), as the window draws a page when its zoom has settled.
fn page(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Result<Vec<Paged>, String> {
    let faces = crate::read::font::Faces::new();
    let reduced = crate::read::Reading::of(PAGE, &faces, crate::read::POINTS);
    let mut zoomed = crate::read::Reading::of_file("zoomed.bangex.md", ZOOMED, &faces, crate::read::POINTS);
    zoomed.at(&faces, ZOOM);
    if zoomed.page.pictures.is_empty() {
        return Err("the page in LaTeX drew no picture".into());
    }
    Ok(vec![held(device, queue, format, &reduced, None)?, held(device, queue, format, &zoomed, Some(ZOOM))?])
}

/// A page drawn offscreen at the zoom it was drawn for, read back, and held to `read`'s drawing within a byte.
fn held(
    device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, reading: &crate::read::Reading, again: Option<f32>,
) -> Result<Paged, String> {
    use super::overlay::Overlay;
    use super::sight::Sight;
    let (width, height, reference) = crate::read::page::composite(&reading.page, &reading.quads, &reading.atlas, reading.points);
    let (w, h) = (width as u32, height as u32);
    let mut overlay = Overlay::new(device, format);
    overlay.take(device, queue, reading, (super::reader::Mode::Read, 0));
    let zoom = reading.points;
    overlay.frame(queue, Sight { pan: [w as f32 / 2.0 / zoom, h as f32 / 2.0 / zoom], zoom }, [w as f32, h as f32]);
    let extent = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("page"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let back = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("back"),
        size: (row * h) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let view = target.create_view(&Default::default());
    let mut encoder = device.create_command_encoder(&Default::default());
    // Black beneath, as the reference's page lies on nothing.
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("black"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    }));
    overlay.draw(&mut encoder, &view);
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &back,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
        },
        extent,
    );
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let bytes: Vec<u8> = back.slice(..).get_mapped_range().map_err(|e| e.to_string())?.to_vec();
    let (mut parted, mut farthest) = (0, 0);
    for j in 0..height {
        for i in 0..width {
            for c in 0..3 {
                let drew = bytes[j * row as usize + i * 4 + c] as i32;
                let apart = (drew - reference[(j * width + i) * 3 + c] as i32).abs();
                farthest = farthest.max(apart);
                parted += (apart > 1) as usize;
            }
        }
    }
    Ok(Paged { zoom: again, glyphs: reading.page.glyphs.len(), width, height, parted, farthest })
}

/// What the eye can tell apart, in bytes of a colour (maud's: about 4/255 to 8/255; a byte is far below it).
const EYE: [i32; 2] = [8, 4];

/// maud's horizon: at 60 frames a second, what the eye takes in over 8 frames (133 ms) reads as one picture, a
/// shear in it perhaps sensed but the picture read; so it is enough that by then 75% of pixels are within 8/255.
const HORIZON: usize = 8;
const ENOUGH: f64 = 75.0;
const FRAME_MS: f64 = 1000.0 / 60.0;

/// What a paced frame of the grinder may take: a sixtieth of a second, less room for showing and for the rest.
const PACED_MS: f64 = 12.0;

/// A flight: so many frames (two seconds at 60 a second), the eye cruising after a little push, a step forward and
/// a turn each frame.
const FLIGHT: usize = 120;
const FLIGHT_STEP: f32 = 1.0 / 120.0;
const FLIGHT_TURN: f32 = 0.25 / 60.0;

/// The eye a frame of a flight on: a step forward along its way, and a turn about its up.
fn flown(pose: Pose) -> Pose {
    let (c, s) = (FLIGHT_TURN.cos(), FLIGHT_TURN.sin());
    let forward: [f32; 3] = std::array::from_fn(|k| pose.forward[k] * c + pose.right[k] * s);
    let right: [f32; 3] = std::array::from_fn(|k| pose.right[k] * c - pose.forward[k] * s);
    Pose { at: std::array::from_fn(|k| pose.at[k] + pose.forward[k] * FLIGHT_STEP), forward, right, ..pose }
}

/// The grinder held to the walk drawn whole, and timed: for walks of the gallery, offscreen at `side` points a side,
/// the grinder run with every turn at once (the picture it settles to), held to the window's frame of the walk
/// whole within a byte. Then the eye's step: settled at the maze's eye, the eye moved on as a frame at a walk's pace
/// moves it (a fiftieth of a unit forward), at each of `budgets` turns a frame, every pixel holding its colour until
/// its new ray has ended, read as maud's eye reads it: the share of pixels within 8/255 of the picture from the new
/// eye by the 8th frame (133 ms at 60 frames a second), and frames until 75% are. Then a flight, as the eye flies in
/// cruise: two seconds of a step forward and a turn each frame, from a settled picture, each frame held to the walk
/// drawn whole from that frame's eye: the share of pixels within 8/255 over the flight, and over its worst 8 frames
/// running. It holds where 75% are within 8/255 by the step's 8th frame and over the flight's worst 8 frames, each
/// frame within a sixtieth of a second. Beside it the walk drawn whole, every turn every frame. Mazes by their places
/// from 1, every weave; the grinder streaming.
pub fn grind(side: u32, mazes_wanted: &[usize], weave: Option<&str>, budgets: &[u32]) -> Result<Vec<Ground>, String> {
    let card = crate::device::rtx_3080::card()?;
    let (device, queue) = (&card.device, &card.queue);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let drawer = Drawer::new(device);
    let gallery = mazes::gallery();
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("frame"),
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let mut ground = Vec::new();
    for &m in mazes_wanted {
        let maze = gallery.get(m.wrapping_sub(1)).ok_or_else(|| format!("there are {} mazes, from 1", gallery.len()))?;
        let space = Space::of(maze);
        let pose = Pose::of(maze.eye());
        let eye = pose.seen(1.0);
        let step = Pose { at: std::array::from_fn(|k| pose.at[k] + pose.forward[k] / 50.0), ..pose };
        let stepped = step.seen(1.0);
        for (w, weaving) in crate::walk::weaves().into_iter().enumerate() {
            if weave.is_some_and(|wanted| wanted != weaving) {
                continue;
            }
            let (_, arrows) = mazes::woven(&space, &weaving)?;
            let pixels = (side * side) as usize;
            // The picture the grinder settles to: every turn in one frame.
            let settle = |eye: &crate::walk::Eye<f32>| -> Result<(super::grinder::Grinder, Vec<u8>), String> {
                let mut grinder = super::grinder::Grinder::new(device);
                grinder.turns = arrows.turns as u32;
                let mut encoder = device.create_command_encoder(&Default::default());
                grinder.frame(device, queue, &mut encoder, &view, format, (m, w), &arrows, eye, &arrows.still, side, side)?;
                queue.submit([encoder.finish()]);
                let shown = grinder.shown(device, queue)?;
                Ok((grinder, shown))
            };
            let (_, settled) = settle(&eye)?;
            let (_, after) = settle(&stepped)?;
            // The walk drawn whole, as the window draws it, to hold the settled picture to.
            let pipeline = drawer.pipeline(device, format, &arrows)?;
            drawer.frame(queue, &eye, &arrows.still, side as f32, side as f32);
            let started = Instant::now();
            let mut encoder = device.create_command_encoder(&Default::default());
            drawer.draw(&mut encoder, &view, &pipeline);
            queue.submit([encoder.finish()]);
            device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            let whole_ms = started.elapsed().as_secs_f64() * 1000.0;
            let whole = frame_bytes(device, queue, &target, side)?;
            let farthest = (0..pixels)
                .flat_map(|p| (0..3).map(move |c| (p, c)))
                .map(|(p, c)| (settled[4 * p + c] as i32 - whole[4 * p + c] as i32).abs())
                .max()
                .unwrap_or(0);
            if farthest > 1 {
                ground.push(Ground { maze: maze.name().to_string(), weave: weaving.clone(), settled: farthest, measured: None });
                continue;
            }
            // The walk drawn whole from an eye, read back: what each frame of a flight is held to.
            let whole_from = |eye: &crate::walk::Eye<f32>| -> Result<Vec<u8>, String> {
                drawer.frame(queue, eye, &arrows.still, side as f32, side as f32);
                let mut encoder = device.create_command_encoder(&Default::default());
                drawer.draw(&mut encoder, &view, &pipeline);
                queue.submit([encoder.finish()]);
                frame_bytes(device, queue, &target, side)
            };
            let within = |shown: &[u8], truth: &[u8]| {
                (0..pixels).filter(|&p| (0..3).all(|c| (shown[4 * p + c] as i32 - truth[4 * p + c] as i32).abs() <= EYE[0])).count() as f64
                    / pixels as f64
                    * 100.0
            };
            // Paced (a budget of 0): the most turns, doubling to the walk's bound, whose frame keeps within 12 ms, as
            // the window's pacing would find them.
            let paced = |grinder_frame_ms: &dyn Fn(u32) -> Result<f64, String>| -> Result<u32, String> {
                let (mut turns, mut chosen) = (1u32, 1u32);
                while turns <= arrows.turns as u32 {
                    if grinder_frame_ms(turns)? > PACED_MS {
                        break;
                    }
                    chosen = turns;
                    turns *= 2;
                }
                Ok(chosen)
            };
            let frame_ms = |turns: u32| -> Result<f64, String> {
                let (mut grinder, _) = settle(&eye)?;
                grinder.turns = turns;
                // Timed in flight, where every frame has a new eye to start rays from.
                let (mut flying, started) = (pose, Instant::now());
                for _ in 0..8 {
                    flying = flown(flying);
                    let mut encoder = device.create_command_encoder(&Default::default());
                    grinder.frame(
                        device,
                        queue,
                        &mut encoder,
                        &view,
                        format,
                        (m, w),
                        &arrows,
                        &flying.seen(1.0),
                        &arrows.still,
                        side,
                        side,
                    )?;
                    queue.submit([encoder.finish()]);
                    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                }
                Ok(started.elapsed().as_secs_f64() * 1000.0 / 8.0)
            };
            for &asked in budgets {
                let budget = match asked {
                    0 => paced(&frame_ms)?,
                    turns => turns,
                };
                let (mut grinder, _) = settle(&eye)?;
                grinder.turns = budget;
                let (mut frames, mut spent) = (0, 0.0);
                let (mut by_horizon, mut to_enough, mut to_all) = ([0.0; 2], None, None);
                while (to_all.is_none() || frames < HORIZON) && frames < 4096 {
                    let started = Instant::now();
                    let mut encoder = device.create_command_encoder(&Default::default());
                    grinder.frame(device, queue, &mut encoder, &view, format, (m, w), &arrows, &stepped, &arrows.still, side, side)?;
                    queue.submit([encoder.finish()]);
                    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                    spent += started.elapsed().as_secs_f64();
                    frames += 1;
                    let shown = grinder.shown(device, queue)?;
                    let apart = |p: usize| (0..3).map(|c| (shown[4 * p + c] as i32 - after[4 * p + c] as i32).abs()).max().unwrap_or(0);
                    let share = |eye: i32| (0..pixels).filter(|&p| apart(p) <= eye).count() as f64 / pixels as f64 * 100.0;
                    let within = share(EYE[0]);
                    if frames == HORIZON {
                        by_horizon = [within, share(EYE[1])];
                    }
                    if to_enough.is_none() && within >= ENOUGH {
                        to_enough = Some(frames);
                    }
                    if to_all.is_none() && within >= 100.0 {
                        to_all = Some(frames);
                    }
                }
                let said = |n: Option<usize>| n.map_or("never".to_string(), |n| n.to_string());
                let _ = (to_all, by_horizon[1], spent, frames);
                // The flight, from the picture settled at the maze's eye.
                let (mut grinder, _) = settle(&eye)?;
                grinder.turns = budget;
                let (mut flying, mut shares, mut flown_ms) = (pose, Vec::with_capacity(FLIGHT), 0.0);
                for _ in 0..FLIGHT {
                    flying = flown(flying);
                    let at = flying.seen(1.0);
                    let started = Instant::now();
                    let mut encoder = device.create_command_encoder(&Default::default());
                    grinder.frame(device, queue, &mut encoder, &view, format, (m, w), &arrows, &at, &arrows.still, side, side)?;
                    queue.submit([encoder.finish()]);
                    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                    flown_ms += started.elapsed().as_secs_f64() * 1000.0;
                    let shown = grinder.shown(device, queue)?;
                    shares.push(within(&shown, &whole_from(&at)?));
                }
                let mean = shares.iter().sum::<f64>() / shares.len() as f64;
                // A frame's time, in flight: every frame has a new eye.
                let ms = flown_ms / FLIGHT as f64;
                let worst = shares.windows(HORIZON).map(|w| w.iter().sum::<f64>() / HORIZON as f64).fold(100.0, f64::min);
                let holds = by_horizon[0] >= ENOUGH && worst >= ENOUGH && ms <= FRAME_MS;
                ground.push(Ground {
                    maze: maze.name().to_string(),
                    weave: weaving.clone(),
                    settled: farthest,
                    measured: Some(Measured {
                        turns: if asked == 0 { format!("{budget}p") } else { budget.to_string() },
                        ms,
                        by_horizon: by_horizon[0],
                        to_enough: said(to_enough),
                        mean,
                        worst,
                        whole_ms,
                        holds,
                    }),
                });
            }
        }
    }
    Ok(ground)
}

/// A walk ground, as maud's eye reads it: the farthest its settled picture is from the walk drawn whole, in bytes; and,
/// where it settles to that picture, how it is seen at a budget of turns a frame (`Measured`).
pub struct Ground {
    pub maze: String,
    pub weave: String,
    pub settled: i32,
    pub measured: Option<Measured>,
}

/// The grinder at a budget, as the eye reads it: a frame's time in flight, the share within 8/255 by the 8th frame
/// of the eye's step and the frames to 75%, the share over a flight and over its worst 8 frames running, a frame of
/// the walk drawn whole, and whether it holds.
pub struct Measured {
    pub turns: String,
    pub ms: f64,
    pub by_horizon: f64,
    pub to_enough: String,
    pub mean: f64,
    pub worst: f64,
    pub whole_ms: f64,
    pub holds: bool,
}

/// The census's names for the grinder's measures, in the order a row gives them.
pub const GROUND: &str = "maze\tweave\tturns\tsettles\tms a frame\twithin 8 by 8th\tto 75\tflight mean\tflight worst 8\tms whole\tholds";

impl Ground {
    /// Whether it settles to the walk drawn whole, within a byte.
    pub fn settles(&self) -> bool {
        self.measured.is_some()
    }

    /// As the check says them: a table, a walk by a budget a line, or a walk that does not settle.
    pub fn said(ground: &[Ground]) -> String {
        let head = format!(
            "{:<34} {:<26} {:>6} {:>10} {:>13} {:>8} {:>13} {:>13} {:>10} {:>6}\n",
            "maze", "weave", "turns", "ms a frame", "8/255 by 8th", "to 75%", "flight mean", "worst 8", "ms whole", "holds"
        );
        let lines = ground.iter().map(|g| match &g.measured {
            None => format!(
                "{:<34} {:<26} the settled picture is {} of 255 from the walk drawn whole: NOT the same picture\n",
                g.maze, g.weave, g.settled
            ),
            Some(m) => format!(
                "{:<34} {:<26} {:>6} {:>10.3} {:>12.1}% {:>8} {:>12.1}% {:>12.1}% {:>10.3} {:>6}\n",
                g.maze,
                g.weave,
                m.turns,
                m.ms,
                m.by_horizon,
                m.to_enough,
                m.mean,
                m.worst,
                m.whole_ms,
                if m.holds { "yes" } else { "no" }
            ),
        });
        std::iter::once(head).chain(lines).collect()
    }

    /// As the census keeps them, under `GROUND`: a walk that does not settle is a row that does not, and holds not.
    pub fn rows(ground: &[Ground]) -> String {
        let lines = ground.iter().map(|g| match &g.measured {
            None => format!("{}\t{}\t\tno\t\t\t\t\t\t\tno\n", g.maze, g.weave),
            Some(m) => format!(
                "{}\t{}\t{}\tyes\t{:.3}\t{:.1}\t{}\t{:.1}\t{:.1}\t{:.3}\t{}\n",
                g.maze,
                g.weave,
                m.turns,
                m.ms,
                m.by_horizon,
                m.to_enough,
                m.mean,
                m.worst,
                m.whole_ms,
                if m.holds { "yes" } else { "no" }
            ),
        });
        std::iter::once(format!("{GROUND}\n")).chain(lines).collect()
    }
}

/// A frame drawn into a texture, read back: four bytes a pixel.
fn frame_bytes(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::Texture, side: u32) -> Result<Vec<u8>, String> {
    let row = (side * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let back = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("back"),
        size: (row * side) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &back,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
        },
        wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    let bytes = back.slice(..).get_mapped_range().map_err(|e| e.to_string())?.to_vec();
    Ok((0..side as usize).flat_map(|y| bytes[y * row as usize..y * row as usize + 4 * side as usize].to_vec()).collect())
}

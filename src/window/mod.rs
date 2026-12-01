//! A window onto the gallery, drawn on the card a ray a point.
//!
//! The picture is a walk's three arrows (`walk/`) said in WGSL (`wgsl.rs`): `start` from a point and the eye,
//! `step` taken in a loop of at most its walk's turns and left as soon as the walk has ended, and `finish` to a
//! colour. The same arrows the card's kernel and the reference run; only the loop is the window's own, and it is
//! the walk's bound, said as a loop rather than written out.
//!
//! The eye is moved by the walk too: its leap and doors written once a maze and run on `Float32` (`walk::Mover`), so
//! it goes through a door as a ray does,
//! its whole frame and the way it is going with it, and stops at a wall and slides along it. A door that turns or
//! mirrors turns or mirrors the eye, and nothing squares it back to the room's axes: the eye turns only about its
//! own, so what it gains from a door it keeps.
//!
//! Keys: W A S D move along the eye's way and across it, Space and Ctrl along its up, each the eye's own; held
//! together they go one way, never faster for being several. Moving is by a push: a small one on setting off and a
//! bigger one with Shift, then a speed that grows as long as the keys are held, quickly at first and ever more
//! slowly, without end; let go, it dies away. The mouse and the arrows turn the eye, as far as they are moved, any
//! way, without end; Q and E roll it. A click takes the mouse, a right click or Esc gives it back. `<` and `>` go
//! through the gallery, read as the characters they are, so a layout that has them on one key, with and without
//! Shift, has them both. Tab goes through the ways of walking. R puts the eye back where its maze says. C turns
//! cruise on and off: in cruise the eye coasts on almost without end, a page up or not, and bounces off a wall,
//! its speed mirrored across it; in control it dies away as before. Q and E roll as W A S D move: held, the spin
//! grows; let go, it dies away, slowly in cruise. G turns the grinder on and off (`grinder`: frameless drawing, each
//! pixel's walk kept on the card and taken a few turns further each frame, a frame as long as its budget, not its
//! slowest ray); T goes from turns a frame paced by the frame's time (as many as keep a sixtieth of a second, the
//! default) through 1, 2, 4 ... 64 and back; H goes through streaming (a pixel holds its
//! last colour, and a ray on its way when the eye moves runs on to its end first), restarting (it starts again at
//! once) and partial (a pixel shows where its ray has got to). Esc quits.
//! The title bar says where you are, how you walk, how fast, and how fast frames come.
//!
//! F1 cycles four modes (`reader`): the index, every markdown file under the working directory as a tree, j and k
//! moving a bar over its files, PageUp and PageDown a window of them, Home and End the first and last, Enter reading
//! the one picked; read, that file as a page over the walk (`overlay`), dimmed beneath, h j k l a tap a row or four
//! cells with a little drift after and held carrying it, PageUp and PageDown a window, Home and End its top and
//! bottom, each eased, C cruise on and off, the same cruise as flying's (a glide after h j k l held, or a throw,
//! dies over seconds); the REPL (`read::repl`), every key a letter of the line being said but Enter (said), Up and
//! Down (a line said before), Left, Right, Home, End, Backspace and Delete (editing), and Escape (cleared); and fly, the page put away and the keys the eye's again. In the index and read, the wheel
//! zooms about the mouse, the right button drags the page and throws it (`sight`), no key steers, the eye coasts to
//! rest. `--read` opens the window reading its file; without it, flying. Esc quits from any.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::maze::Maze;
use crate::mazes::{self, Pose};
use crate::space::Space;

mod check;
mod drawer;
mod grinder;
mod overlay;
mod raster;
mod reader;
mod sight;

pub use check::{Ground, check, grind};
use drawer::*;
use overlay::Overlay;
pub use raster::rastered;
use reader::{Mode, Reader};

/// The push on setting off, in a maze's units a second; and with Shift, or on taking Shift while moving (the
/// difference, then).
const PUSH: f32 = 0.6;
const FAST_PUSH: f32 = 2.0;
/// How fast the speed grows on setting off, in units a second each second, and how many times that with Shift.
/// It grows by `GROWTH / (1 + t / KNEE)` after t seconds held, so the speed is the push and `GROWTH · KNEE · ln(1 +
/// t / KNEE)`: quick at first, ever slower, and without end.
const GROWTH: f32 = 1.5;
const FAST: f32 = 3.0;
const KNEE: f32 = 1.0;
/// Seconds in which what is not along the way the keys ask dies to a third of itself (the eye steers), and in which
/// all of it does once the keys are let go (the eye coasts to a stop).
const STEER: f32 = 0.15;
const COAST: f32 = 0.5;
/// In cruise, the seconds in which a coasting eye's speed dies to a third: so long it hardly dies at all.
const CRUISE: f32 = 120.0;
/// Rolling (Q, E) as moving is: held, the spin grows by so many radians a second each second, up to the most; let
/// go, it dies as a coasting eye's speed does (`COAST`), or in cruise over so many seconds.
const ROLLING: f32 = 4.0;
const MOST_ROLL: f32 = 3.0;
const ROLL_CRUISE: f32 = 20.0;
/// How far from a wall the eye stops.
const MARGIN: f32 = 0.05;
/// Radians a pixel of the mouse turns the eye; and a second of an arrow key, or of Q or E.
const MOUSE: f32 = 0.0025;
const KEYS: f32 = 1.6;

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// An eye turned about its own axes: across, about its up, towards its right; upward, about its right, towards its
/// up; and rolled, about its way forward, its up towards its right. Each in the eye's own frame, so a frame turned
/// over by a mirror turns as it looks, and nothing is bounded: it turns as far as it is turned.
fn turned(pose: Pose, across: f32, upward: f32, roll: f32) -> Pose {
    let spin = |a: [f32; 3], b: [f32; 3], angle: f32| {
        let (s, c) = angle.sin_cos();
        (std::array::from_fn(|k| a[k] * c + b[k] * s), std::array::from_fn(|k| b[k] * c - a[k] * s))
    };
    let (forward, right) = spin(pose.forward, pose.right, across);
    let (forward, up) = spin(forward, pose.up, upward);
    let (up, right) = spin(up, right, roll);
    Pose { forward, up, right, ..pose }.squared()
}

/// What the card needs to draw in the window.
struct Gfx {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    drawer: Drawer,
    /// A pipeline for each maze and way of walking it, made when first wanted, and its arrows.
    pipelines: HashMap<(usize, usize), wgpu::RenderPipeline>,
    walks: HashMap<(usize, usize), crate::walk::Arrows>,
    /// Frameless drawing: each pixel's walk kept on the card and taken a few turns further each frame.
    grinder: grinder::Grinder,
    /// The page over the walk.
    overlay: Overlay,
}

/// The window, and where in the gallery it is.
struct App {
    gallery: Vec<Maze>,
    spaces: Vec<Space>,
    /// What moves the eye through each maze's space, written the first time it moves there.
    movers: HashMap<usize, crate::walk::Mover>,
    maze: usize,
    weaving: usize,
    eye: Pose,
    /// The moment the maze is seen at: seconds since the eye was put where its maze says, where the maze says t.
    moment: f32,
    /// How the eye is going, in a maze's units a second, in the room it is in.
    velocity: [f32; 3],
    /// How long the keys that move it have been held, in seconds: 0 when none is; and whether Shift was, then.
    driven: f32,
    /// Cruise (C): the eye coasts on almost without end, and bounces off a wall; else control, as it was.
    cruise: bool,
    /// Whether the working directory is marked.
    marked: bool,
    /// Whether the window grinds (frameless: each pixel's walk taken a few turns further a frame) or draws every
    /// walk whole each frame.
    grinding: bool,
    /// How fast the eye rolls about its way, radians a second (E one way, Q the other).
    rolling: f32,
    fast: bool,
    gfx: Option<Gfx>,
    held: HashSet<KeyCode>,
    grabbed: bool,
    last: Instant,
    /// Frames since the title last said its numbers, and when.
    frames: (u32, Instant),
    trouble: Option<String>,
    /// What is read, and the mode; where the mouse is in the window, and when it last moved.
    reader: Option<Reader>,
    cursor: [f32; 2],
    moved: Instant,
}

impl App {
    fn init(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let attributes = Window::default_attributes().with_title("wildbang").with_inner_size(LogicalSize::new(1280, 720));
        let window = Arc::new(event_loop.create_window(attributes).map_err(|e| e.to_string())?);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let mut config =
            surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("the card cannot draw to this window")?;
        // A colour is written as the number it is, as in a picture's file: the surface is not to encode it again.
        let formats = surface.get_capabilities(&adapter).formats;
        config.format = formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(config.format);
        config.present_mode = wgpu::PresentMode::Fifo;
        surface.configure(&device, &config);
        let drawer = Drawer::new(&device);
        let overlay = Overlay::new(&device, config.format);
        let grinder = grinder::Grinder::new(&device);
        self.gfx = Some(Gfx {
            window,
            surface,
            config,
            device,
            queue,
            drawer,
            pipelines: HashMap::new(),
            walks: HashMap::new(),
            grinder,
            overlay,
        });
        Ok(())
    }

    /// The pipeline for the maze and the way of walking it now, made if it has not been.
    fn pipeline(&mut self) -> Result<(), String> {
        let key = (self.maze, self.weaving);
        let space = &self.spaces[self.maze];
        let Some(gfx) = &mut self.gfx else {
            return Ok(());
        };
        if !gfx.pipelines.contains_key(&key) {
            let (_, arrows) = mazes::woven(space, &crate::walk::weaves()[self.weaving])?;
            let pipeline = gfx.drawer.pipeline(&gfx.device, gfx.config.format, &arrows)?;
            gfx.pipelines.insert(key, pipeline);
            gfx.walks.insert(key, arrows);
        }
        Ok(())
    }

    /// Go to another maze of the gallery, the eye where it says.
    fn go_to(&mut self, maze: usize) {
        self.maze = maze;
        self.eye = Pose::of(self.gallery[maze].eye());
        (self.velocity, self.driven, self.fast, self.moment) = ([0.0; 3], 0.0, false, 0.0);
    }

    /// Whether a page is up (the index or a file read), and the keys its.
    fn reading(&self) -> bool {
        self.reader.as_ref().is_some_and(|r| r.mode != Mode::Fly)
    }

    /// The page shown moved as it is moving and as h j k l held ask, for so long: in the index, h and l only.
    fn read(&mut self, seconds: f32) {
        let held = |code: KeyCode| self.held.contains(&code) as i32 as f32;
        let across = held(KeyCode::KeyL) - held(KeyCode::KeyH);
        let down = held(KeyCode::KeyJ) - held(KeyCode::KeyK);
        let fast = self.held.contains(&KeyCode::ShiftLeft) || self.held.contains(&KeyCode::ShiftRight);
        let screen = self.screen();
        let Some(reader) = &mut self.reader else { return };
        let keys = match reader.mode {
            Mode::Read => [across, down],
            // In the REPL h j k l are letters of the line being said.
            Mode::Repl => [0.0, 0.0],
            _ => [across, 0.0],
        };
        let cruise = self.cruise;
        if let Some(shown) = reader.shown() {
            let sight = shown.seen(screen);
            shown.motion.cruise = cruise;
            shown.sight = Some(shown.motion.step(sight, keys, fast, seconds, &shown.reading.page));
        }
    }

    /// Move and turn the eye as the held keys ask, for so long. While the page is up, no key steers.
    fn act(&mut self, seconds: f32) {
        let steering = !self.reading();
        let held = |codes: &[KeyCode]| steering && codes.iter().any(|c| self.held.contains(c));
        let axis = |plus: &[KeyCode], minus: &[KeyCode]| held(plus) as i32 as f32 - held(minus) as i32 as f32;
        let ahead = axis(&[KeyCode::KeyW], &[KeyCode::KeyS]);
        let side = axis(&[KeyCode::KeyD], &[KeyCode::KeyA]);
        let rise = axis(&[KeyCode::Space], &[KeyCode::ControlLeft, KeyCode::ControlRight]);
        let fast = held(&[KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        let eye = self.eye;
        // The ways the keys ask, each the eye's own, summed and made one long: the way, not how many keys.
        let wish: [f32; 3] = std::array::from_fn(|k| eye.forward[k] * ahead + eye.right[k] * side + eye.up[k] * rise);
        let long = dot(wish, wish).sqrt();
        let v = self.velocity;
        self.velocity = match long > 0.0 {
            true => {
                let way = wish.map(|w| w / long);
                // What is going the way asked is kept, and pushed on; what is going backwards or aside dies away.
                let along = dot(v, way);
                let aside = (-seconds / STEER).exp();
                let push = match (self.driven == 0.0, fast && !self.fast) {
                    (true, true) => FAST_PUSH,
                    (true, false) => PUSH,
                    (false, true) => FAST_PUSH - PUSH,
                    (false, false) => 0.0,
                };
                let growth = GROWTH * if fast { FAST } else { 1.0 } / (1.0 + self.driven / KNEE);
                let onward = along.max(0.0) + along.min(0.0) * aside + push + growth * seconds;
                self.driven += seconds;
                std::array::from_fn(|k| way[k] * onward + (v[k] - way[k] * along) * aside)
            }
            false => {
                self.driven = 0.0;
                let kept = (-seconds / if self.cruise { CRUISE } else { COAST }).exp();
                match dot(v, v).sqrt() * kept < 1e-3 {
                    true => [0.0; 3],
                    false => v.map(|x| x * kept),
                }
            }
        };
        self.fast = fast && long > 0.0;
        let way = self.velocity.map(|x| x * seconds);
        let asked = dot(way, way).sqrt();
        if asked > 0.0 {
            let space = &self.spaces[self.maze];
            let mover = self.movers.entry(self.maze).or_insert_with(|| crate::walk::Mover::of(space));
            let mut carried = [eye.forward, eye.up, eye.right, self.velocity];
            let (room, at, went) = mover.moved(eye.room, eye.at, way, MARGIN, &mut carried, self.moment);
            let [forward, up, right, velocity] = carried;
            // Through a door the frame's ways go each by itself, and may come out a little askew: squared up again.
            self.eye = Pose { room, at, forward, up, right }.squared();
            // What a wall held back of the move is lost of the speed.
            // What a wall held back of the move is lost of the speed; in cruise it is turned back instead: the part
            // of the move the wall took away points into it, so the speed is mirrored across it. Through a door the
            // frame is the far room's, and nothing is mirrored. Only where the mover says a wall held back a part of the
            // move worth the name: what rounding leaves of a free move points anywhere, and would shake the eye.
            let held = std::array::from_fn::<f32, 3, _>(|k| way[k] - (at[k] - eye.at[k]));
            let into = dot(held, held).sqrt();
            self.velocity = match self.cruise && room == eye.room && went < 0.99 * asked && into > 0.01 * asked {
                true => {
                    let n = held.map(|x| x / into);
                    let along = dot(velocity, n);
                    std::array::from_fn(|k| velocity[k] - 2.0 * along.max(0.0) * n[k])
                }
                false => velocity.map(|x| x * (went / asked).min(1.0)),
            };
        }
        let across = axis(&[KeyCode::ArrowRight], &[KeyCode::ArrowLeft]);
        let upward = axis(&[KeyCode::ArrowUp], &[KeyCode::ArrowDown]);
        let roll = axis(&[KeyCode::KeyE], &[KeyCode::KeyQ]);
        self.rolling = match roll != 0.0 {
            true => (self.rolling + roll * ROLLING * seconds).clamp(-MOST_ROLL, MOST_ROLL),
            false => {
                let kept = self.rolling * (-seconds / if self.cruise { ROLL_CRUISE } else { COAST }).exp();
                if kept.abs() < 1e-3 { 0.0 } else { kept }
            }
        };
        if across != 0.0 || upward != 0.0 || self.rolling != 0.0 {
            self.eye = turned(self.eye, across * KEYS * seconds, upward * KEYS * seconds, self.rolling * seconds);
        }
    }

    /// The window's size, in points.
    fn screen(&self) -> [f32; 2] {
        self.gfx.as_ref().map_or([1.0, 1.0], |gfx| [gfx.config.width as f32, gfx.config.height as f32])
    }

    /// A key of the reader's: F1 in any mode, and the index's and the page's own. Whether it was one.
    fn page_key(&mut self, code: KeyCode, logical: &Key, repeat: bool) -> bool {
        let screen = self.screen();
        // C turns cruise on and off reading as it does flying: one cruise for both.
        if code == KeyCode::KeyC && !repeat && self.reading() {
            self.cruise = !self.cruise;
            return true;
        }
        let Some(reader) = &mut self.reader else { return false };
        if code == KeyCode::F1 || (self.marked && (matches!(logical, Key::Character(c) if c.as_str() == "§") || code == KeyCode::Backquote))
        {
            if !repeat {
                reader.cycle();
            }
            if reader.mode != Mode::Fly {
                self.grab(false);
            }
            return true;
        }
        match reader.mode {
            Mode::Fly => false,
            Mode::Repl => {
                let repl = &mut reader.repl;
                match (code, logical) {
                    (KeyCode::Enter | KeyCode::NumpadEnter, _) if !repeat => repl.enter(),
                    (KeyCode::Backspace, _) => repl.erase(true),
                    (KeyCode::Delete, _) => repl.erase(false),
                    (KeyCode::ArrowLeft, _) => repl.moved(-1),
                    (KeyCode::ArrowRight, _) => repl.moved(1),
                    (KeyCode::Home, _) => repl.jump(false),
                    (KeyCode::End, _) => repl.jump(true),
                    (KeyCode::ArrowUp, _) => repl.recall(true),
                    (KeyCode::ArrowDown, _) => repl.recall(false),
                    (KeyCode::Escape, _) => repl.clear(),
                    (_, Key::Named(winit::keyboard::NamedKey::Space)) => repl.typed(" "),
                    (_, Key::Character(text)) => repl.typed(text),
                    _ => return false,
                }
                reader.repl_changed();
                true
            }
            Mode::Index => {
                let window = reader.a_window_of_files(screen);
                let by = match code {
                    KeyCode::KeyJ | KeyCode::ArrowDown => 1,
                    KeyCode::KeyK | KeyCode::ArrowUp => -1,
                    KeyCode::PageDown => window,
                    KeyCode::PageUp => -window,
                    KeyCode::End => isize::MAX / 2,
                    KeyCode::Home => -isize::MAX / 2,
                    KeyCode::Enter | KeyCode::NumpadEnter if !repeat => {
                        if let Err(e) = reader.open_picked() {
                            self.title(&e);
                        }
                        return true;
                    }
                    KeyCode::KeyH | KeyCode::KeyL if !repeat => {
                        tap(&mut reader.index, if code == KeyCode::KeyL { 1.0 } else { -1.0 }, 0.0, screen);
                        return true;
                    }
                    _ => return false,
                };
                reader.pick(by, screen);
                true
            }
            Mode::Read => {
                if repeat {
                    return false;
                }
                let Some(shown) = reader.file.as_mut() else { return false };
                let sight = shown.seen(screen);
                let page = &shown.reading.page;
                match code {
                    KeyCode::KeyH => tap(shown, -1.0, 0.0, screen),
                    KeyCode::KeyL => tap(shown, 1.0, 0.0, screen),
                    KeyCode::KeyK => tap(shown, 0.0, -1.0, screen),
                    KeyCode::KeyJ => tap(shown, 0.0, 1.0, screen),
                    KeyCode::PageDown => shown.motion.paged(sight, 1.0, screen, page),
                    KeyCode::PageUp => shown.motion.paged(sight, -1.0, screen, page),
                    KeyCode::Home => shown.motion.eased_to(sight, sight::Sight::top(page, sight.zoom, screen), page),
                    KeyCode::End => shown.motion.eased_to(sight, sight::Sight::bottom(page, sight.zoom, screen), page),
                    _ => return false,
                }
                true
            }
        }
    }

    /// The page shown, if one is, with how it is seen.
    fn shown(&mut self) -> Option<&mut reader::Shown> {
        let screen = self.screen();
        let shown = self.reader.as_mut()?.shown()?;
        shown.seen(screen);
        Some(shown)
    }

    /// Say something in the title until the next second's numbers.
    fn title(&self, said: &str) {
        if let Some(gfx) = &self.gfx {
            gfx.window.set_title(&format!("wildbang · {said}"));
        }
    }

    fn grab(&mut self, on: bool) {
        let Some(gfx) = &self.gfx else { return };
        self.grabbed = on;
        let _ = match on {
            true => gfx.window.set_cursor_grab(CursorGrabMode::Locked).or_else(|_| gfx.window.set_cursor_grab(CursorGrabMode::Confined)),
            false => gfx.window.set_cursor_grab(CursorGrabMode::None),
        };
        gfx.window.set_cursor_visible(!on);
    }

    fn frame(&mut self) {
        let now = Instant::now();
        let seconds = (now - self.last).as_secs_f32().min(0.1);
        self.last = now;
        self.act(seconds);
        // Time goes on where the maze says t: the moment it is seen at, one number a frame.
        if self.spaces[self.maze].moves() {
            self.moment += seconds;
        }
        self.read(seconds);
        if let Err(e) = self.pipeline() {
            self.trouble = Some(e);
            return;
        }
        let Some(gfx) = &mut self.gfx else { return };
        let texture = match gfx.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                gfx.surface.configure(&gfx.device, &gfx.config);
                return;
            }
            _ => return,
        };
        let (w, h) = (gfx.config.width as f32, gfx.config.height as f32);
        let view = texture.texture.create_view(&Default::default());
        let mut encoder = gfx.device.create_command_encoder(&Default::default());
        let (key, eye) = ((self.maze, self.weaving), self.eye.seen(w / h));
        let frame: Vec<f32> = crate::walk::frame(&self.spaces[self.maze]).iter().map(|_| self.moment).collect();
        match self.grinding {
            true => {
                let walk = &gfx.walks[&key];
                gfx.grinder.paced(seconds, walk.turns);
                let ground = gfx.grinder.frame(
                    &gfx.device,
                    &gfx.queue,
                    &mut encoder,
                    &view,
                    gfx.config.format,
                    key,
                    walk,
                    &eye,
                    &frame,
                    w as u32,
                    h as u32,
                );
                if let Err(e) = ground {
                    self.trouble = Some(e);
                    return;
                }
            }
            false => {
                gfx.drawer.frame(&gfx.queue, &eye, &frame, w, h);
                gfx.drawer.draw(&mut encoder, &view, &gfx.pipelines[&key]);
            }
        }
        if let Some(reader) = &mut self.reader
            && reader.mode != Mode::Fly
        {
            // A page whose zoom has settled is drawn again at its size before it is taken.
            reader.settle();
            let of = (reader.mode, reader.changed);
            if let Some(shown) = reader.shown() {
                let sight = shown.seen([w, h]);
                if !gfx.overlay.holds(of) {
                    gfx.overlay.take(&gfx.device, &gfx.queue, &shown.reading, of);
                }
                gfx.overlay.frame(&gfx.queue, sight, [w, h]);
                gfx.overlay.draw(&mut encoder, &view);
            }
        }
        gfx.queue.submit([encoder.finish()]);
        gfx.window.pre_present_notify();
        gfx.queue.present(texture);
        // The title, once a second.
        self.frames.0 += 1;
        let since = self.frames.1.elapsed().as_secs_f32();
        if since >= 1.0 {
            let fps = self.frames.0 as f32 / since;
            self.frames = (0, Instant::now());
            let maze = &self.gallery[self.maze];
            let at = self.eye.at;
            if let Some(reader) = &mut self.reader
                && reader.mode != Mode::Fly
            {
                let (mode, files, picked) = (reader.mode, reader.files.len(), reader.picked);
                let shown = reader.shown().expect("a page is up");
                let sight = shown.sight.unwrap_or(sight::Sight { pan: [0.0, 0.0], zoom: shown.reading.points });
                let zoom = sight.zoom / crate::read::POINTS * 100.0;
                let said = match mode {
                    Mode::Index => format!("the index · file {} of {files} · j k pick, Enter reads", picked + 1),
                    Mode::Repl => "the REPL · Enter says the line, Up and Down bring one back, Escape clears it".to_string(),
                    _ => {
                        let row = (sight.pan[1] / shown.reading.page.height * shown.reading.rows.len() as f32).round();
                        format!("reading {} · about row {row:.0} of {}", shown.name, shown.reading.rows.len())
                    }
                };
                let cruising = if self.cruise { " · cruising" } else { "" };
                gfx.window.set_title(&format!("wildbang · {said} · {zoom:.0}%{cruising} · F1 to cycle · {fps:.0} frames a second"));
                return;
            }
            gfx.window.set_title(
                &(format!(
                    "wildbang · {}/{} {} · {} · in {} at ({:.2}, {:.2}, {:.2}) going {:.2}{} · {fps:.0} frames a second",
                    self.maze + 1,
                    self.gallery.len(),
                    maze.name(),
                    crate::walk::weaves()[self.weaving],
                    maze.rooms()[self.eye.room].name(),
                    at[0],
                    at[1],
                    at[2],
                    dot(self.velocity, self.velocity).sqrt(),
                    if self.cruise { ", cruising" } else { "" }
                ) + &match self.grinding {
                    true => format!(
                        " · grinding {} turns a frame{}, {}",
                        gfx.grinder.turns,
                        if gfx.grinder.auto { ", paced" } else { "" },
                        match (gfx.grinder.hold, gfx.grinder.restart) {
                            (true, false) => "streaming",
                            (true, true) => "restarting",
                            _ => "partial",
                        }
                    ),
                    false => String::new(),
                }),
            );
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_none()
            && let Err(e) = self.init(event_loop)
        {
            self.trouble = Some(e);
            event_loop.exit();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                if let Some(gfx) = &mut self.gfx {
                    (gfx.config.width, gfx.config.height) = (size.width, size.height);
                    gfx.surface.configure(&gfx.device, &gfx.config);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let reading = self.reading();
                let cursor = self.cursor;
                let still = self.moved.elapsed().as_secs_f32();
                match (state, button, reading) {
                    (ElementState::Pressed, MouseButton::Right, true) => {
                        if let Some(shown) = self.shown() {
                            shown.motion.grab(cursor);
                        }
                    }
                    (ElementState::Released, MouseButton::Right, _) => {
                        if let Some(shown) = self.shown() {
                            let sight = shown.sight.expect("seen");
                            shown.motion.let_go(sight, still);
                        }
                    }
                    (ElementState::Pressed, button, _) => self.grab(button == MouseButton::Left && !reading),
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let seconds = self.moved.elapsed().as_secs_f32();
                (self.cursor, self.moved) = ([position.x as f32, position.y as f32], Instant::now());
                let cursor = self.cursor;
                if self.reading()
                    && let Some(shown) = self.shown()
                    && shown.motion.dragging()
                {
                    let sight = shown.sight.expect("seen");
                    shown.sight = Some(shown.motion.dragged(sight, cursor, seconds, &shown.reading.page));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                let (screen, cursor) = (self.screen(), self.cursor);
                if self.reading()
                    && let Some(shown) = self.shown()
                {
                    let sight = shown.sight.expect("seen");
                    shown.sight = Some(sight.zoomed(lines, cursor, screen, &shown.reading.page));
                    shown.zoomed = Some(std::time::Instant::now());
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Released {
                    self.held.remove(&code);
                    return;
                }
                self.held.insert(code);
                if self.page_key(code, &event.logical_key, event.repeat) || event.repeat {
                    return;
                }
                if self.reading() {
                    if code == KeyCode::Escape {
                        event_loop.exit();
                    }
                    return;
                }
                let count = self.gallery.len();
                if let Key::Character(c) = &event.logical_key {
                    match c.as_str() {
                        "<" => return self.go_to((self.maze + count - 1) % count),
                        ">" => return self.go_to((self.maze + 1) % count),
                        _ => {}
                    }
                }
                match code {
                    KeyCode::Tab => self.weaving = (self.weaving + 1) % crate::walk::weaves().len(),
                    KeyCode::KeyR => self.go_to(self.maze),
                    KeyCode::KeyC => self.cruise = !self.cruise,
                    KeyCode::KeyG => self.grinding = !self.grinding,
                    KeyCode::KeyT => {
                        // Paced by the frame's time, then 1, 2, 4 ... 64 turns a frame, and paced again.
                        if let Some(gfx) = &mut self.gfx {
                            let g = &mut gfx.grinder;
                            (g.auto, g.turns) = match (g.auto, g.turns) {
                                (true, _) => (false, 1),
                                (false, t) if t >= 64 => (true, 8),
                                (false, t) => (false, t * 2),
                            };
                        }
                    }
                    KeyCode::KeyH => {
                        // Streaming (held, a ray runs on), restarting (held, a ray starts again), partial (not held).
                        if let Some(gfx) = &mut self.gfx {
                            let g = &mut gfx.grinder;
                            (g.hold, g.restart) = match (g.hold, g.restart) {
                                (true, false) => (true, true),
                                (true, true) => (false, false),
                                _ => (true, false),
                            };
                        }
                    }
                    KeyCode::Escape if self.grabbed => self.grab(false),
                    KeyCode::Escape => event_loop.exit(),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                self.frame();
                if self.trouble.is_some() {
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (true, DeviceEvent::MouseMotion { delta: (dx, dy) }) = (self.grabbed, event) {
            self.eye = turned(self.eye, dx as f32 * MOUSE, -dy as f32 * MOUSE, 0.0);
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(gfx) = &self.gfx {
            gfx.window.request_redraw();
        }
    }
}

/// A tap of h j k l on a page shown: a row down or up, or four cells across, eased, with a little drift after.
fn tap(shown: &mut reader::Shown, across: f32, down: f32, screen: [f32; 2]) {
    let sight = shown.seen(screen);
    let page = &shown.reading.page;
    let cell = (page.width - 2.0 * crate::read::page::MARGIN) / crate::read::page::COLUMNS as f32;
    shown.motion.tapped(sight, across, down, cell, page);
}

/// Open the window on a maze of the gallery, and walk until it is closed; with a file to read, its page laid over.
pub fn run(maze: usize, weaving: usize, read: Option<&str>) -> Result<(), String> {
    let reader = Some(Reader::new(read)?);
    let gallery = mazes::gallery();
    let spaces = gallery.iter().map(Space::of).collect();
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let eye = Pose::of(gallery[maze].eye());
    let mut app = App {
        gallery,
        spaces,
        movers: HashMap::new(),
        maze,
        weaving,
        eye,
        moment: 0.0,
        velocity: [0.0; 3],
        driven: 0.0,
        cruise: false,
        marked: std::path::Path::new(".maud").is_file(),
        grinding: false,
        rolling: 0.0,
        fast: false,
        gfx: None,
        held: HashSet::new(),
        grabbed: false,
        last: Instant::now(),
        frames: (0, Instant::now()),
        trouble: None,
        reader,
        cursor: [0.0, 0.0],
        moved: Instant::now(),
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    app.trouble.map_or(Ok(()), Err)
}

//! How a page is seen, and how it moves.
//!
//! A `Sight` is the page's point at the window's middle, in ems, and how many of the window's points an em is. A
//! `Motion` moves it, a frame at a time, three ways that add together:
//!
//! - **eased**: a key that asks for a place (PageUp and PageDown a window less two rows, Home the top, End the
//!   bottom, a tap of h j k l a row or four cells) goes there over a moment, quickly at first and slowing to a stop
//!   on it; asked again on the way, it goes on from where it was going to;
//! - **gliding**: a speed that dies away, given by a key held (h j k l, after a moment, carry the page while held,
//!   and it coasts on when let go), by a tap (a little drift after its row), or by a throw; in cruise (C, as when
//!   flying) a glide after a key held or a throw dies over seconds, not a fraction of one, while a tap's drift
//!   still settles at once, so a tap stays a row;
//! - **dragged**: with the right button held the page goes with the mouse, the page's point under it kept under it;
//!   let go while it is moving, the page is thrown, and glides.
//!
//! The page's point at the middle is never moved off the page; a glide that meets an edge stops there. No card is
//! held, so its tests need no window.

use crate::read::page::{LEADING, Page};

/// How the page is seen: its point at the window's middle, in ems, and the window's points an em.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Sight {
    pub pan: [f32; 2],
    pub zoom: f32,
}

/// The least and most points an em, and how much a line of the wheel zooms.
const NEAREST: f32 = 6.0;
const FARTHEST: f32 = 120.0;
const NOTCH: f32 = 1.1;

impl Sight {
    /// The page's middle at a height: the window's middle at the page's middle across, and so far down.
    fn at(page: &Page, zoom: f32, down: f32) -> Sight {
        Sight { pan: [page.width / 2.0, down], zoom }.held(page)
    }

    /// The page's top, across its middle, at so many points an em, in a window of a size.
    pub fn top(page: &Page, zoom: f32, screen: [f32; 2]) -> Sight {
        Sight::at(page, zoom, screen[1] / 2.0 / zoom)
    }

    /// The page's bottom, across its middle.
    pub fn bottom(page: &Page, zoom: f32, screen: [f32; 2]) -> Sight {
        Sight::at(page, zoom, page.height - screen[1] / 2.0 / zoom)
    }

    /// The page's point under a point of the window.
    pub fn under(&self, at: [f32; 2], screen: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|k| self.pan[k] + (at[k] - screen[k] / 2.0) / self.zoom)
    }

    /// Kept on the page: its middle never past the page's edges.
    pub fn held(self, page: &Page) -> Sight {
        Sight { pan: [self.pan[0].clamp(0.0, page.width), self.pan[1].clamp(0.0, page.height)], ..self }
    }

    /// Zoomed by so many lines of the wheel about a point of the window, the page's point there kept there.
    pub fn zoomed(self, lines: f32, at: [f32; 2], screen: [f32; 2], page: &Page) -> Sight {
        let kept = self.under(at, screen);
        let zoom = (self.zoom * NOTCH.powf(lines)).clamp(NEAREST, FARTHEST);
        Sight { pan: std::array::from_fn(|k| kept[k] - (at[k] - screen[k] / 2.0) / zoom), zoom }.held(page)
    }
}

/// Seconds an eased move to a place far off takes, and one of a tap.
const EASED: f32 = 0.3;
const TAPPED: f32 = 0.12;
/// Seconds h j k l are held before they carry the page; window points a second they carry it, and so many times
/// that with Shift.
const HOLD: f32 = 0.25;
const CARRIED: f32 = 600.0;
const FAST: f32 = 3.0;
/// The drift after a tap, in rows a second; and the seconds in which a glide dies to a third of itself: after a
/// key, and after a throw.
const DRIFT: f32 = 1.5;
const KEY_GLIDE: f32 = 0.3;
const THROW_GLIDE: f32 = 0.6;
/// In cruise, the seconds in which a glide after a key held or a throw dies to a third.
const CRUISE_GLIDE: f32 = 5.0;
/// A glide slower than this, in window points a second, is at rest; a throw faster than this is held to it.
const RESTING: f32 = 2.0;
const HARDEST: f32 = 9000.0;
/// Seconds the mouse may be still before letting go and still throw.
const STILL: f32 = 0.06;

/// An eased move: from where, to where, and how far through its time.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Eased {
    from: [f32; 2],
    to: [f32; 2],
    took: f32,
    lasts: f32,
}

/// Quick at first, slowing to a stop: the cube's ease out.
fn ease(s: f32) -> f32 {
    1.0 - (1.0 - s).powi(3)
}

/// How a page is moving: a speed in ems a second and how fast it dies, an eased move, the right button's drag
/// (where the mouse was, and the speed of its last moves), and how long each of h j k l's axes has been held.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Motion {
    velocity: [f32; 2],
    glide: f32,
    /// Whether the glide is a tap's drift, which settles at once even in cruise.
    drifting: bool,
    /// Whether it cruises: a glide after a key held or a throw dies slowly (`CRUISE_GLIDE`).
    pub cruise: bool,
    eased: Option<Eased>,
    drag: Option<([f32; 2], [f32; 2])>,
    held: [f32; 2],
}

impl Default for Motion {
    fn default() -> Motion {
        Motion { velocity: [0.0; 2], glide: KEY_GLIDE, drifting: false, cruise: false, eased: None, drag: None, held: [0.0; 2] }
    }
}

impl Motion {
    /// Where the page is going: an eased move's end, or where it is.
    pub fn going(&self, sight: Sight) -> [f32; 2] {
        self.eased.map_or(sight.pan, |e| e.to)
    }

    /// Ease to a place (held on the page), from where the page is, over a time.
    fn ease_to(&mut self, sight: Sight, to: [f32; 2], lasts: f32, page: &Page) {
        let to = Sight { pan: to, ..sight }.held(page).pan;
        self.eased = Some(Eased { from: sight.pan, to, took: 0.0, lasts });
    }

    /// Ease to a sight's place: Home's top, End's bottom, a picked row's place. What glided is stopped.
    pub fn eased_to(&mut self, sight: Sight, to: Sight, page: &Page) {
        self.velocity = [0.0; 2];
        self.ease_to(sight, to.pan, EASED, page);
    }

    /// Ease a window down (or up, for less than nothing), less two rows, from where the page was going.
    pub fn paged(&mut self, sight: Sight, pages: f32, screen: [f32; 2], page: &Page) {
        let by = (screen[1] / sight.zoom - 2.0 * LEADING).max(LEADING);
        let going = self.going(sight);
        self.velocity = [0.0; 2];
        self.ease_to(sight, [going[0], going[1] + pages * by], EASED, page);
    }

    /// A tap of h j k l: a row down or up, or four cells across, eased from where the page was going, and a little
    /// drift on after it.
    pub fn tapped(&mut self, sight: Sight, across: f32, down: f32, cell: f32, page: &Page) {
        let going = self.going(sight);
        let by = [across * 4.0 * cell, down * LEADING];
        self.ease_to(sight, [going[0] + by[0], going[1] + by[1]], TAPPED, page);
        self.velocity = [across * DRIFT * LEADING, down * DRIFT * LEADING];
        (self.glide, self.drifting) = (KEY_GLIDE, true);
    }

    /// The right button taken at a point of the window: the page is the mouse's now.
    pub fn grab(&mut self, at: [f32; 2]) {
        (self.velocity, self.eased, self.drag) = ([0.0; 2], None, Some((at, [0.0; 2])));
    }

    /// Whether the right button holds the page.
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// The mouse moved to a point, so many seconds after it last moved: the page moved with it.
    pub fn dragged(&mut self, sight: Sight, to: [f32; 2], seconds: f32, page: &Page) -> Sight {
        let Some((at, speed)) = self.drag else { return sight };
        let by: [f32; 2] = std::array::from_fn(|k| (at[k] - to[k]) / sight.zoom);
        let now: [f32; 2] = by.map(|b| b / seconds.max(1.0 / 240.0));
        self.drag = Some((to, std::array::from_fn(|k| speed[k] * 0.3 + now[k] * 0.7)));
        Sight { pan: std::array::from_fn(|k| sight.pan[k] + by[k]), ..sight }.held(page)
    }

    /// The right button let go, so many seconds after the mouse last moved: thrown if it was moving.
    pub fn let_go(&mut self, sight: Sight, still: f32) {
        let Some((_, speed)) = self.drag.take() else { return };
        let most = HARDEST / sight.zoom;
        self.velocity = if still < STILL { speed.map(|v| v.clamp(-most, most)) } else { [0.0; 2] };
        (self.glide, self.drifting) = (THROW_GLIDE, false);
    }

    /// A frame of so many seconds, with h j k l held as asked (across, down; each 1, 0 or −1).
    pub fn step(&mut self, sight: Sight, keys: [f32; 2], fast: bool, seconds: f32, page: &Page) -> Sight {
        if self.drag.is_some() {
            return sight;
        }
        let carried = CARRIED * if fast { FAST } else { 1.0 } / sight.zoom;
        let glide = if self.cruise && !self.drifting { CRUISE_GLIDE } else { self.glide };
        let kept = (-seconds / glide).exp();
        for k in 0..2 {
            if keys[k] == 0.0 {
                self.held[k] = 0.0;
                self.velocity[k] *= kept;
                if self.velocity[k].abs() * sight.zoom < RESTING {
                    self.velocity[k] = 0.0;
                }
            } else {
                self.held[k] += seconds;
                if self.held[k] > HOLD {
                    self.velocity[k] = keys[k] * carried;
                    (self.glide, self.drifting) = (KEY_GLIDE, false);
                }
            }
        }
        let shift = self.velocity.map(|v| v * seconds);
        let mut pan: [f32; 2] = std::array::from_fn(|k| sight.pan[k] + shift[k]);
        if let Some(e) = &mut self.eased {
            e.from = std::array::from_fn(|k| e.from[k] + shift[k]);
            e.to = std::array::from_fn(|k| e.to[k] + shift[k]);
            e.took += seconds;
            let s = ease((e.took / e.lasts).min(1.0));
            pan = std::array::from_fn(|k| e.from[k] + (e.to[k] - e.from[k]) * s);
            if e.took >= e.lasts {
                self.eased = None;
            }
        }
        let held = Sight { pan, ..sight }.held(page);
        for k in 0..2 {
            if held.pan[k] != pan[k] {
                self.velocity[k] = 0.0;
            }
        }
        held
    }
}

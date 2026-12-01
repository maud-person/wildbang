//! Representations of an arrow's numbers: what a number is held as, and what each operation does to it.

mod centred;
mod enclosure;
mod erring;
mod exact;
mod float32;
mod lanes;
mod latex;
mod ready;
mod tolerant;

pub use centred::{AXES, Centred, Lies};
pub use enclosure::Enclosure;
pub use erring::{Erred, Erring};
pub use exact::{Exact, Unkept};
pub use float32::Float32;
pub use lanes::{LANES, by_reference};
pub use latex::Latex;
pub use ready::Ready;
pub use tolerant::{Spread, Tolerance, Tolerant};

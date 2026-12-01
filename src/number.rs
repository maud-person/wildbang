//! Numbers that know how well they are known.
//!
//! The idea is the last tree's (`num.rs`, `interval.rs`), said again small: a number need not be a point. It can
//! be an enclosure, sound and not tight, and then a comparison has three answers: yes, no, or neither (Kleene).
//! What is not known is said so, and carried through the arithmetic, where a guess would have been lost in it.
//!
//! Here: counts, and exact fractions. A number that is said is kept as a fraction, and is rounded only where
//! something lowers it to a chip's format, on purpose. The same shape is meant to grow: intervals of floats, a
//! number that carries its rounding.

use std::fmt;

/// Yes, no, or neither: what a comparison of enclosures can say.
pub type Truth = Option<bool>;

/// How many of something there are, as far as is known: no fewer than `least`, and no more than `most_known`. `None` there: no
/// most is known, which is not the same as there being none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    pub least: u64,
    pub most_known: Option<u64>,
}

impl Count {
    pub const fn exactly(n: u64) -> Count {
        Count { least: n, most_known: Some(n) }
    }

    /// There are some, and it is not known how many.
    pub const fn at_least(n: u64) -> Count {
        Count { least: n, most_known: None }
    }

    /// The count, where it is known exactly.
    pub fn exact(self) -> Option<u64> {
        self.most_known.filter(|&most| most == self.least)
    }

    /// So many, each holding so many.
    pub fn times(self, other: Count) -> Count {
        if self.exact() == Some(0) || other.exact() == Some(0) {
            return Count::exactly(0);
        }
        Count {
            least: self.least.saturating_mul(other.least),
            most_known: self.most_known.zip(other.most_known).map(|(a, b)| a.saturating_mul(b)),
        }
    }

    /// No more than a ceiling.
    pub fn at_most(self, ceiling: u64) -> Count {
        Count { least: self.least.min(ceiling), most_known: Some(self.most_known.map_or(ceiling, |most| most.min(ceiling))) }
    }

    /// Whether a number is more than this count: neither, where it falls inside what is not known.
    pub fn exceeded_by(self, n: u64) -> Truth {
        match self.most_known {
            Some(most) if n > most => Some(true),
            _ if n <= self.least => Some(false),
            _ => None,
        }
    }
}

impl From<u64> for Count {
    fn from(n: u64) -> Count {
        Count::exactly(n)
    }
}

/// `8` when exact; `2..4` between bounds; `1..` with no most known.
impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match (self.exact(), self.most_known) {
            (Some(n), _) => n.to_string(),
            (None, Some(most)) => format!("{}..{most}", self.least),
            (None, None) => format!("{}..", self.least),
        };
        f.pad(&text)
    }
}

/// What a fraction's top and bottom stay under: 2¹⁰⁰. It leaves room for the shifts `to_f32` makes, and every
/// fraction inside it lowers to an f32 that is neither too small nor too large to be held in full.
const LIMIT: u128 = 1 << 100;

/// An exact fraction in lowest terms, its bottom above zero. There are no big integers yet: a fraction whose top
/// or bottom would reach 2¹⁰⁰ is not made, and whatever asked for it is told so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Fraction {
    top: i128,
    bottom: i128,
}

/// The greatest number that divides both. Of nothing and a number, the number.
const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Fraction {
    /// A top over a bottom, in lowest terms. `None` over zero, and where a part is too large to keep.
    pub const fn new(top: i128, bottom: i128) -> Option<Fraction> {
        if bottom == 0 {
            return None;
        }
        let negative = (top < 0) != (bottom < 0);
        let (top, bottom) = (top.unsigned_abs(), bottom.unsigned_abs());
        let shared = gcd(top, bottom);
        let (top, bottom) = (top / shared, bottom / shared);
        if top >= LIMIT || bottom >= LIMIT {
            return None;
        }
        Some(Fraction { top: if negative { -(top as i128) } else { top as i128 }, bottom: bottom as i128 })
    }

    /// A number as it is written: `-12`, `0.25`, `1/3`. `None` for anything else, and for one too long to keep.
    pub fn parse(text: &str) -> Option<Fraction> {
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let whole = |digits: &str| -> Option<i128> {
            let plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
            plain.then(|| digits.parse().ok())?
        };
        let (top, bottom) = if let Some((top, bottom)) = text.split_once('/') {
            (whole(top)?, whole(bottom)?)
        } else if let Some((before, after)) = text.split_once('.') {
            let bottom = 10i128.checked_pow(after.len() as u32)?;
            let top = whole(before)?.checked_mul(bottom)?.checked_add(whole(after)?)?;
            (top, bottom)
        } else {
            (whole(text)?, 1)
        };
        Fraction::new(if negative { -top } else { top }, bottom)
    }

    /// The fraction an f32 is, exactly. `None` for an infinity, a NaN, and an f32 too small or too large for
    /// its fraction to be kept.
    pub fn of_f32(value: f32) -> Option<Fraction> {
        if !value.is_finite() {
            return None;
        }
        let bits = value.to_bits();
        let (exponent, low) = ((bits >> 23 & 0xFF) as i32, (bits & 0x7F_FFFF) as i128);
        // A normal f32 is (2^23 + low) × 2^(exponent − 150); the smallest ones have no 2^23 and stop at −149.
        let (whole, power) = match exponent {
            0 => (low, -149),
            _ => (low | 1 << 23, exponent - 150),
        };
        let whole = if bits >> 31 == 1 { -whole } else { whole };
        if whole == 0 {
            return Fraction::new(0, 1);
        }
        match power {
            0..100 => Fraction::new(whole << power, 1),
            -100..0 => Fraction::new(whole, 1 << -power),
            _ => None,
        }
    }

    /// The sum, exactly. `None` where it is too large to keep.
    pub fn plus(self, other: Fraction) -> Option<Fraction> {
        let shared = gcd(self.bottom as u128, other.bottom as u128) as i128;
        let top = self.top.checked_mul(other.bottom / shared)?.checked_add(other.top.checked_mul(self.bottom / shared)?)?;
        Fraction::new(top, (self.bottom / shared).checked_mul(other.bottom)?)
    }

    /// The difference, exactly. `None` where it is too large to keep.
    pub fn minus(self, other: Fraction) -> Option<Fraction> {
        self.plus(Fraction { top: -other.top, bottom: other.bottom })
    }

    /// The product, exactly. `None` where it is too large to keep.
    pub fn times(self, other: Fraction) -> Option<Fraction> {
        // Each top is first cleared of what it shares with the other's bottom, so nothing grows that need not.
        let across = gcd(self.top.unsigned_abs(), other.bottom as u128) as i128;
        let back = gcd(other.top.unsigned_abs(), self.bottom as u128) as i128;
        Fraction::new((self.top / across).checked_mul(other.top / back)?, (self.bottom / back).checked_mul(other.bottom / across)?)
    }

    /// A whole number.
    pub const fn whole(n: i64) -> Fraction {
        Fraction { top: n as i128, bottom: 1 }
    }

    /// The same, of the other sign.
    pub fn negated(self) -> Fraction {
        Fraction { top: -self.top, bottom: self.bottom }
    }

    /// The quotient, exactly. `None` over zero, and where it is too large to keep.
    pub fn over(self, other: Fraction) -> Option<Fraction> {
        if other.top == 0 {
            return None;
        }
        self.times(Fraction::new(other.bottom, other.top)?)
    }

    /// The greatest whole number not above it.
    pub fn floor(self) -> Fraction {
        Fraction { top: self.top.div_euclid(self.bottom), bottom: 1 }
    }

    /// Whether it is below nothing.
    pub fn is_below_zero(self) -> bool {
        self.top < 0
    }

    /// The square root, where it is a fraction: where the top and the bottom are both squares.
    pub fn root(self) -> Option<Fraction> {
        let (top, bottom) = (u128::try_from(self.top).ok()?, self.bottom as u128);
        let (t, b) = (top.isqrt(), bottom.isqrt());
        (t * t == top && b * b == bottom).then(|| Fraction::new(t as i128, b as i128))?
    }

    /// Its top and its bottom, in lowest terms, the bottom above nothing.
    pub fn parts(self) -> (i128, i128) {
        (self.top, self.bottom)
    }

    /// Whether it is above nothing.
    pub fn is_above_zero(self) -> bool {
        self.top > 0
    }

    /// Whether it is nothing.
    pub fn is_zero(self) -> bool {
        self.top == 0
    }

    /// About what it is, for showing: the nearest f64 to the top over the nearest to the bottom.
    pub fn about(self) -> f64 {
        self.top as f64 / self.bottom as f64
    }

    /// The nearest f32, the even one of two equally near: the fraction lowered to a chip's format, rounded once.
    pub fn to_f32(self) -> f32 {
        if self.top == 0 {
            return 0.0;
        }
        let (top, bottom) = (self.top.unsigned_abs(), self.bottom as u128);
        let bits = |x: u128| 128 - x.leading_zeros() as i32;
        // The fraction lies between 2^(e−1) and 2^(e+1). Scaled by 2^shift, it has 26 or 27 bits above the point.
        let e = bits(top) - bits(bottom);
        let mut shift = 26 - e;
        let (top, bottom) = if shift >= 0 { (top << shift, bottom) } else { (top, bottom << -shift) };
        // What the division leaves over is below every bit kept: it only says the value is not exactly `whole`.
        let (mut whole, mut more) = (top / bottom, top % bottom != 0);
        if whole >= 1 << 26 {
            more |= whole & 1 == 1;
            whole >>= 1;
            shift -= 1;
        }
        // 26 bits: 24 to keep and 2 below them, which with `more` say whether what is dropped is under a half,
        // a half exactly, or over.
        let (mut kept, below) = (whole >> 2, whole & 3);
        if below == 3 || (below == 2 && (more || kept & 1 == 1)) {
            kept += 1;
        }
        if kept == 1 << 24 {
            kept >>= 1;
            shift -= 1;
        }
        // The value is kept × 2^(2 − shift), and kept has 24 bits: an f32's fraction and its exponent.
        let exponent = (2 - shift + 23 + 127) as u32;
        let magnitude = f32::from_bits(exponent << 23 | (kept as u32 & 0x7F_FFFF));
        if self.top < 0 { -magnitude } else { magnitude }
    }
}

/// As it would be written: `3`, `-0.01` where the decimal ends, else `1/3`.
impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.bottom == 1 {
            return write!(f, "{}", self.top);
        }
        // A decimal ends where the bottom divides a power of ten. The least such power leaves no zero at the end.
        let mut ten: u128 = 1;
        for places in 1..=30 {
            ten *= 10;
            if ten.is_multiple_of(self.bottom as u128) {
                let Some(scaled) = self.top.unsigned_abs().checked_mul(ten / self.bottom as u128) else {
                    break;
                };
                let sign = if self.top < 0 { "-" } else { "" };
                return write!(f, "{sign}{}.{:0places$}", scaled / ten, scaled % ten);
            }
        }
        write!(f, "{}/{}", self.top, self.bottom)
    }
}

#[cfg(test)]
mod tests {
    use super::Fraction;

    /// Lowering rounds once, to the nearest f32, and to the even one of two equally near. A rounding is decided only
    /// between two f32s next to one another, so every kind of such a place is tried, exactly: at every exponent a
    /// fraction keeps, from an f32 that is a power of two, one that is the last before the next power, and even and
    /// odd ones between, the f32 is itself; the midpoint to the next goes to the even one of the two; and a little
    /// short of the midpoint goes down, as little past it up: by an eighth of the gap, the last bit the division
    /// keeps; by a part that is a power of two far below it; and by one that is no power of two, which is what is
    /// left over where a fraction's bottom is none. Above nothing and below.
    #[test]
    fn lowering_rounds_to_the_nearest_and_a_tie_to_the_even() {
        let exact = |x: f32| Fraction::of_f32(x).expect("an f32 a fraction keeps");
        for exponent in -40..=40i32 {
            for fraction in [0u32, 1, 2, 0x2A_AAAA, 0x55_5555, 0x7F_FFFE, 0x7F_FFFF] {
                let low = f32::from_bits(((exponent + 127) as u32) << 23 | fraction);
                let high = low.next_up();
                let gap = exact(high).minus(exact(low)).unwrap();
                let middle = exact(low).plus(gap.over(Fraction::whole(2)).unwrap()).unwrap();
                let even = if low.to_bits() & 1 == 0 { low } else { high };
                for below_zero in [false, true] {
                    let lowered = |x: Fraction| if below_zero { -x.negated().to_f32() } else { x.to_f32() }.to_bits();
                    assert_eq!(lowered(exact(low)), low.to_bits(), "{low:e} is itself");
                    assert_eq!(lowered(middle), even.to_bits(), "midway from {low:e} to {high:e} goes to the even one");
                    for part in [8, 1 << 20, 3 << 20] {
                        let little = gap.over(Fraction::whole(part)).unwrap();
                        assert_eq!(lowered(middle.minus(little).unwrap()), low.to_bits(), "short of midway from {low:e}");
                        assert_eq!(lowered(middle.plus(little).unwrap()), high.to_bits(), "past midway from {low:e}");
                    }
                }
            }
        }
    }
}

/// An enclosure: every number from `lo` to `hi`. What is known of a number that is not known exactly is that it
/// lies in one. Arithmetic on enclosures gives an enclosure of every result there could be, and each end is
/// moved outward by one f64 after it is computed, so that the f64s' own rounding never lets a result out. It is
/// sound, and not tight: the enclosure of `x - x` is not nothing.
///
/// And it says whether what it stands for may be **no number** at all: a root of what may lie below 0, a quotient
/// by what may be 0. Then it is `broken`, its ends enclosing only the numbers it may be, and it stays broken
/// through every operation and every hull, so that nothing is decided by comparing it: what may be no number is
/// never cut away as if it were one. An end that is unbounded is not no number: the numbers themselves are finite,
/// so 0 times an unbounded end is 0, and an end that comes out of two unbounded ones undecided is unbounded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
    pub broken: bool,
}

/// The least of some ends, or unbounded below where one is undecided.
fn least(ends: [f64; 4]) -> f64 {
    ends.into_iter().fold(f64::INFINITY, |a, b| if b.is_nan() { f64::NEG_INFINITY } else { a.min(b) })
}

/// The greatest of some ends, or unbounded above where one is undecided.
fn greatest(ends: [f64; 4]) -> f64 {
    ends.into_iter().fold(f64::NEG_INFINITY, |a, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

/// The product of two ends: 0 where either is 0, though the other be unbounded, since every number it stands for
/// is finite.
fn product(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

impl Interval {
    /// The enclosure that is one number and no other.
    pub fn point(x: f64) -> Interval {
        Interval { lo: x, hi: x, broken: false }
    }

    /// Any number at all, and no number never.
    pub const ANYWHERE: Interval = Interval { lo: f64::NEG_INFINITY, hi: f64::INFINITY, broken: false };

    /// No number at all: broken, with nothing in it; its ends are said as 0, so that what is made of it stays
    /// finite where it is a number.
    pub const NONE: Interval = Interval { lo: 0.0, hi: 0.0, broken: true };

    /// An enclosure of a fraction: the fraction itself where an f64 holds it exactly, else a few f64s either side
    /// of the nearest, which is more than the three roundings of taking it there could have moved it.
    pub fn around(x: Fraction) -> Interval {
        let near = x.about();
        if (x.bottom as u128).is_power_of_two() && x.top.unsigned_abs() < 1 << 53 {
            return Interval::point(near);
        }
        let (mut lo, mut hi) = (near, near);
        for _ in 0..4 {
            (lo, hi) = (lo.next_down(), hi.next_up());
        }
        Interval { lo, hi, broken: false }
    }

    /// The enclosure of everything in either: no number, where either may be.
    pub fn hull(self, other: Interval) -> Interval {
        Interval { lo: self.lo.min(other.lo), hi: self.hi.max(other.hi), broken: self.broken || other.broken }
    }

    /// Broken where either is, or where it is said to be.
    fn or(self, other: Interval, broken: bool) -> Interval {
        Interval { broken: self.broken || other.broken || broken, ..self }
    }

    /// Each end moved one f64 outward, unless the enclosure is nothing but 0, which arithmetic keeps exactly.
    fn outward(self) -> Interval {
        if self.lo == 0.0 && self.hi == 0.0 {
            return self;
        }
        Interval { lo: self.lo.next_down(), hi: self.hi.next_up(), ..self }
    }

    pub fn plus(self, other: Interval) -> Interval {
        let lo = self.lo + other.lo;
        let hi = self.hi + other.hi;
        Interval { lo: if lo.is_nan() { f64::NEG_INFINITY } else { lo }, hi: if hi.is_nan() { f64::INFINITY } else { hi }, ..self }
            .or(other, false)
            .outward()
    }

    pub fn minus(self, other: Interval) -> Interval {
        let lo = self.lo - other.hi;
        let hi = self.hi - other.lo;
        Interval { lo: if lo.is_nan() { f64::NEG_INFINITY } else { lo }, hi: if hi.is_nan() { f64::INFINITY } else { hi }, ..self }
            .or(other, false)
            .outward()
    }

    /// The roots of what is in it. What lies below 0 has none: the roots are of the rest, and broken, since a root
    /// may be taken of what has none. Where all of it lies below 0, there is no root at all.
    pub fn root(self) -> Interval {
        if self.hi < 0.0 {
            return Interval::NONE;
        }
        Interval { lo: self.lo.max(0.0).sqrt(), hi: self.hi.sqrt(), ..self }
            .outward()
            .hull(Interval::point(self.lo.max(0.0).sqrt().next_down().max(0.0)))
            .or(self, self.lo < 0.0)
    }

    pub fn times(self, other: Interval) -> Interval {
        let ends = [product(self.lo, other.lo), product(self.lo, other.hi), product(self.hi, other.lo), product(self.hi, other.hi)];
        Interval { lo: least(ends), hi: greatest(ends), ..self }.or(other, false).outward()
    }

    /// The squares of what is in it: never below 0, which the product of an interval with itself forgets where it
    /// lies on both sides of 0.
    pub fn squared(self) -> Interval {
        let (lo, hi) = (product(self.lo, self.lo), product(self.hi, self.hi));
        let least = if self.lo <= 0.0 && self.hi >= 0.0 { 0.0 } else { lo.min(hi) };
        let squared = Interval { lo: least, hi: lo.max(hi), ..self }.outward();
        Interval { lo: squared.lo.max(0.0), ..squared }
    }

    /// The quotients of what is in each. Where the second holds 0, a quotient may be anything at all, and no
    /// number, as 0 over 0 is none.
    pub fn over(self, other: Interval) -> Interval {
        if other.lo <= 0.0 && other.hi >= 0.0 {
            return Interval::ANYWHERE.or(self, true);
        }
        let ends = [self.lo / other.lo, self.lo / other.hi, self.hi / other.lo, self.hi / other.hi];
        Interval { lo: least(ends), hi: greatest(ends), ..self }.or(other, false).outward()
    }

    /// The greatest whole numbers not above what is in it: exact, as an f64's floor is.
    pub fn floor(self) -> Interval {
        Interval { lo: self.lo.floor(), hi: self.hi.floor(), ..self }
    }
}

/// About where it lies, for showing: each end to the seven digits an f32 has; and that it may be no number.
impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let end = |x: f64| if x as f32 == 0.0 { 0.0 } else { x as f32 };
        write!(f, "[{}, {}]", end(self.lo), end(self.hi))?;
        if self.broken {
            write!(f, ", or no number")?;
        }
        Ok(())
    }
}

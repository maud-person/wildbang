//! The engine: exact polynomials in x, y, z and t, their coefficients fractions.
//!
//! A point of a space is four numbers: three of space, and the moment (the book, section 4.3). A polynomial that does
//! not mention t is still, the same at every moment, and is all the engine had before time was a coordinate; one that
//! does is a shape that lies aslant along t. Nothing here tells the two apart but whether t is in a term.
//!
//! What it does is what the rest asks of a surface before any number is lowered: the slope of an atom, by
//! differentiation said as a rule on terms; an atom seen through a chart, by putting the chart's polynomials in
//! for x, y and z, the moment kept; an atom on a plane, the same way, the plane's own coordinates standing for x and
//! y; and an atom's value at a point, exactly.
//!
//! A polynomial is kept as its terms, each a monomial and the coefficient on it, and no coefficient is zero. So
//! two polynomials that are equal are equal as they are kept, and `==` says so. Where a coefficient grows too
//! large for a fraction to keep, the operation that asked for it gives `None`.

use std::collections::BTreeMap;
use std::fmt;

use crate::number::Fraction;

/// The names of the coordinates, in order: the three of space, and time.
pub const AXES: [&str; 4] = ["x", "y", "z", "t"];

/// How many of the coordinates are of space: the first three. The fourth is the moment.
pub const SPACE: usize = 3;

/// A product of powers of x, y, z and t: the four exponents. Ordered by degree first, then by the power of x, of
/// y, of z and of t, so that the greatest monomial of a polynomial leads it: x² before xy before y² before x before 1;
/// and of two that differ only in t's power, the one with more of the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Monomial(pub [u8; 4]);

impl Monomial {
    pub const ONE: Monomial = Monomial([0; 4]);

    pub fn degree(self) -> u32 {
        self.0.iter().map(|&e| e as u32).sum()
    }

    /// Its degree in space alone: the powers of x, y and z summed. What it is of along a ray, which lies in a slice.
    pub fn in_space(self) -> u32 {
        self.0[..SPACE].iter().map(|&e| e as u32).sum()
    }

    /// The product of two: their exponents added. `None` past what an exponent holds.
    fn times(self, other: Monomial) -> Option<Monomial> {
        let mut product = self.0;
        for (power, &more) in product.iter_mut().zip(&other.0) {
            *power = power.checked_add(more)?;
        }
        Some(Monomial(product))
    }
}

impl PartialOrd for Monomial {
    fn partial_cmp(&self, other: &Monomial) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Monomial {
    fn cmp(&self, other: &Monomial) -> std::cmp::Ordering {
        (self.degree(), self.0).cmp(&(other.degree(), other.0))
    }
}

/// A polynomial in x, y, z and t, exactly. The one made by default is nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Poly {
    /// Each monomial with its coefficient. None is zero.
    terms: BTreeMap<Monomial, Fraction>,
}

impl Poly {
    /// Nothing.
    pub fn zero() -> Poly {
        Poly { terms: BTreeMap::new() }
    }

    /// A number.
    pub fn constant(value: Fraction) -> Poly {
        Poly::term(Monomial::ONE, value)
    }

    /// One coordinate: x, y, z or t, by its place.
    pub fn axis(k: usize) -> Poly {
        let mut exponents = [0; 4];
        exponents[k] = 1;
        Poly::term(Monomial(exponents), Fraction::whole(1))
    }

    /// One term: a coefficient on a monomial.
    pub fn term(monomial: Monomial, coefficient: Fraction) -> Poly {
        let mut terms = BTreeMap::new();
        if !coefficient.is_zero() {
            terms.insert(monomial, coefficient);
        }
        Poly { terms }
    }

    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }

    /// The greatest degree of its terms. Nothing has none.
    pub fn degree(&self) -> Option<u32> {
        self.terms.keys().next_back().map(|m| m.degree())
    }

    /// Its terms, the greatest monomial first.
    pub fn terms(&self) -> impl Iterator<Item = (Monomial, Fraction)> + '_ {
        self.terms.iter().rev().map(|(&m, &c)| (m, c))
    }

    /// The coefficient on a monomial: zero where it has no such term.
    pub fn coefficient(&self, monomial: Monomial) -> Fraction {
        self.terms.get(&monomial).copied().unwrap_or(Fraction::whole(0))
    }

    /// The coefficient of its greatest monomial. Nothing has none.
    pub fn leading(&self) -> Option<Fraction> {
        self.terms.values().next_back().copied()
    }

    /// The greatest degree of its terms in space alone: its degree in every slice, along a ray. Nothing has none.
    pub fn in_space(&self) -> Option<u32> {
        self.terms.keys().map(|m| m.in_space()).max()
    }

    /// Its terms of one degree in space alone: the part of it that grows as that power of a point's distance does,
    /// at a moment.
    pub fn part(&self, degree: u32) -> Poly {
        Poly { terms: self.terms.iter().filter(|(m, _)| m.in_space() == degree).map(|(&m, &c)| (m, c)).collect() }
    }

    /// Its value where it depends on no coordinate.
    pub fn as_constant(&self) -> Option<Fraction> {
        match self.degree() {
            None => Some(Fraction::whole(0)),
            Some(0) => Some(self.coefficient(Monomial::ONE)),
            Some(_) => None,
        }
    }

    pub fn plus(&self, other: &Poly) -> Option<Poly> {
        let mut terms = self.terms.clone();
        for (&m, &c) in &other.terms {
            let sum = terms.get(&m).copied().unwrap_or(Fraction::whole(0)).plus(c)?;
            if sum.is_zero() {
                terms.remove(&m);
            } else {
                terms.insert(m, sum);
            }
        }
        Some(Poly { terms })
    }

    pub fn negated(&self) -> Poly {
        Poly { terms: self.terms.iter().map(|(&m, &c)| (m, c.negated())).collect() }
    }

    /// The first less the second.
    pub fn minus(&self, other: &Poly) -> Option<Poly> {
        self.plus(&other.negated())
    }

    /// Every coefficient times a number.
    pub fn scaled(&self, by: Fraction) -> Option<Poly> {
        if by.is_zero() {
            return Some(Poly::zero());
        }
        let mut terms = BTreeMap::new();
        for (&m, &c) in &self.terms {
            terms.insert(m, c.times(by)?);
        }
        Some(Poly { terms })
    }

    pub fn times(&self, other: &Poly) -> Option<Poly> {
        let mut product = Poly::zero();
        for (&m, &c) in &self.terms {
            for (&n, &d) in &other.terms {
                product = product.plus(&Poly::term(m.times(n)?, c.times(d)?))?;
            }
        }
        Some(product)
    }

    /// Itself, so many times over: 1 for none.
    pub fn power(&self, n: u32) -> Option<Poly> {
        let mut made = Poly::constant(Fraction::whole(1));
        for _ in 0..n {
            made = made.times(self)?;
        }
        Some(made)
    }

    /// How it changes along one coordinate. The rule for a term: its exponent there comes down onto its
    /// coefficient, and goes down by one. A term without that coordinate goes.
    pub fn diff(&self, axis: usize) -> Option<Poly> {
        let mut slope = Poly::zero();
        for (&m, &c) in &self.terms {
            let e = m.0[axis];
            if e == 0 {
                continue;
            }
            let mut lowered = m;
            lowered.0[axis] = e - 1;
            slope = slope.plus(&Poly::term(lowered, c.times(Fraction::whole(e as i64))?))?;
        }
        Some(slope)
    }

    /// How it changes along each coordinate of space: its slope within a moment, as three polynomials. The way a
    /// surface faces at a moment is of these; how it changes along t is `diff(SPACE)`.
    pub fn gradient(&self) -> Option<[Poly; 3]> {
        Some([self.diff(0)?, self.diff(1)?, self.diff(2)?])
    }

    /// Whether a term of it has a coordinate: of t, whether it is other than still.
    pub fn mentions(&self, axis: usize) -> bool {
        self.terms.keys().any(|m| m.0[axis] > 0)
    }

    /// Its value at a point, exactly: three numbers of space and the moment.
    pub fn at(&self, point: [Fraction; 4]) -> Option<Fraction> {
        self.put(&point.map(Poly::constant))?.as_constant()
    }

    /// The polynomial that it is where x, y and z are the three given, each put in for its coordinate, and the moment
    /// kept. Through a chart's polynomials it is what is seen through the chart, a chart keeping moments; through a
    /// plane's, `x` and `y` standing for the plane's own coordinates, it is what is on the plane.
    pub fn compose(&self, into: &[Poly; 3]) -> Option<Poly> {
        let [x, y, z] = into.clone();
        self.put(&[x, y, z, Poly::axis(SPACE)])
    }

    /// The polynomial that it is where each coordinate is the one given for it.
    fn put(&self, into: &[Poly; 4]) -> Option<Poly> {
        // The powers each term asks for, each made once.
        let mut powers: [Vec<Poly>; 4] = Default::default();
        for (k, made) in powers.iter_mut().enumerate() {
            made.push(Poly::constant(Fraction::whole(1)));
            let most = self.terms.keys().map(|m| m.0[k]).max().unwrap_or(0);
            for e in 1..=most as usize {
                let next = made[e - 1].times(&into[k])?;
                made.push(next);
            }
        }
        let mut sum = Poly::zero();
        for (&m, &c) in &self.terms {
            let [a, b, d, e] = m.0.map(usize::from);
            let product = powers[0][a].times(&powers[1][b])?.times(&powers[2][d])?.times(&powers[3][e])?;
            sum = sum.plus(&product.scaled(c)?)?;
        }
        Some(sum)
    }
}

/// The digits a power is written with, raised.
const RAISED: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];

/// A monomial as school maths writes it: `x²y`. The monomial 1 is written as nothing.
impl fmt::Display for Monomial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (k, &e) in self.0.iter().enumerate() {
            if e == 0 {
                continue;
            }
            write!(f, "{}", AXES[k])?;
            if e > 1 {
                let raised: String = e.to_string().bytes().map(|b| RAISED[(b - b'0') as usize]).collect();
                write!(f, "{raised}")?;
            }
        }
        Ok(())
    }
}

/// A fraction's size, as it is written in a sentence: in brackets where it has a `/`, so that `(1/3)x` is not
/// read as 1 over 3x.
pub fn magnitude(value: Fraction) -> String {
    let size = if value.is_below_zero() { value.negated() } else { value };
    let written = size.to_string();
    match written.contains('/') {
        true => format!("({written})"),
        false => written,
    }
}

/// As school maths writes it, the greatest term first: `x² + y² − 4`. Read again by `atom::Region::parse`, it is
/// the same polynomial.
impl fmt::Display for Poly {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_zero() {
            return write!(f, "0");
        }
        for (k, (m, c)) in self.terms().enumerate() {
            let sign = match (k, c.is_below_zero()) {
                (0, false) => "",
                (0, true) => "−",
                (_, false) => " + ",
                (_, true) => " − ",
            };
            let one = c == Fraction::whole(1) || c == Fraction::whole(-1);
            match (m == Monomial::ONE, one) {
                (true, _) => write!(f, "{sign}{}", magnitude(c))?,
                (false, true) => write!(f, "{sign}{m}")?,
                (false, false) => write!(f, "{sign}{}{m}", magnitude(c))?,
            }
        }
        Ok(())
    }
}

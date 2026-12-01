//! Charts: a space said otherwise, losing nothing. Here, a map of space that is affine, x ↦ M x + b, exact, every
//! moment kept as it is, and where a point goes perhaps other at another moment (a chart may say t: Galileo's), with its way back solved rather than said, by bangscript (`BAG/gluings.bang`'s `way-back`), and proved here where
//! it is solved: a chart is had only with it.
//!
//!     shift (−2, 0, 0)          every point moved by the same
//!     map (−y, x, z − 2)        each coordinate of where a point goes, a sum of degree one in where it was
//!
//! An atom seen through a chart is the atom of the points the chart carries into it: g ∘ chart, put through the
//! engine (`Poly::compose`) and kept as an atom is. So whether a chart carries one surface onto another, and
//! which way round, is a question of two atoms being equal, which `==` answers.

use std::cell::RefCell;
use std::fmt;

use crate::atom::expression;
use crate::expr::Expr;
use crate::lang::{self, Meaning};
use crate::poly::Poly;
use crate::represent::Exact;
use crate::walk::{polynomial_given, polynomial_of};

/// An affine chart: where a point goes, as three polynomials of degree one at most, and the way back.
#[derive(Clone, Debug, PartialEq)]
pub struct Chart {
    to: [Poly; 3],
    back: [Poly; 3],
}

/// What is said where a coefficient grows past what a fraction keeps.
const TOO_LARGE: &str = "a coefficient too large to keep";

impl Chart {
    /// A chart said: `shift (a, b, c)` or `map (p, q, r)`.
    pub fn parse(text: &str) -> Result<Chart, String> {
        let text = text.trim();
        let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
        let inner = rest
            .trim()
            .strip_prefix('(')
            .and_then(|r| r.strip_suffix(')'))
            .ok_or_else(|| format!("`{text}`: a chart is `shift (a, b, c)` or `map (p, q, r)`"))?;
        let parts: Vec<&str> = inner.split(',').collect();
        let [a, b, c] = parts.as_slice() else {
            return Err(format!("`{text}`: a chart says three things, one for each coordinate"));
        };
        let said = [expression(a)?, expression(b)?, expression(c)?];
        let to = match word {
            "shift" => {
                let mut to = [0, 1, 2].map(Poly::axis);
                for (k, by) in said.iter().enumerate() {
                    let by = by.as_constant().ok_or_else(|| format!("`{text}`: a shift is by numbers"))?;
                    to[k] = to[k].plus(&Poly::constant(by)).ok_or(TOO_LARGE)?;
                }
                to
            }
            "map" => said,
            _ => return Err(format!("`{word}` is no chart: shift or map")),
        };
        Chart::of(to)
    }

    /// The chart of three polynomials of degree one at most, where it has a way back.
    pub fn of(to: [Poly; 3]) -> Result<Chart, String> {
        if to.iter().any(|p| p.degree().unwrap_or(0) > 1) {
            return Err("a chart here is affine: each coordinate a sum of degree one at most".into());
        }
        // A chart may say t (the book, section 4.3): each coordinate of degree one at most in x, y, z and t, so the
        // moment moves every point by the same, Galileo's chart, a thing's own space in which it is at rest. Its way
        // back is the way back of the chart it is at the moment nothing, of a point less what the moment moved it by.
        let moment = crate::poly::Monomial([0, 0, 0, 1]);
        let drift = [0, 1, 2].map(|k| to[k].coefficient(moment));
        let by = |k: usize, sign: i64| Poly::term(moment, drift[k]).scaled(crate::number::Fraction::whole(sign)).ok_or(TOO_LARGE);
        let said = to.clone();
        let to = [
            to[0].plus(&by(0, -1)?).ok_or(TOO_LARGE)?,
            to[1].plus(&by(1, -1)?).ok_or(TOO_LARGE)?,
            to[2].plus(&by(2, -1)?).ok_or(TOO_LARGE)?,
        ];
        // The way back is solved by the proofs' text (`BAG/gluings.bang`'s `way-back`): the inverse of the chart's
        // slope, by `BAG/linear.bang`, run everywhere.
        let cell = RefCell::new(Exact { as_given: false });
        let carries = Meaning::List(to.iter().map(polynomial_given).collect());
        let solved = match lang::call(&crate::maze::proofs(&cell)?, "way-back", vec![carries], &cell)? {
            Meaning::Nothing => return Err("this map squeezes space flat, and has no way back".into()),
            solved => lang::said_back(&solved).ok_or("a chart's way back came to what is not said")?,
        };
        let back = match &solved {
            Expr::List(said) if said.len() == 4 => [1, 2, 3].map(|k| polynomial_of(&said[k])),
            _ => return Err(format!("a chart's way back came to `{solved}`")),
        };
        let [Some(x), Some(y), Some(z)] = back else { return Err(TOO_LARGE.into()) };
        // With t: the still chart's way back, of the point less what the moment moved it by.
        let less = [0, 1, 2].map(|k| by(k, -1).and_then(|moved| Poly::axis(k).plus(&moved).ok_or(TOO_LARGE)));
        let [Ok(a), Ok(b), Ok(c)] = less else { return Err(TOO_LARGE.into()) };
        let unmoved = [a, b, c];
        let [Some(x), Some(y), Some(z)] = [x, y, z].map(|back| back.compose(&unmoved)) else { return Err(TOO_LARGE.into()) };
        let (to, back) = (said, [x, y, z]);
        // The way back is solved, and then proved: there and back, and back and there, each coordinate is itself, as
        // polynomials, so at every point. A chart is had only with its way back.
        let home = |first: &[Poly; 3], then: &[Poly; 3]| (0..3).all(|k| then[k].compose(first).as_ref() == Some(&Poly::axis(k)));
        if !(home(&to, &back) && home(&back, &to)) {
            return Err("this map's way back does not bring every point home".into());
        }
        Ok(Chart { to, back })
    }

    /// The way back, as a chart of its own.
    pub fn inverse(&self) -> Chart {
        Chart { to: self.back.clone(), back: self.to.clone() }
    }

    /// Where each coordinate of a point goes: three polynomials.
    pub fn to(&self) -> &[Poly; 3] {
        &self.to
    }

    /// Whether it says t: whether where a point goes is other at another moment.
    pub fn moves(&self) -> bool {
        self.to.iter().any(|p| p.mentions(crate::poly::SPACE))
    }

    /// The chart lowered: an arrow from a point to where it goes. Of a chart that is still; one that says t is given a
    /// text as its polynomials, and asked at the walk's moment (`walk/engine.rs`).
    pub fn arrow(&self) -> crate::arrow::Arrow {
        crate::writer::written(&["x", "y", "z"], |_, at| crate::writer::lowered(&self.to, [at[0], at[1], at[2]]).to_vec())
    }
}

/// As it would be said: a shift where it moves every point by the same, else a map.
impl fmt::Display for Chart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A shift: each coordinate is itself and a number.
        let by = |k: usize| self.to[k].minus(&Poly::axis(k)).and_then(|moved| moved.as_constant());
        if let [Some(a), Some(b), Some(c)] = [0, 1, 2].map(by) {
            let said: Vec<String> = [a, b, c]
                .iter()
                .map(|&v| match v.is_below_zero() {
                    true => format!("−{}", v.negated()),
                    false => v.to_string(),
                })
                .collect();
            return write!(f, "shift ({})", said.join(", "));
        }
        let said: Vec<String> = self.to.iter().map(Poly::to_string).collect();
        write!(f, "map ({})", said.join(", "))
    }
}

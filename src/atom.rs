//! Atoms, said in sentences of school maths: `x² + y² + z² ≤ 4, z ≥ 0`.
//!
//! An atom is one inequality, kept as g ≤ 0 with g a polynomial in x, y, z and t. It is the set of points where g
//! is not above nothing, and a positive multiple of g is the same set, so the same atom: g is kept with its
//! leading coefficient 1 or −1, and two atoms that are one set as said are equal as kept. A region is atoms said
//! together, where every one holds; or several such, `or` between them, where any does: its alternatives. What is
//! said is exact: a number in a sentence is a fraction.
//!
//! A sentence is relations, `,` between them for *and*, and `or` between alternatives: `,` binds the tighter, so
//! `x ≤ 0, y ≤ 0 or z ≥ 1` is either both of the first two, or the third. A relation is sums compared by `≤` or `≥`, which may be
//! chained: `−1 ≤ x ≤ 1` is two atoms. A sum is of products, a product of powers, and a power of a number, a
//! coordinate or a sum in brackets: `2x²`, `(x − 1)^2`, `x/2`. A product needs no sign. One may write `<=`,
//! `>=`, `^2` and `-` where school maths writes `≤`, `≥`, `²` and `−`; it is said back the school way.
//!
//! A coordinate is x, y, z or t: t is the moment, and a sentence that says it is of what moves, `(x − t/2)² + y² +
//! z² ≤ 1/4` a ball thrown along x (the book, section 4.3). One that does not is still, and is all a sentence was.
//!
//! What cannot be kept is refused, and the refusal says why: `<` and `>`, since a room holds its surface; `=`,
//! since a surface is named by the atom it bounds; a division by anything but a number; a relation that says
//! nothing of x, y, z or t.

use std::fmt;

use crate::number::Fraction;
use crate::poly::{AXES, Poly};

/// One inequality, g ≤ 0, g's leading coefficient 1 or −1.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Atom {
    g: Poly,
}

impl Atom {
    /// The atom g ≤ 0. Refused where g is a number, since then it says nothing of a point.
    pub fn new(g: Poly) -> Result<Atom, String> {
        let Some(leading) = g.leading().filter(|_| g.as_constant().is_none()) else {
            return Err(format!("`{g} ≤ 0` says nothing of x, y, z or t: it holds everywhere or nowhere"));
        };
        let size = match leading.is_below_zero() {
            true => leading.negated(),
            false => leading,
        };
        let one = Fraction::whole(1).over(size).ok_or(TOO_LARGE)?;
        Ok(Atom { g: g.scaled(one).ok_or(TOO_LARGE)? })
    }

    /// g, of g ≤ 0.
    pub fn g(&self) -> &Poly {
        &self.g
    }

    pub fn degree(&self) -> u32 {
        self.g.degree().expect("an atom is never a number")
    }

    /// The slope of g: the direction its surface faces out of the atom, at a point of the surface.
    pub fn gradient(&self) -> Result<[Poly; 3], String> {
        self.g.gradient().ok_or_else(|| TOO_LARGE.to_string())
    }
}

/// What is said where a coefficient grows past what a fraction keeps.
const TOO_LARGE: &str = "a coefficient too large to keep";

/// A number with its sign, as it stands alone on one side of a relation.
fn signed(value: Fraction) -> String {
    match value.is_below_zero() {
        true => format!("−{}", value.negated()),
        false => value.to_string(),
    }
}

/// As it would be said: the terms with x, y or z on the left, led by a positive coefficient, and the number on
/// the right. `x² + y² + z² ≤ 4`; `x ≥ −1`.
impl fmt::Display for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let constant = self.g.coefficient(crate::poly::Monomial::ONE);
        let varying = self.g.minus(&Poly::constant(constant)).expect("taking a term away keeps the rest");
        match self.g.leading().is_some_and(Fraction::is_below_zero) {
            false => write!(f, "{varying} ≤ {}", signed(constant.negated())),
            true => write!(f, "{} ≥ {}", varying.negated(), signed(constant)),
        }
    }
}

/// Atoms said together, where every one of them holds; or several such alternatives, where any of them does. With
/// no atom, the whole of space.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Region {
    /// Every atom it speaks of, each once, in the order said.
    atoms: Vec<Atom>,
    /// Its alternatives, each the places among its atoms of those said together in it: one, where it says no `or`.
    pieces: Vec<Vec<usize>>,
}

/// The word for the region of no atoms.
const EVERYWHERE: &str = "everywhere";

impl Region {
    /// The whole of space.
    pub fn everywhere() -> Region {
        Region::any([Vec::new()])
    }

    /// Alternatives, each atoms together, in the order given. An atom said twice is one, in an alternative and
    /// across them; and so is an alternative said twice.
    pub fn any(alternatives: impl IntoIterator<Item = Vec<Atom>>) -> Region {
        let (mut atoms, mut pieces): (Vec<Atom>, Vec<Vec<usize>>) = (Vec::new(), Vec::new());
        for alternative in alternatives {
            let mut piece = Vec::new();
            for atom in alternative {
                let place = atoms.iter().position(|kept| *kept == atom).unwrap_or_else(|| {
                    atoms.push(atom);
                    atoms.len() - 1
                });
                if !piece.contains(&place) {
                    piece.push(place);
                }
            }
            if !pieces.contains(&piece) {
                pieces.push(piece);
            }
        }
        Region { atoms, pieces }
    }

    /// A sentence, read: `x² + y² + z² ≤ 4, z ≥ 0`, or `x ≤ 0 or y ≤ 0`, or `everywhere`.
    pub fn parse(text: &str) -> Result<Region, String> {
        if text.trim() == EVERYWHERE {
            return Ok(Region::everywhere());
        }
        let tokens = tokens(text)?;
        let mut reader = Reader { tokens, at: 0 };
        let mut alternatives = vec![Vec::new()];
        loop {
            alternatives.last_mut().expect("an alternative is being read").extend(reader.relation()?);
            match reader.next() {
                None => break,
                Some((Token::Comma, _)) => continue,
                Some((Token::Or, _)) => alternatives.push(Vec::new()),
                Some((_, column)) => {
                    return Err(format!("column {column}: a relation ends here; another is begun after a `,` or an `or`"));
                }
            }
        }
        Ok(Region::any(alternatives))
    }

    /// Its atoms, each once, in the order said.
    pub fn atoms(&self) -> &[Atom] {
        &self.atoms
    }

    /// Its alternatives, each the places among its atoms of those said together in it: one, where it says no `or`.
    pub fn pieces(&self) -> &[Vec<usize>] {
        &self.pieces
    }

    /// Whether it mentions t: whether it is other than still.
    pub fn moves(&self) -> bool {
        self.atoms.iter().any(|atom| atom.g().mentions(crate::poly::SPACE))
    }

    /// Whether a point is in it, exactly: in some alternative, every atom of which is not above nothing there. `None`
    /// where a coefficient grows too large to keep.
    pub fn holds(&self, point: [Fraction; 4]) -> Option<bool> {
        for piece in &self.pieces {
            let mut within = true;
            for &place in piece {
                within &= !self.atoms[place].g().at(point)?.is_above_zero();
            }
            if within {
                return Some(true);
            }
        }
        Some(false)
    }
}

/// As it would be said: its alternatives, `or` between them, each its atoms, `,` between them.
impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.atoms.is_empty() {
            return write!(f, "{EVERYWHERE}");
        }
        let together = |piece: &Vec<usize>| piece.iter().map(|&place| self.atoms[place].to_string()).collect::<Vec<_>>().join(", ");
        write!(f, "{}", self.pieces.iter().map(together).collect::<Vec<_>>().join(" or "))
    }
}

/// What a sentence is read as: its pieces, each with the column it begins at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Token {
    Number(Fraction),
    Axis(usize),
    Plus,
    Minus,
    Times,
    Over,
    /// A power: `^2`, or a raised `²`.
    Power(u32),
    Open,
    Close,
    AtMost,
    AtLeast,
    Comma,
    /// The word `or`, between alternatives.
    Or,
}

/// The most a power may be: past it, the polynomials are not ones a room is made of.
const MOST_POWER: u32 = 16;

/// A sentence, cut into its pieces.
fn tokens(text: &str) -> Result<Vec<(Token, usize)>, String> {
    let mut found = Vec::new();
    let mut chars = text.chars().enumerate().peekable();
    while let Some((at, c)) = chars.next() {
        let column = at + 1;
        let raised = |c: char| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|r| r == c);
        let token = match c {
            c if c.is_whitespace() => continue,
            '0'..='9' | '.' => {
                let mut digits = String::from(c);
                while let Some((_, d)) = chars.next_if(|(_, d)| d.is_ascii_digit() || *d == '.') {
                    digits.push(d);
                }
                Token::Number(
                    Fraction::parse(&digits).ok_or_else(|| format!("column {column}: `{digits}` is no number, or one too long to keep"))?,
                )
            }
            'x' | 'y' | 'z' | 't' => Token::Axis(AXES.iter().position(|a| a.starts_with(c)).unwrap()),
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '·' | '×' => Token::Times,
            '/' => Token::Over,
            '(' => Token::Open,
            ')' => Token::Close,
            ',' => Token::Comma,
            'o' if chars.next_if(|(_, d)| *d == 'r').is_some() => Token::Or,
            '≤' => Token::AtMost,
            '≥' => Token::AtLeast,
            '<' | '>' if chars.next_if(|(_, d)| *d == '=').is_some() => match c {
                '<' => Token::AtMost,
                _ => Token::AtLeast,
            },
            '<' | '>' => {
                return Err(format!("column {column}: `{c}` leaves out the surface, and a room holds its surface: say ≤ or ≥"));
            }
            '=' => {
                return Err(format!("column {column}: an atom is an inequality, ≤ or ≥: a surface is named by the atom it bounds"));
            }
            '^' => {
                let mut digits = String::new();
                while let Some((_, d)) = chars.next_if(|(_, d)| d.is_ascii_digit()) {
                    digits.push(d);
                }
                Token::Power(digits.parse().map_err(|_| format!("column {column}: `^` wants a whole number after it"))?)
            }
            c if raised(c).is_some() => {
                let mut power = raised(c).unwrap() as u32;
                while let Some((_, d)) = chars.next_if(|(_, d)| raised(*d).is_some()) {
                    power = power * 10 + raised(d).unwrap() as u32;
                    if power > MOST_POWER {
                        break;
                    }
                }
                Token::Power(power)
            }
            c => {
                return Err(format!("column {column}: `{c}`: a sentence speaks of x, y and z, and of numbers"));
            }
        };
        if let Token::Power(power) = token
            && power > MOST_POWER
        {
            return Err(format!("column {column}: a power of {power}; {MOST_POWER} is the most"));
        }
        found.push((token, column));
    }
    Ok(found)
}

/// A sentence being read, a piece at a time.
struct Reader {
    tokens: Vec<(Token, usize)>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.at).map(|&(token, _)| token)
    }

    fn next(&mut self) -> Option<(Token, usize)> {
        let token = self.tokens.get(self.at).copied();
        self.at += 1;
        token
    }

    /// Where the next piece begins, for saying where something is wrong.
    fn column(&self) -> usize {
        match self.tokens.get(self.at) {
            Some(&(_, column)) => column,
            None => self.tokens.last().map_or(1, |&(_, column)| column + 1),
        }
    }

    /// Sums compared, `a ≤ b ≥ c`: an atom for each comparison.
    fn relation(&mut self) -> Result<Vec<Atom>, String> {
        let begun = self.column();
        let mut left = self.sum()?;
        let mut atoms = Vec::new();
        while let Some(compared @ (Token::AtMost | Token::AtLeast)) = self.peek() {
            self.at += 1;
            let right = self.sum()?;
            let g = match compared {
                Token::AtMost => left.minus(&right),
                _ => right.minus(&left),
            };
            atoms.push(Atom::new(g.ok_or(TOO_LARGE)?).map_err(|e| format!("column {begun}: {e}"))?);
            left = right;
        }
        if atoms.is_empty() {
            return Err(format!("column {begun}: a relation compares two sides, by ≤ or ≥"));
        }
        Ok(atoms)
    }

    /// Products added and taken away, the first perhaps with a sign of its own.
    fn sum(&mut self) -> Result<Poly, String> {
        let mut sum = match self.peek() {
            Some(Token::Minus) => {
                self.at += 1;
                self.product()?.negated()
            }
            Some(Token::Plus) => {
                self.at += 1;
                self.product()?
            }
            _ => self.product()?,
        };
        while let Some(sign @ (Token::Plus | Token::Minus)) = self.peek() {
            self.at += 1;
            let next = self.product()?;
            sum = match sign {
                Token::Plus => sum.plus(&next),
                _ => sum.minus(&next),
            }
            .ok_or(TOO_LARGE)?;
        }
        Ok(sum)
    }

    /// Powers multiplied, with a sign or none, and divided by numbers.
    fn product(&mut self) -> Result<Poly, String> {
        let mut product = self.power()?;
        loop {
            match self.peek() {
                Some(Token::Times) => {
                    self.at += 1;
                    product = product.times(&self.power()?).ok_or(TOO_LARGE)?;
                }
                Some(Token::Over) => {
                    self.at += 1;
                    let column = self.column();
                    let under = self.power()?;
                    let number = under.as_constant().filter(|n| !n.is_zero()).ok_or_else(|| {
                        format!("column {column}: a sentence divides by numbers other than nothing, and `{under}` is not one")
                    })?;
                    let one = Fraction::whole(1).over(number).ok_or(TOO_LARGE)?;
                    product = product.scaled(one).ok_or(TOO_LARGE)?;
                }
                Some(Token::Number(_) | Token::Axis(_) | Token::Open) => {
                    product = product.times(&self.power()?).ok_or(TOO_LARGE)?;
                }
                _ => return Ok(product),
            }
        }
    }

    /// A number, a coordinate or a sum in brackets, raised to its powers.
    fn power(&mut self) -> Result<Poly, String> {
        let column = self.column();
        let mut base = match self.next() {
            Some((Token::Number(n), _)) => Poly::constant(n),
            Some((Token::Axis(k), _)) => Poly::axis(k),
            Some((Token::Open, _)) => {
                let inner = self.sum()?;
                match self.next() {
                    Some((Token::Close, _)) => inner,
                    _ => return Err(format!("column {column}: a `(` that is never closed")),
                }
            }
            _ => {
                return Err(format!("column {column}: a number, x, y, z or a `(` is wanted here"));
            }
        };
        while let Some(Token::Power(n)) = self.peek() {
            self.at += 1;
            base = base.power(n).ok_or(TOO_LARGE)?;
        }
        Ok(base)
    }
}

/// A sum said in school maths, `x − 2` or `(y + z)/2`: a polynomial, exactly.
pub fn expression(text: &str) -> Result<Poly, String> {
    let mut reader = Reader { tokens: tokens(text)?, at: 0 };
    let sum = reader.sum()?;
    if let Some((_, column)) = reader.next() {
        return Err(format!("column {column}: a sum ends here"));
    }
    Ok(sum)
}

/// A number said in school maths, `−3/4` or `2(1 + 1/8)`: exactly.
pub fn constant(text: &str) -> Result<Fraction, String> {
    let mut reader = Reader { tokens: tokens(text)?, at: 0 };
    let sum = reader.sum()?;
    if let Some((_, column)) = reader.next() {
        return Err(format!("column {column}: a number ends here"));
    }
    sum.as_constant().ok_or_else(|| format!("`{text}` is not a number: it speaks of x, y, z or t"))
}

/// What `--atom` tells of a sentence: each atom as it is kept, its degree, its slope in space as the engine derives
/// it, and whether it is still or how it goes along t; and where the point of nothing at the moment nothing stands.
pub fn told(text: &str) -> Result<String, String> {
    let region = Region::parse(text)?;
    if region.atoms().is_empty() {
        return Ok(format!("{EVERYWHERE}: no atom, the whole of space\n"));
    }
    let mut said = format!("{region}\n");
    for atom in region.atoms() {
        let kind = match atom.degree() {
            1 => "a plane",
            2 => "a quadric",
            _ => "past a quadric",
        };
        let slope = atom.gradient()?.map(|p| p.to_string());
        let origin = atom.g().at([Fraction::whole(0); 4]).ok_or(TOO_LARGE)?;
        let stands = match (origin.is_below_zero(), origin.is_zero()) {
            (true, _) => "inside",
            (_, true) => "on its surface",
            _ => "outside",
        };
        // Whether it is still; and where it is not, how it goes along t.
        let along = atom.g().diff(crate::poly::SPACE).ok_or(TOO_LARGE)?;
        let goes = match along.is_zero() {
            true => "still".to_string(),
            false => format!("along t  {along}"),
        };
        said += &format!(
            "\n{atom}\n  kept as  {} ≤ 0, of degree {}: {kind}\n  slope    ({})\n  {goes}\n  origin   g = {}: {stands}\n",
            atom.g(),
            atom.degree(),
            slope.join(", "),
            signed(origin),
        );
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::Region;

    /// Sentences as they might be written, school maths and the keyboard's.
    const SAID: &[&str] = &[
        "x² + y² + z² ≤ 4",
        "x^2 + y^2 + z^2 <= 4, z >= 0",
        "−1 ≤ x ≤ 1, -1 <= y <= 1, −1 ≤ z ≤ 1",
        "x² + y² − z² ≤ 1",
        "z ≤ x² − y²",
        "(x − 1/3)² + 2xy ≥ 0.25",
        "3(x + 1)(y − 2) ≤ z/7 + 1/3",
        "x ≥ −1",
        "-x <= 1",
        "x⁴ + y⁴ + z⁴ ≤ 1",
        "(x + 3/4)² + y² + z² ≤ 1 or (x − 3/4)² + y² + z² ≤ 1",
        "x ≤ 0, y ≤ 0 or z ≥ 1, x ≤ 0 or −1 ≤ y ≤ 1",
        "(x − t/2)² + y² + z² ≤ 1/4",
        "x ≤ t, 0 ≤ t ≤ 8",
        "x²t − t³ + 2zt ≥ 1/3 or t ≤ −1",
        "everywhere",
    ];

    /// Said, and read again as the same region; and what cannot be kept is refused.
    #[test]
    fn a_sentence_said_is_read_back() {
        for text in SAID {
            let read = Region::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
            let said = read.to_string();
            assert_eq!(Region::parse(&said), Ok(read), "{text}, said as {said}");
        }
        for text in ["x < 1", "x = 1", "1/x ≤ 2", "0 ≤ 1", "x + w ≤ 1", "x ≤", "(x ≤ 1", "x ≤ 1 or", "or x ≤ 1", "everywhere or x ≤ 1"]
        {
            assert!(Region::parse(text).is_err(), "{text} was read");
        }
    }

    /// Every sentence, thrown and brought back, is itself: seen through Galileo's chart, each point going on as t
    /// does, and then through the chart that undoes it, an atom is the polynomial it was; and thrown, an atom that
    /// speaks of space says t. So the moment is a coordinate the engine keeps as it keeps the other three, through
    /// whatever is put in for them.
    #[test]
    fn a_sentence_thrown_and_brought_back_is_itself() {
        use crate::poly::{Poly, SPACE};
        let going = |by: [&str; 3]| -> [Poly; 3] { std::array::from_fn(|k| super::expression(by[k]).unwrap()) };
        let (thrown, back) = (going(["x − t/2", "y + t", "z − 3t"]), going(["x + t/2", "y − t", "z + 3t"]));
        for text in SAID {
            for atom in Region::parse(text).unwrap().atoms() {
                let moved = atom.g().compose(&thrown).unwrap_or_else(|| panic!("{atom}, thrown"));
                let spatial = (0..SPACE).any(|axis| atom.g().mentions(axis));
                assert!(moved.mentions(SPACE) || !spatial, "{atom}, thrown, is {moved}, which says no t");
                assert_eq!(moved.compose(&back).as_ref(), Some(atom.g()), "{atom}, thrown and brought back");
            }
        }
    }
}

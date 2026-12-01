//! The maths: an arrow's numbers as terms a reader reads, set as LaTeX.

use std::collections::HashMap;

use crate::arrow::{Arith, Representation};
use crate::number::Fraction;

/// The maths. A number is a term of the maths, and an operation makes a term of its operands' terms: as the writer's
/// numbers are an arrow's values, these are a page's formulas. It is the maths of the real numbers a reader reads,
/// not of f32: so a term is said as cleanly as the reals let it be, and nothing it says is not so of them; `1 a` is
/// `a`, `a a` is `a^2`, numbers said are reckoned, and a choice of the larger of two is their max. Terms are kept
/// once each, so the same term made twice is one, and a term times itself is seen to be so.
#[derive(Default)]
pub struct Latex {
    terms: Vec<Term>,
    made: HashMap<Term, usize>,
}

/// A term, its parts by their place among the terms.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Term {
    Symbol(String),
    Number(Fraction),
    /// The first and the second, or the first less the second.
    Sum(usize, usize, bool),
    Negated(usize),
    Product(usize, usize),
    Quotient(usize, usize),
    Power(usize, u32),
    Root(usize),
    Floor(usize),
    Max(usize, usize),
    Min(usize, usize),
    Magnitude(usize),
    Above(usize, usize),
    Holds(bool),
    /// The second where the first holds, else the third.
    Cases(usize, usize, usize),
}

/// How tightly a term holds together as it is set: what is set inside a looser term needs no brackets.
#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Binding {
    Sum,
    Product,
    Power,
    Atom,
}

impl Latex {
    /// A symbol: a name a term is said of, `x` or `p_x`.
    pub fn symbol(&mut self, name: &str) -> usize {
        self.term(Term::Symbol(name.to_string()))
    }

    /// A term, kept once.
    fn term(&mut self, term: Term) -> usize {
        if let Some(&k) = self.made.get(&term) {
            return k;
        }
        self.terms.push(term.clone());
        self.made.insert(term, self.terms.len() - 1);
        self.terms.len() - 1
    }

    fn number(&self, k: usize) -> Option<Fraction> {
        match self.terms[k] {
            Term::Number(n) => Some(n),
            _ => None,
        }
    }

    fn is(&self, k: usize, n: i64) -> bool {
        self.number(k) == Some(Fraction::whole(n))
    }

    fn sum(&mut self, a: usize, b: usize, less: bool) -> usize {
        let reckoned = self.number(a).zip(self.number(b)).and_then(|(x, y)| if less { x.minus(y) } else { x.plus(y) });
        if let Some(n) = reckoned {
            return self.term(Term::Number(n));
        }
        match (&self.terms[a], &self.terms[b]) {
            _ if self.is(b, 0) => a,
            _ if self.is(a, 0) => match less {
                true => self.negated(b),
                false => b,
            },
            (_, &Term::Negated(c)) => self.sum(a, c, !less),
            (_, &Term::Number(n)) if n.is_below_zero() => {
                let n = self.term(Term::Number(n.negated()));
                self.sum(a, n, !less)
            }
            _ => self.term(Term::Sum(a, b, less)),
        }
    }

    fn negated(&mut self, a: usize) -> usize {
        match self.terms[a] {
            Term::Number(n) => self.term(Term::Number(n.negated())),
            Term::Negated(b) => b,
            _ => self.term(Term::Negated(a)),
        }
    }

    fn product(&mut self, a: usize, b: usize) -> usize {
        if let Some(n) = self.number(a).zip(self.number(b)).and_then(|(x, y)| x.times(y)) {
            return self.term(Term::Number(n));
        }
        let power = |terms: &[Term], k: usize| match terms[k] {
            Term::Power(base, n) => (base, n),
            _ => (k, 1),
        };
        let ((x, m), (y, n)) = (power(&self.terms, a), power(&self.terms, b));
        match (&self.terms[a], &self.terms[b]) {
            _ if self.is(a, 0) || self.is(b, 0) => self.term(Term::Number(Fraction::whole(0))),
            _ if self.is(a, 1) => b,
            _ if self.is(b, 1) => a,
            _ if self.is(a, -1) => self.negated(b),
            _ if self.is(b, -1) => self.negated(a),
            (&Term::Negated(c), _) => {
                let p = self.product(c, b);
                self.negated(p)
            }
            (_, &Term::Negated(c)) => {
                let p = self.product(a, c);
                self.negated(p)
            }
            _ if x == y => self.term(Term::Power(x, m + n)),
            // A number is said before what it multiplies.
            (_, Term::Number(_)) => self.term(Term::Product(b, a)),
            _ => self.term(Term::Product(a, b)),
        }
    }

    fn quotient(&mut self, a: usize, b: usize) -> usize {
        if let Some(n) = self.number(a).zip(self.number(b)).and_then(|(x, y)| x.over(y)) {
            return self.term(Term::Number(n));
        }
        if self.is(b, 1) {
            return a;
        }
        // A fraction's bottom, said above, is said below: (1/4) / b is 1 / (4 b), and (1/2) c / b is c / (2 b).
        let (said, rest) = match self.terms[a] {
            Term::Number(n) => (n, None),
            Term::Product(c, d) => match self.number(c) {
                Some(n) => (n, Some(d)),
                None => return self.term(Term::Quotient(a, b)),
            },
            _ => return self.term(Term::Quotient(a, b)),
        };
        let (top, bottom) = said.parts();
        if bottom == 1 {
            return self.term(Term::Quotient(a, b));
        }
        let top = self.term(Term::Number(Fraction::new(top, 1).expect("a whole number")));
        let above = match rest {
            Some(d) => self.product(top, d),
            None => top,
        };
        let bottom = self.term(Term::Number(Fraction::new(bottom, 1).expect("a whole number")));
        let below = self.product(bottom, b);
        self.term(Term::Quotient(above, below))
    }

    /// Terms set as LaTeX's maths, each part they say more than once named and said once: the terms, and the names,
    /// each with what it stands for, the larger first. A name is a letter no symbol is.
    pub fn said(&self, roots: &[usize]) -> (Vec<String>, Vec<(String, String)>) {
        let mut names: HashMap<usize, String> = HashMap::new();
        let mut order: Vec<usize> = Vec::new();
        let taken: Vec<&str> = self.terms.iter().filter_map(|t| if let Term::Symbol(s) = t { Some(s.as_str()) } else { None }).collect();
        let mut letters = ["u", "v", "w", "a", "b", "c", "d", "e", "f", "g", "h"].into_iter().filter(|l| !taken.contains(l));
        loop {
            // How often each part is said: from each term, and from what each name stands for, a name once said.
            let mut said = vec![0usize; self.terms.len()];
            for &k in roots.iter().chain(&order) {
                self.parts(k, &names, &mut said, true);
            }
            let size = |k: usize| self.size(k);
            let Some(k) =
                (0..self.terms.len()).filter(|&k| said[k] > 1 && !names.contains_key(&k) && size(k) >= 4).max_by_key(|&k| size(k))
            else {
                break;
            };
            let Some(letter) = letters.next() else { break };
            names.insert(k, letter.to_string());
            order.push(k);
        }
        let terms = roots.iter().map(|&k| self.setting(k, &names).0).collect();
        let defined = order.iter().map(|&k| (names[&k].clone(), self.defining(k, &names))).collect();
        (terms, defined)
    }

    /// What a name stands for, set: the term it names, its own parts named where they are.
    fn defining(&self, k: usize, names: &HashMap<usize, String>) -> String {
        let mut inner = names.clone();
        inner.remove(&k);
        self.setting(k, &inner).0
    }

    /// Each part of a term counted as it is said, a named part once and not into it, unless it is the term itself.
    fn parts(&self, k: usize, names: &HashMap<usize, String>, said: &mut [usize], first: bool) {
        said[k] += 1;
        if names.contains_key(&k) && !first {
            return;
        }
        for part in self.within(k) {
            self.parts(part, names, said, false);
        }
    }

    /// A term's parts.
    fn within(&self, k: usize) -> Vec<usize> {
        match self.terms[k] {
            Term::Symbol(_) | Term::Number(_) | Term::Holds(_) => vec![],
            Term::Negated(a) | Term::Power(a, _) | Term::Root(a) | Term::Floor(a) | Term::Magnitude(a) => vec![a],
            Term::Sum(a, b, _) | Term::Product(a, b) | Term::Quotient(a, b) | Term::Max(a, b) | Term::Min(a, b) | Term::Above(a, b) => {
                vec![a, b]
            }
            Term::Cases(a, b, c) => vec![a, b, c],
        }
    }

    /// How many terms a term is made of, said out.
    fn size(&self, k: usize) -> usize {
        1 + self.within(k).into_iter().map(|part| self.size(part)).sum::<usize>()
    }

    /// A term set, and how tightly it holds together: a named part as its name.
    fn setting(&self, k: usize, names: &HashMap<usize, String>) -> (String, Binding) {
        if let Some(name) = names.get(&k) {
            return (name.clone(), Binding::Atom);
        }
        let set = |k: usize| self.setting(k, names).0;
        // A part set inside a term that binds at least so tightly, bracketed where it binds less.
        let within = |k: usize, at: Binding| {
            let (said, binds) = self.setting(k, names);
            if binds < at { format!("\\left({said}\\right)") } else { said }
        };
        match &self.terms[k] {
            Term::Symbol(name) => (name.clone(), Binding::Atom),
            Term::Number(n) => {
                let (top, bottom) = n.parts();
                let said = match bottom {
                    1 => top.abs().to_string(),
                    _ => format!("\\tfrac{{{}}}{{{bottom}}}", top.abs()),
                };
                match top < 0 {
                    true => (format!("-{said}"), Binding::Sum),
                    false => (said, Binding::Atom),
                }
            }
            &Term::Sum(a, b, less) => {
                let b = if less { within(b, Binding::Product) } else { set(b) };
                (format!("{} {} {b}", set(a), if less { "-" } else { "+" }), Binding::Sum)
            }
            &Term::Negated(a) => (format!("-{}", within(a, Binding::Product)), Binding::Sum),
            &Term::Product(a, b) => {
                let joint = match (&self.terms[a], &self.terms[b]) {
                    (Term::Number(_), Term::Number(_)) => " \\cdot ",
                    _ => "\\,",
                };
                (format!("{}{joint}{}", within(a, Binding::Product), within(b, Binding::Product)), Binding::Product)
            }
            &Term::Quotient(a, b) => (format!("\\frac{{{}}}{{{}}}", set(a), set(b)), Binding::Atom),
            &Term::Power(a, n) => (format!("{}^{{{n}}}", within(a, Binding::Atom)), Binding::Power),
            &Term::Root(a) => (format!("\\sqrt{{{}}}", set(a)), Binding::Atom),
            &Term::Floor(a) => (format!("\\lfloor {} \\rfloor", set(a)), Binding::Atom),
            &Term::Max(a, b) => (format!("\\max({}, {})", set(a), set(b)), Binding::Atom),
            &Term::Min(a, b) => (format!("\\min({}, {})", set(a), set(b)), Binding::Atom),
            &Term::Magnitude(a) => (format!("\\left|{}\\right|", set(a)), Binding::Atom),
            &Term::Above(a, b) => (format!("{} > {}", set(a), set(b)), Binding::Sum),
            Term::Holds(yes) => ((if *yes { "\\text{yes}" } else { "\\text{no}" }).into(), Binding::Atom),
            &Term::Cases(when, a, b) => {
                (format!("\\begin{{cases}} {} & {} \\\\ {} & \\text{{else}} \\end{{cases}}", set(a), set(when), set(b)), Binding::Atom)
            }
        }
    }
}

impl Representation for Latex {
    type Number = usize;
    type Truth = usize;

    fn constant(&mut self, value: Fraction) -> usize {
        self.term(Term::Number(value))
    }

    /// The arithmetic, an operation an arm, each said as cleanly as the reals let it.
    fn arith(&mut self, op: Arith, on: &[usize]) -> usize {
        match (op, on) {
            (Arith::Add, &[a, b]) => self.sum(a, b, false),
            (Arith::Sub, &[a, b]) => self.sum(a, b, true),
            (Arith::Mul, &[a, b]) => self.product(a, b),
            (Arith::Div, &[a, b]) => self.quotient(a, b),
            (Arith::Sqrt, &[a]) => self.term(Term::Root(a)),
            (Arith::Floor, &[a]) => self.term(Term::Floor(a)),
            (Arith::Fma, &[a, b, c]) => {
                let p = self.product(a, b);
                self.sum(p, c, false)
            }
            _ => unreachable!("an operation is given as many as it takes"),
        }
    }

    fn above(&mut self, a: &usize, b: &usize) -> usize {
        self.term(Term::Above(*a, *b))
    }

    /// The larger of two, the smaller, or a magnitude, where the choice is one of them; else the cases.
    fn choose(&mut self, when: &usize, then: &usize, otherwise: &usize) -> usize {
        let (when, then, otherwise) = (*when, *then, *otherwise);
        match self.terms[when] {
            Term::Holds(yes) => return if yes { then } else { otherwise },
            Term::Above(a, b) if (a, b) == (then, otherwise) => return self.term(Term::Max(a, b)),
            Term::Above(a, b) if (a, b) == (otherwise, then) => return self.term(Term::Min(a, b)),
            Term::Above(a, zero) if self.is(zero, 0) && a == then && self.terms[otherwise] == Term::Negated(a) => {
                return self.term(Term::Magnitude(a));
            }
            _ => {}
        }
        self.term(Term::Cases(when, then, otherwise))
    }

    fn holds(&mut self, yes: bool) -> usize {
        self.term(Term::Holds(yes))
    }

    fn either(&mut self, when: &usize, then: &usize, otherwise: &usize) -> usize {
        match self.terms[*when] {
            Term::Holds(yes) => {
                if yes {
                    *then
                } else {
                    *otherwise
                }
            }
            _ => self.term(Term::Cases(*when, *then, *otherwise)),
        }
    }
}

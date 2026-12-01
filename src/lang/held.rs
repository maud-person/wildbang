//! `(in R f at)`: a function of the language run in a representation said in the language.
//!
//! A representation is said as a record of the operations, each by its own name (`constant`, `+`, `-`, `*`, `/`,
//! `sqrt`, `floor`, `fma`, `above`, `choose`, `either`), and each a function of numbers as the representation holds
//! them: whatever the record's functions take and give, most often a record of parts. f is written into an arrow of
//! its own (`written::written_of`), and the arrow is run here by `Recorded`, which does each operation by applying
//! the record's function where the text is evaluated. So a functor out of the arrows is said in the language, and
//! what it is made of is the representation its text is in: said in the writer, what it does is written; within
//! `exactly`, reckoned.
//!
//! f may be a function already written, an arrow (`Meaning::Written`): it is run as it is. `at` is a tree, lists its
//! branches, of numbers as the representation holds them; what comes back is what f gives,
//! a tree of the same. A number said in f, and each number or truth of the run f was written among, enters by the
//! record's `constant`: it is the same wherever the point is. A truth is whatever the record's `above` gives; one
//! said, `yes` or `no`, is given as it is known. An operation the record does not say is refused where f asks it.

use std::cell::RefCell;
use std::rc::Rc;

use super::eval::{Meaning, apply};
use super::forms::keys;
use super::written::{Captured, Shape, shaped_meaning, written_of};
use crate::arrow::{Arith, Held, Representation};
use crate::expr::Expr;
use crate::number::Fraction;

/// A representation said in the language, as an arrow is run in it: a number or a truth is held by its place among
/// what has been made, each a meaning of the text's; the first refusal met is kept, and nothing is done after it.
struct Recorded<'a, R: Representation> {
    says: Rc<[(String, Meaning<R>)]>,
    r: &'a RefCell<R>,
    expr: &'a Expr,
    made: Vec<Meaning<R>>,
    refused: Option<String>,
}

impl<R: Representation> Recorded<'_, R> {
    /// A meaning, held.
    fn held(&mut self, meaning: Meaning<R>) -> usize {
        self.made.push(meaning);
        self.made.len() - 1
    }

    /// An operation the record says by a name, on what is given it; refused where the record says none by it.
    fn said(&mut self, name: &str, given: Vec<Meaning<R>>) -> usize {
        if self.refused.is_none() {
            let made = match self.says.iter().find(|(said, _)| said == name) {
                Some((_, function)) => apply(self.expr, function, given, self.r),
                None => Err(format!("`{}`: the representation says no `{name}`; it says {}", self.expr, keys(&self.says))),
            };
            match made {
                Ok(made) => return self.held(made),
                Err(why) => self.refused = Some(why),
            }
        }
        self.held(Meaning::Nothing)
    }

    /// An operation on what is held at some places.
    fn on(&mut self, name: &str, places: &[usize]) -> usize {
        let given = places.iter().map(|&k| self.made[k].clone()).collect();
        self.said(name, given)
    }
}

impl<R: Representation> Representation for Recorded<'_, R> {
    type Number = usize;
    type Truth = usize;

    fn constant(&mut self, value: Fraction) -> usize {
        self.said("constant", vec![Meaning::Known(value)])
    }

    fn arith(&mut self, op: Arith, on: &[usize]) -> usize {
        self.on(op.name(), on)
    }

    fn above(&mut self, a: &usize, b: &usize) -> usize {
        self.on("above", &[*a, *b])
    }

    fn choose(&mut self, when: &usize, then: &usize, otherwise: &usize) -> usize {
        self.on("choose", &[*when, *then, *otherwise])
    }

    /// A truth said is known, and given the record's functions as it is.
    fn holds(&mut self, yes: bool) -> usize {
        self.held(Meaning::Holds(yes))
    }

    fn either(&mut self, when: &usize, then: &usize, otherwise: &usize) -> usize {
        self.on("either", &[*when, *then, *otherwise])
    }
}

/// A tree's leaves, in order, and its shape: lists are its branches, and anything else is a number as the
/// representation holds it.
fn leaves<R: Representation>(tree: &Meaning<R>, found: &mut Vec<Meaning<R>>) -> Shape {
    match tree {
        Meaning::List(items) => Shape::List(items.iter().map(|item| leaves(item, found)).collect()),
        leaf => {
            found.push(leaf.clone());
            Shape::Leaf
        }
    }
}

/// `(in R f at)`, its arguments evaluated: what f gives at `at`, run in R.
pub(super) fn run_in<R: Representation>(expr: &Expr, given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    let [says, f, at] = <[Meaning<R>; 3]>::try_from(given).map_err(|_| format!("`{expr}` is (in representation function at)"))?;
    let Meaning::Record(says) = says else {
        return Err(format!("`{expr}` runs a function in a representation, a record of its operations, and is given {}", says.what()));
    };
    let mut point = Vec::new();
    let shape = leaves(&at, &mut point);
    // A function said is written first; one already written, an arrow, is run as it is, and gives a list.
    let (arrow, captured, gives) = match &f {
        Meaning::Function(_) => match written_of(expr, &f, &shape, point.len())? {
            Ok(written) => written,
            Err(why) => return Ok(Meaning::Refused(why)),
        },
        Meaning::Written(arrow) if arrow.inputs().len() == point.len() => {
            ((**arrow).clone(), Vec::new(), Shape::List(arrow.outputs().iter().map(|_| Shape::Leaf).collect()))
        }
        Meaning::Written(arrow) => {
            return Err(format!("`{expr}` gives {} numbers to a function written of {}", point.len(), arrow.inputs().len()));
        }
        other => return Err(format!("`{expr}` runs a function, said in the language or written, and is given {}", other.what())),
    };
    let mut recorded = Recorded { says, r, expr, made: Vec::new(), refused: None };
    let mut inputs: Vec<usize> = point.into_iter().map(|leaf| recorded.held(leaf)).collect();
    // What f was written among is the same wherever the point is: a number as it is, a truth as a flag, each by
    // `constant`.
    for captured in captured {
        let n = match captured {
            Captured::Number(n) => n,
            Captured::Truth(t) => {
                let (one, nought) = (r.borrow_mut().constant(Fraction::whole(1)), r.borrow_mut().constant(Fraction::whole(0)));
                r.borrow_mut().choose(&t, &one, &nought)
            }
        };
        inputs.push(recorded.said("constant", vec![Meaning::Number(n)]));
    }
    let gave = arrow.run_held(&mut recorded, &inputs);
    if let Some(why) = recorded.refused {
        return Err(why);
    }
    let mut gave = gave.into_iter().map(|held| match held {
        Held::Number(place) | Held::Truth(place) => recorded.made[place].clone(),
    });
    // A refusal one of the record's functions came to is carried through the rest, and is what the run comes to.
    Ok(super::known::carried(shaped_meaning(&gives, &mut gave)))
}

/// `(apart tree)`: a tree of records, each saying the same keys, as a record of trees: under each key, the tree of
/// what the records say by it. A record alone is itself. So what `in` gives, a tree of numbers each held as a record
/// of parts, is had a part at a time.
pub(super) fn apart<R: Representation>(expr: &Expr, tree: &Meaning<R>) -> Result<Meaning<R>, String> {
    let items = match tree {
        Meaning::Record(_) => return Ok(tree.clone()),
        Meaning::List(items) if !items.is_empty() => items,
        Meaning::List(_) => return Err(format!("`{expr}`: an empty list says no keys to take it apart by")),
        other => return Err(format!("`{expr}` takes a tree of records apart, and finds {} in it", other.what())),
    };
    let parts: Vec<Meaning<R>> = items.iter().map(|item| apart(expr, item)).collect::<Result<_, _>>()?;
    let Meaning::Record(first) = &parts[0] else { unreachable!("a tree taken apart is a record") };
    let by_key = |key: &String| -> Result<Meaning<R>, String> {
        let each = parts.iter().map(|part| part.field(key).cloned().ok_or_else(|| format!("`{expr}`: the records do not all say `{key}`")));
        Ok(Meaning::List(each.collect::<Result<_, _>>()?))
    };
    let said = |part: &Meaning<R>| matches!(part, Meaning::Record(fields) if fields.len() == first.len());
    if !parts.iter().all(said) {
        return Err(format!("`{expr}`: the records do not all say the same keys"));
    }
    Ok(Meaning::Record(first.iter().map(|(key, _)| Ok((key.clone(), by_key(key)?))).collect::<Result<_, String>>()?))
}

//! What the language knows while writing: functions of lists, records, counts and nothing, applied as the text is
//! written and never written themselves; so every loop is as long as something known, and ends.

use std::cell::RefCell;

use super::eval::*;
use super::forms::keys;
use crate::arrow::Representation;
use crate::expr::Expr;
use crate::number::Fraction;

/// What the language knows while writing: functions of what is known, never written.
pub(super) const KNOWN: [&str; 26] = [
    "list",
    "append",
    "first",
    "rest",
    "nth",
    "length",
    "range",
    "fold",
    "sorted",
    "iterate",
    "nothing?",
    "said?",
    "empty?",
    "list?",
    "record?",
    "merge",
    "apply-named",
    "zip-tree",
    "map-tree",
    "apart",
    "in",
    "enclosed",
    "repeat",
    "refused",
    "refused?",
    "why",
];

/// Of what the language knows, what asks of a refusal, and so is given one as it is; through the rest it is carried.
pub(super) const ASKS: [&str; 2] = ["refused?", "why"];

/// A function applied through one tree, or two of one shape, leaf by leaf: lists and records are gone through,
/// anything else is a leaf.
pub(super) fn zipped<R: Representation>(
    expr: &Expr, f: &Meaning<R>, a: &Meaning<R>, b: Option<&Meaning<R>>, r: &RefCell<R>,
) -> Result<Meaning<R>, String> {
    let unlike = || format!("`{expr}`: two trees of different shapes");
    match (a, b) {
        (Meaning::List(xs), None) => Ok(Meaning::List(xs.iter().map(|x| zipped(expr, f, x, None, r)).collect::<Result<_, _>>()?)),
        (Meaning::List(xs), Some(Meaning::List(ys))) if xs.len() == ys.len() => {
            Ok(Meaning::List(xs.iter().zip(ys.iter()).map(|(x, y)| zipped(expr, f, x, Some(y), r)).collect::<Result<_, _>>()?))
        }
        (Meaning::Record(xs), None) => {
            Ok(Meaning::Record(xs.iter().map(|(k, x)| Ok((k.clone(), zipped(expr, f, x, None, r)?))).collect::<Result<_, String>>()?))
        }
        (Meaning::Record(xs), Some(Meaning::Record(ys))) if xs.len() == ys.len() && xs.iter().zip(ys.iter()).all(|(x, y)| x.0 == y.0) => {
            Ok(Meaning::Record(
                xs.iter()
                    .zip(ys.iter())
                    .map(|((k, x), (_, y))| Ok((k.clone(), zipped(expr, f, x, Some(y), r)?)))
                    .collect::<Result<_, String>>()?,
            ))
        }
        (Meaning::List(_) | Meaning::Record(_), _) | (_, Some(Meaning::List(_) | Meaning::Record(_))) => Err(unlike()),
        (x, None) => apply(expr, f, vec![x.clone()], r),
        (x, Some(y)) => apply(expr, f, vec![x.clone(), y.clone()], r),
    }
}

/// A tree as it is, or the first refusal made among its leaves: a refusal is carried out of a tree it was made in.
pub(super) fn carried<R: Representation>(tree: Meaning<R>) -> Meaning<R> {
    fn within<R: Representation>(tree: &Meaning<R>) -> Option<Meaning<R>> {
        match tree {
            Meaning::Refused(_) => Some(tree.clone()),
            Meaning::List(items) => items.iter().find_map(within),
            Meaning::Record(fields) => fields.iter().find_map(|(_, value)| within(value)),
            _ => None,
        }
    }
    within(&tree).unwrap_or(tree)
}

/// The most a count known while writing may be: a loop is unrolled into what is written, so it is kept short.
pub(super) const LONGEST: usize = 1 << 16;

/// What the language knows while writing, applied.
pub(super) fn known<R: Representation>(expr: &Expr, name: &str, mut given: Vec<Meaning<R>>, r: &RefCell<R>) -> Result<Meaning<R>, String> {
    let wants = |n: usize| match given.len() == n {
        true => Ok(()),
        false => Err(format!("`{expr}` wants {n} argument{}", if n == 1 { "" } else { "s" })),
    };
    let list = |k: usize| match &given[k] {
        Meaning::List(items) => Ok(items.clone()),
        other => Err(format!("`{expr}` wants a list, and is given {}", other.what())),
    };
    let count = |k: usize| match &given[k] {
        Meaning::Known(n) if *n == n.floor() && !n.is_below_zero() && n.about() <= LONGEST as f64 => Ok(n.about() as usize),
        Meaning::Known(n) => Err(format!("`{expr}` wants a whole number from 0 to {LONGEST}, and is given {n}")),
        other => Err(format!("`{expr}` wants a whole number known while writing, and is given {}", other.what())),
    };
    match name {
        "list" => Ok(Meaning::List(given.into())),
        "append" => {
            let mut all = Vec::new();
            for k in 0..given.len() {
                all.extend(list(k)?.iter().cloned());
            }
            Ok(Meaning::List(all.into()))
        }
        "first" | "rest" => {
            wants(1)?;
            let items = list(0)?;
            match (name, items.split_first()) {
                (_, None) => Err(format!("`{expr}`: the list is empty")),
                ("first", Some((first, _))) => Ok(first.clone()),
                (_, Some((_, rest))) => Ok(Meaning::List(rest.into())),
            }
        }
        "nth" => {
            wants(2)?;
            let (items, k) = (list(0)?, count(1)?);
            items.get(k).cloned().ok_or_else(|| format!("`{expr}`: the list has {} and no {k}th, counted from 0", items.len()))
        }
        "length" => {
            wants(1)?;
            Ok(Meaning::Known(Fraction::whole(list(0)?.len() as i64)))
        }
        "range" => {
            wants(1)?;
            Ok(Meaning::List((0..count(0)?).map(|k| Meaning::Known(Fraction::whole(k as i64))).collect()))
        }
        "fold" => {
            // (fold f start xs): f of what is folded so far and the next, from the left.
            wants(3)?;
            let items = list(2)?;
            let mut folded = given.swap_remove(1);
            for item in items.iter() {
                folded = apply(expr, &given[0], vec![folded, item.clone()], r)?;
            }
            Ok(folded)
        }
        "sorted" => {
            // (sorted key xs): xs in order of their keys, each key a number said or a list of them, compared first to
            // last; where two keys are the same, in the order they came.
            wants(2)?;
            let xs = list(1)?;
            let key = |x: &Meaning<R>| -> Result<Vec<Fraction>, String> {
                match apply(expr, &given[0], vec![x.clone()], r)? {
                    Meaning::Known(k) => Ok(vec![k]),
                    Meaning::List(items) => items
                        .iter()
                        .map(|item| match item {
                            Meaning::Known(k) => Ok(*k),
                            other => Err(format!("`{expr}`: a key is numbers said, and has {}", other.what())),
                        })
                        .collect(),
                    other => Err(format!("`{expr}`: a key is numbers said, and is {}", other.what())),
                }
            };
            let mut keyed: Vec<(Vec<Fraction>, Meaning<R>)> = xs.iter().map(|x| Ok((key(x)?, x.clone()))).collect::<Result<_, String>>()?;
            let order = |a: &Fraction, b: &Fraction| match a.minus(*b) {
                Some(d) if d.is_zero() => std::cmp::Ordering::Equal,
                Some(d) if d.is_below_zero() => std::cmp::Ordering::Less,
                Some(_) => std::cmp::Ordering::Greater,
                None => a.about().total_cmp(&b.about()),
            };
            keyed.sort_by(|(a, _), (b, _)| a.iter().zip(b).map(|(x, y)| order(x, y)).find(|o| o.is_ne()).unwrap_or(a.len().cmp(&b.len())));
            Ok(Meaning::List(keyed.into_iter().map(|(_, x)| x).collect()))
        }
        "iterate" => {
            // (iterate n f x): f applied n times, to x and then to what it gave.
            wants(3)?;
            let times = count(0)?;
            let mut x = given.swap_remove(2);
            for _ in 0..times {
                x = apply(expr, &given[1], vec![x], r)?;
            }
            Ok(x)
        }
        "nothing?" => {
            wants(1)?;
            Ok(Meaning::Holds(matches!(given[0], Meaning::Nothing)))
        }
        "said?" => {
            // Whether it is a number said: known while writing, so had exactly, and never written.
            wants(1)?;
            Ok(Meaning::Holds(matches!(given[0], Meaning::Known(_))))
        }
        "list?" | "record?" => {
            wants(1)?;
            Ok(Meaning::Holds(matches!((name, &given[0]), ("list?", Meaning::List(_)) | ("record?", Meaning::Record(_)))))
        }
        "merge" => {
            // Records joined: what a later one says of a key is what is kept, where an earlier said it first.
            let mut fields: Vec<(String, Meaning<R>)> = Vec::new();
            for record in &given {
                let Meaning::Record(said) = record else {
                    return Err(format!("`{expr}` joins records, and is given {}", record.what()));
                };
                for (key, value) in said.iter() {
                    match fields.iter_mut().find(|(known, _)| known == key) {
                        Some(field) => field.1 = value.clone(),
                        None => fields.push((key.clone(), value.clone())),
                    }
                }
            }
            Ok(Meaning::Record(fields.into()))
        }
        "apply-named" => {
            // (apply-named f record): f, each of its names standing for what the record says by it.
            wants(2)?;
            let (Meaning::Function(f), Meaning::Record(fields)) = (&given[0], &given[1]) else {
                return Err(format!("`{expr}` applies a function said with names to a record"));
            };
            let mut by_name = Vec::new();
            for name in &f.names {
                match fields.iter().find(|(key, _)| key == name) {
                    Some((_, value)) => by_name.push(value.clone()),
                    None => return Err(format!("`{expr}`: the function reads `{name}`, and the record says {}", keys(fields))),
                }
            }
            apply(expr, &given[0], by_name, r)
        }
        "zip-tree" => {
            wants(3)?;
            zipped(expr, &given[0], &given[1], Some(&given[2]), r).map(carried)
        }
        "map-tree" => {
            wants(2)?;
            zipped(expr, &given[0], &given[1], None, r).map(carried)
        }
        "apart" => {
            wants(1)?;
            super::held::apart(expr, &given[0])
        }
        "in" => super::held::run_in(expr, given, r),
        "enclosed" => super::written::enclosed(expr, given),
        "repeat" => super::repeat::repeated(expr, given, r),
        "refused" => {
            // (refused why): a refusal, its why known while writing, and kept as it would be said.
            wants(1)?;
            let why = said_back(&given[0])
                .ok_or_else(|| format!("`{expr}`: a refusal's why is known while writing, and this is {}", given[0].what()))?;
            Ok(Meaning::Refused(std::rc::Rc::new(why)))
        }
        "refused?" => {
            wants(1)?;
            Ok(Meaning::Holds(matches!(given[0], Meaning::Refused(_))))
        }
        "why" => {
            // (why refusal): its why, said again as what it was.
            wants(1)?;
            match &given[0] {
                Meaning::Refused(why) => meaning(why, r, &Scope::default()),
                other => Err(format!("`{expr}` reads a refusal's why, and is given {}", other.what())),
            }
        }
        _ => {
            wants(1)?;
            Ok(Meaning::Holds(list(0)?.is_empty()))
        }
    }
}

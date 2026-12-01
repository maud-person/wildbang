//! What a walk carries, as the numbers an arrow takes and gives: its shape, known while writing from what the walk
//! carries before its first step, and kept through every step; its numbers put in order, and taken back in it.

use std::cell::RefCell;

use crate::arrow::Representation;
use crate::expr::Expr;
use crate::lang::{Meaning, number};
use crate::number::Fraction;
use crate::writer::In;

/// The shape of what a walk carries: a number, or a list or a record of shapes.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    One,
    List(Vec<Shape>),
    Record(Vec<(String, Shape)>),
}

impl Shape {
    /// The shape of a meaning a walk can carry: numbers, in lists and records.
    pub fn of<R: Representation>(meaning: &Meaning<R>) -> Result<Shape, String> {
        match meaning {
            Meaning::Number(_) | Meaning::Known(_) => Ok(Shape::One),
            Meaning::List(items) => Ok(Shape::List(items.iter().map(Shape::of).collect::<Result<_, _>>()?)),
            Meaning::Record(fields) => {
                Ok(Shape::Record(fields.iter().map(|(key, value)| Ok((key.clone(), Shape::of(value)?))).collect::<Result<_, String>>()?))
            }
            other => Err(format!("{} cannot be carried along a walk: a walk carries numbers, in lists and records", other.what())),
        }
    }

    /// A meaning of this shape, its numbers taken in order.
    pub fn take<'r, R: Representation + 'r>(&self, from: &mut impl Iterator<Item = In<'r, R>>) -> Meaning<R> {
        match self {
            Shape::One => Meaning::Number(from.next().expect("as many numbers as were put").held()),
            Shape::List(shapes) => Meaning::List(shapes.iter().map(|shape| shape.take(from)).collect()),
            Shape::Record(fields) => Meaning::Record(fields.iter().map(|(key, shape)| (key.clone(), shape.take(from))).collect()),
        }
    }

    /// A meaning of this shape whose every number is its own place among the numbers, said: what asks where a part
    /// of a walk's numbers lies.
    pub fn marked<R: Representation>(&self) -> Meaning<R> {
        let mut places = (0..).map(|k: i64| Meaning::Known(Fraction::whole(k)));
        self.mark(&mut places)
    }

    fn mark<R: Representation>(&self, places: &mut impl Iterator<Item = Meaning<R>>) -> Meaning<R> {
        match self {
            Shape::One => places.next().expect("places without end"),
            Shape::List(shapes) => Meaning::List(shapes.iter().map(|shape| shape.mark(places)).collect()),
            Shape::Record(fields) => Meaning::Record(fields.iter().map(|(key, shape)| (key.clone(), shape.mark(places))).collect()),
        }
    }
}

/// A meaning's numbers, put in order: through lists and records, a number said made one in the representation.
pub fn numbers<'r, R: Representation>(meaning: &Meaning<R>, r: &'r RefCell<R>) -> Result<Vec<In<'r, R>>, String> {
    let mut numbers = Vec::new();
    put(meaning, r, &mut numbers)?;
    Ok(numbers)
}

fn put<'r, R: Representation>(meaning: &Meaning<R>, r: &'r RefCell<R>, into: &mut Vec<In<'r, R>>) -> Result<(), String> {
    match meaning {
        Meaning::List(items) => items.iter().try_for_each(|item| put(item, r, into)),
        Meaning::Record(fields) => fields.iter().try_for_each(|(_, value)| put(value, r, into)),
        other => {
            into.push(In::of(r, number(&Expr::Symbol("carried".into()), other, r)?));
            Ok(())
        }
    }
}

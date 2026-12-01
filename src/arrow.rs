//! An arrow: a function from its inputs to its outputs, as a straight line of operations, each making one value
//! from the inputs and the values made before it.
//!
//! Nothing here knows of a chip, or of what a number is held as. A *representation* says that: what a number
//! is, and what each operation does to it. `run` takes an arrow through one, an operation at a time, so what two
//! representations agree on for each operation they agree on for every arrow made of them.
//!
//! Arrows compose: `then` is one after another, what the first gives being what the second takes.
//!
//! An arrow is built through `push` and `output`, and read through `ops`, `outputs`, `last_uses` and `run`. How
//! it is kept is its own affair, so that it can change without anything that uses an arrow changing with it.
//!
//! Equal operations are one value: an operation asked for twice is made once, and a value may be used as often
//! as it is wanted. So the line says what is computed, and not how often it was written.
//!
//! A *repeat* is a part of the line: a state it starts from (values made before it), a region (operations on the
//! state as a turn finds it, its *slots*, and on values made before the repeat), the state after a turn, an end (a
//! truth the region makes of the state a turn is given) and a bound, a whole number known while writing. What
//! follows reads the state as the repeat leaves it (its *left* values). What a repeat means is its unrolling: each
//! turn the region taken, and every slot kept where the end held (`unrolling`). That meaning is given once, here,
//! so every representation holds a repeat; one may hold it its own way (`Representation::repeat`) and answer to
//! the unrolling. Regions nest; a value made in a region is not seen outside it, and an operation in a region on
//! values made before it only is the one made before, if it was. A chip that does not loop is given `unrolled`.
//!
//! In a text an arrow is written `(lambda (a b c) body)`: its inputs are the names, in order. A program with no
//! such `lambda` is an arrow from nothing, giving a value for each of its expressions. Names and functions are
//! a program's way of saying an arrow, and none is left in one: `lang::lower` evaluates them away.

use std::cell::{RefCell, RefMut};
use std::collections::HashMap;
use std::fmt;

use crate::expr::Expr;
use crate::number::Fraction;

/// A value of an arrow, by its place: the inputs come first, in order, and then what each operation makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Value(u32);

impl Value {
    /// Its place, counted from 0.
    pub fn place(self) -> usize {
        self.0 as usize
    }

    /// The value at a place: for what keeps something of each value by its place, and asks it back.
    pub fn at(place: usize) -> Value {
        Value(place as u32)
    }
}

/// Its place, as a number: what a register for it is named by.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A truth, and whether it is to hold or not.
pub type Literal = (Value, bool);

/// An arrow as its line: its inputs, then each operation a line, each value by its place (`v3`), then what it
/// gives. As long as the arrow, where its written form (`written`) repeats every value shared; so it is what an
/// arrow is compared by, as text.
impl fmt::Display for Arrow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "(takes {})", self.inputs.join(" "))?;
        let names = |values: &[Value]| values.iter().map(|v| format!("v{v}")).collect::<Vec<_>>().join(" ");
        for (value, op) in self.ops() {
            let name = |v: &Value| format!("v{v}");
            match op {
                Op::Constant(number) => writeln!(f, "v{value} {number}")?,
                Op::Holds(yes) => writeln!(f, "v{value} {}", if yes { "yes" } else { "no" })?,
                Op::Slot(repeat, k) => writeln!(f, "v{value} (slot {} {k})", repeat.0)?,
                Op::Left(repeat, k) => {
                    if k == 0 {
                        let looped = &self.repeats[repeat.0 as usize];
                        let (from, next) = (names(&looped.from), names(&looped.next));
                        writeln!(f, "(repeat {} {} (from {from}) (next {next}) (end v{}))", repeat.0, looped.bound, looped.end)?;
                    }
                    writeln!(f, "v{value} (left {} {k})", repeat.0)?
                }
                _ => {
                    let said = op.name().expect("an operation of the theory");
                    let operands: Vec<String> = op.operands().iter().map(name).collect();
                    writeln!(f, "v{value} ({said} {})", operands.join(" "))?;
                }
            }
        }
        let gives: Vec<String> = self.outputs.iter().map(|v| format!("v{v}")).collect();
        writeln!(f, "(gives {})", gives.join(" "))
    }
}

/// One operation, on values made before it: one of the theory's, a generator applied to its operands. To add an
/// arithmetic operation is to add it to `Arith`, and to `Representation`; then every representation and each chip's
/// compiler must say what it is to them, and the compiler says where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Op {
    /// A number, as it was said: exact. Whatever reads the arrow lowers it to its own kind.
    Constant(Fraction),
    /// An arithmetic operation, on as many operands as it takes.
    Arith(Arith, Operands),
    /// Whether the first is above the second: a truth.
    Above(Value, Value),
    /// A truth, as it was said: yes, or no.
    Holds(bool),
    /// The second where the first, a truth, holds; else the third: two numbers, or two truths. Of truths, it is
    /// every truth's logic: both is `(choose a b no)`, either `(choose a yes b)`, and not `(choose a no yes)`.
    Choose(Value, Value, Value),
    /// The k-th value of a repeat's state as a turn finds it: one of its region's inputs, made by `open`.
    Slot(Repeat, u32),
    /// The k-th value of a repeat's state as the repeat leaves it: what the line after it reads, made by `close`.
    Left(Repeat, u32),
}

/// The theory's arithmetic: its operations from numbers to a number. With `above`, which compares two, and `choose`,
/// they are every operation an arrow is made of (the book, chapter 1); each is said here once, its name as a text
/// writes it and how many it takes, and what reads the theory reads it from here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arith {
    Add,
    /// The first less the second.
    Sub,
    Mul,
    /// The first over the second.
    Div,
    /// The square root.
    Sqrt,
    /// The greatest whole number not above it.
    Floor,
    /// The first times the second, plus the third, with no rounding between the product and the sum.
    Fma,
}

impl Arith {
    /// Every one, in the order the theory says them.
    pub const ALL: [Arith; 7] = [Arith::Add, Arith::Sub, Arith::Mul, Arith::Div, Arith::Sqrt, Arith::Floor, Arith::Fma];

    /// Its name, as a text writes it.
    pub const fn name(self) -> &'static str {
        match self {
            Arith::Add => "+",
            Arith::Sub => "-",
            Arith::Mul => "*",
            Arith::Div => "/",
            Arith::Sqrt => "sqrt",
            Arith::Floor => "floor",
            Arith::Fma => "fma",
        }
    }

    /// How many numbers it takes.
    pub const fn arity(self) -> usize {
        match self {
            Arith::Sqrt | Arith::Floor => 1,
            Arith::Add | Arith::Sub | Arith::Mul | Arith::Div => 2,
            Arith::Fma => 3,
        }
    }

    /// The one a text names so.
    pub fn named(name: &str) -> Option<Arith> {
        Arith::ALL.into_iter().find(|arith| arith.name() == name)
    }
}

// Each in `ALL` at its own place, so that what is kept an operation a place may be read by `op as usize`.
const _: () = {
    let mut k = 0;
    while k < Arith::ALL.len() {
        assert!(Arith::ALL[k] as usize == k, "Arith::ALL is in the order the operations are declared");
        k += 1;
    }
};

/// Every operation of the theory, by its name as a text writes it, with how many it takes: the arithmetic, then
/// `above` and `choose`.
pub const OPERATIONS: [(&str, usize); 9] = {
    let mut all = [("above", 2); 9];
    let mut k = 0;
    while k < Arith::ALL.len() {
        all[k] = (Arith::ALL[k].name(), Arith::ALL[k].arity());
        k += 1;
    }
    all[8] = ("choose", 3);
    all
};

/// An operation's operands, as many as it takes: at most three, kept where they are made. Read as a list of them
/// (`&on[..]`), so a pattern names them: `(Arith::Fma, &[a, b, c])`.
#[derive(Clone, Copy, Debug)]
pub struct Operands {
    at: [Value; 3],
    len: u8,
}

impl Operands {
    fn of(on: &[Value]) -> Operands {
        let mut at = [on[0]; 3];
        at[..on.len()].copy_from_slice(on);
        Operands { at, len: on.len() as u8 }
    }

    /// Each put through `to`.
    fn map(self, to: impl Fn(Value) -> Value) -> Operands {
        Operands { at: self.at.map(to), len: self.len }
    }
}

impl std::ops::Deref for Operands {
    type Target = [Value];
    fn deref(&self) -> &[Value] {
        &self.at[..self.len as usize]
    }
}

/// Two are the same operands where they are the same values: what lies past them is not looked at, so equal
/// operations are still one value.
impl PartialEq for Operands {
    fn eq(&self, other: &Operands) -> bool {
        self[..] == other[..]
    }
}

impl Eq for Operands {}

impl std::hash::Hash for Operands {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self[..].hash(state)
    }
}

/// A repeat of an arrow, by its place among the arrow's repeats.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Repeat(u32);

impl Repeat {
    /// Its place among its arrow's repeats, counted from 0.
    pub fn place(self) -> usize {
        self.0 as usize
    }
}

/// A repeat as a chip that loops reads it: its state's values where it starts, after a turn, and as it leaves
/// them; its end and its bound; and where its region is.
pub struct Looping<'a> {
    pub from: &'a [Value],
    pub next: &'a [Value],
    pub end: Value,
    pub bound: usize,
    /// Its slots, the state as a turn finds it, in order.
    pub slots: Vec<Value>,
    /// What it leaves, in order.
    pub lefts: Vec<Value>,
    /// Its region's operations, by their indices in the line (`ops`), after its slots.
    pub region: std::ops::Range<usize>,
    /// What its end is made of, by index, in the line's order; None where a repeat within it makes the end.
    pub ends: Option<&'a [usize]>,
}

/// What an arrow keeps of a repeat beside its line.
#[derive(Clone)]
struct Looped {
    /// The state it starts from, made before it.
    from: Vec<Value>,
    /// The state after a turn, made in its region or before it.
    next: Vec<Value>,
    /// The truth that says a lane has ended, of the state a turn is given.
    end: Value,
    /// The most turns.
    bound: usize,
    /// Where its first slot is in the line (an index of `ops`); its region's operations follow its slots.
    slots: usize,
    /// Where its first left value is: its region ends there.
    lefts: usize,
    /// What its end is made of in its region, in the line's order: what is done to learn whether a lane has ended
    /// without taking the turn. None where a repeat within it makes the end.
    ends: Option<Vec<usize>>,
    /// Of its region, the operations a slot goes into, in the line's order: the rest give every turn what they
    /// gave the first, so a turn after the first does only these. None where a repeat within it is.
    varying: Option<Vec<usize>>,
}

/// What a value is: a number, or a truth. It is not declared. It is found, from the operation that makes the
/// value: `above` and `holds` make a truth, `choose` makes what it chooses between, an input is a number, and every
/// other operation makes a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Number,
    Truth,
}

impl Op {
    /// An arithmetic operation, on as many operands as it takes.
    pub fn of(arith: Arith, on: &[Value]) -> Op {
        assert_eq!(on.len(), arith.arity(), "{} takes {}", arith.name(), arith.arity());
        Op::Arith(arith, Operands::of(on))
    }

    /// Its name as a text writes it, where it has one: an operation of the theory.
    pub fn name(self) -> Option<&'static str> {
        match self {
            Op::Arith(arith, _) => Some(arith.name()),
            Op::Above(..) => Some("above"),
            Op::Choose(..) => Some("choose"),
            _ => None,
        }
    }

    /// The same operation on other values: each operand put through `to`.
    fn on(self, to: impl Fn(Value) -> Value) -> Op {
        match self {
            Op::Arith(arith, on) => Op::Arith(arith, on.map(to)),
            Op::Above(a, b) => Op::Above(to(a), to(b)),
            Op::Choose(when, a, b) => Op::Choose(to(when), to(a), to(b)),
            _ => self,
        }
    }

    /// The values it works on.
    pub fn operands(self) -> Vec<Value> {
        match self {
            Op::Arith(_, on) => on.to_vec(),
            Op::Above(a, b) => vec![a, b],
            Op::Choose(a, b, c) => vec![a, b, c],
            _ => vec![],
        }
    }
}

/// How long a value is wanted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Nothing wants it: the operation that makes it need not be done.
    Never,
    /// The operation that makes this value is the last to want it.
    Last(Value),
    /// The arrow gives it: it is wanted to the end.
    Output,
}

/// What it takes, a straight line of operations, and which of the values it gives.
#[derive(Clone)]
pub struct Arrow {
    /// The names of its inputs, in order.
    inputs: Vec<String>,
    ops: Vec<Op>,
    /// What kind each operation makes.
    kinds: Vec<Kind>,
    outputs: Vec<Value>,
    /// The value each operation already in the line makes, of those seen where the line now ends.
    made: HashMap<Op, Value>,
    repeats: Vec<Looped>,
    /// The repeats whose regions the line is in now, the innermost last.
    open: Vec<Repeat>,
    /// The innermost repeat each operation was made in.
    within: Vec<Option<Repeat>>,
}

impl Arrow {
    /// An arrow from these inputs, with nothing in its line yet.
    pub fn new(inputs: Vec<String>) -> Arrow {
        Arrow {
            inputs,
            ops: Vec::new(),
            kinds: Vec::new(),
            outputs: Vec::new(),
            made: HashMap::new(),
            repeats: Vec::new(),
            open: Vec::new(),
            within: Vec::new(),
        }
    }

    /// The names of its inputs, in order.
    pub fn inputs(&self) -> &[String] {
        &self.inputs
    }

    /// The value that is its k-th input.
    pub fn input(&self, k: usize) -> Value {
        assert!(k < self.inputs.len(), "an input its arrow does not have");
        Value(k as u32)
    }

    /// How many values it has: its inputs, and what its operations make.
    fn values(&self) -> usize {
        self.inputs.len() + self.ops.len()
    }

    /// What kind of thing a value is: found from what makes it.
    pub fn kind(&self, value: Value) -> Kind {
        match value.place().checked_sub(self.inputs.len()) {
            Some(k) => self.kinds[k],
            None => Kind::Number,
        }
    }

    /// Whether an operation's operands are of the kinds it works on. `choose` wants a truth, and two numbers or
    /// two truths; every other operation wants numbers.
    pub fn fits(&self, op: Op) -> Result<(), String> {
        let wants = |k: usize| match (op, k) {
            (Op::Choose(..), 0) => Kind::Truth,
            (Op::Choose(_, then, _), _) => self.kind(then),
            _ => Kind::Number,
        };
        for (k, operand) in op.operands().into_iter().enumerate() {
            match (self.kind(operand), wants(k)) {
                (Kind::Truth, Kind::Number) => {
                    return Err("a truth where a number is wanted".into());
                }
                (Kind::Number, Kind::Truth) => {
                    return Err("a number where a truth is wanted".into());
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// What kind of thing an operation makes, from what it is made of.
    fn makes(&self, op: Op) -> Kind {
        match op {
            Op::Above(..) | Op::Holds(_) => Kind::Truth,
            Op::Choose(_, then, _) => self.kind(then),
            _ => Kind::Number,
        }
    }

    /// The value an operation makes. It is added to the end of the line, unless the line has it already.
    pub fn push(&mut self, op: Op) -> Value {
        assert!(!matches!(op, Op::Slot(..) | Op::Left(..)), "a repeat's slots and what it leaves are made by open and close");
        if let Some(&value) = self.made.get(&op) {
            assert!(self.seen(value), "an operation made in a region the line has left");
            return value;
        }
        assert_eq!(self.fits(op), Ok(()), "an operation on values of the wrong kind");
        let known = op.operands().iter().all(|&value| self.seen(value));
        assert!(known, "an operation on a value its arrow has not made, or made in a region it is not in");
        let value = self.place(op, self.makes(op));
        self.made.insert(op, value);
        value
    }

    /// An operation put at the end of the line, as made where the line is now.
    fn place(&mut self, op: Op, kind: Kind) -> Value {
        self.kinds.push(kind);
        self.ops.push(op);
        self.within.push(self.open.last().copied());
        Value(self.values() as u32 - 1)
    }

    /// Whether a value is made, and may be read where the line is now: not in a region the line has left.
    fn seen(&self, value: Value) -> bool {
        match value.place().checked_sub(self.inputs.len()) {
            None => true,
            Some(k) => k < self.ops.len() && self.within[k].is_none_or(|repeat| self.open.contains(&repeat)),
        }
    }

    /// A repeat of this arrow, as a chip that loops reads it.
    pub fn looping(&self, repeat: Repeat) -> Looping<'_> {
        let looped = &self.repeats[repeat.0 as usize];
        let n = looped.from.len();
        let at = |k: usize| Value((self.inputs.len() + k) as u32);
        Looping {
            from: &looped.from,
            next: &looped.next,
            end: looped.end,
            bound: looped.bound,
            slots: (looped.slots..looped.slots + n).map(at).collect(),
            lefts: (looped.lefts..looped.lefts + n).map(at).collect(),
            region: looped.slots + n..looped.lefts,
            ends: looped.ends.as_deref(),
        }
    }

    /// Whether it has a repeat: if so, a chip that does not loop is given it `unrolled`.
    pub fn loops(&self) -> bool {
        !self.repeats.is_empty()
    }

    /// Begin a repeat, from a state of values made before it, of at most `bound` turns: its slots, the state as a
    /// turn finds it. What is pushed until it is closed is its region.
    pub fn open(&mut self, from: &[Value], bound: usize) -> (Repeat, Vec<Value>) {
        assert!(!from.is_empty(), "a repeat carries a state");
        assert!(from.iter().all(|&value| self.seen(value)), "a repeat from a value its arrow has not made here");
        let repeat = Repeat(self.repeats.len() as u32);
        let slots = self.ops.len();
        let looped = Looped { from: from.to_vec(), next: Vec::new(), end: Value(0), bound, slots, lefts: slots, ends: None, varying: None };
        self.repeats.push(looped);
        self.open.push(repeat);
        let slots = from.iter().enumerate().map(|(k, &value)| self.place(Op::Slot(repeat, k as u32), self.kind(value)));
        (repeat, slots.collect())
    }

    /// End the innermost repeat: the state after a turn, of the same kinds as the state it started from, and the
    /// truth that says a lane has ended, of the state the turn was given. What the repeat leaves, which the line
    /// after it reads; nothing made in its region is seen after it.
    pub fn close(&mut self, repeat: Repeat, next: &[Value], end: Value) -> Vec<Value> {
        assert_eq!(self.open.last(), Some(&repeat), "the repeat closed is the innermost one open");
        let from = self.repeats[repeat.0 as usize].from.clone();
        assert_eq!(next.len(), from.len(), "a turn gives as many values as it is given");
        assert!(next.iter().chain([&end]).all(|&value| self.seen(value)), "a turn gives a value its arrow has not made here");
        let kinds = from.iter().zip(next).all(|(&a, &b)| self.kind(a) == self.kind(b));
        assert!(kinds, "a turn gives the kinds it is given");
        assert_eq!(self.kind(end), Kind::Truth, "a repeat's end is a truth");
        let (ends, varying) = (self.ends(repeat, end), self.varying(repeat));
        self.open.pop();
        let first = self.inputs.len() + self.repeats[repeat.0 as usize].slots;
        self.made.retain(|_, value| value.place() < first);
        let lefts = self.ops.len();
        let looped = &mut self.repeats[repeat.0 as usize];
        (looped.next, looped.end, looped.lefts, looped.ends, looped.varying) = (next.to_vec(), end, lefts, ends, varying);
        from.iter().enumerate().map(|(k, &value)| self.place(Op::Left(repeat, k as u32), self.kind(value))).collect()
    }

    /// The operations of a repeat's region a slot goes into; None where a repeat within it is.
    fn varying(&self, repeat: Repeat) -> Option<Vec<usize>> {
        let looped = &self.repeats[repeat.0 as usize];
        let region = looped.slots + looped.from.len();
        let mut varies = vec![false; self.ops.len()];
        let mut varying = Vec::new();
        for k in looped.slots..self.ops.len() {
            match self.ops[k] {
                Op::Slot(r, _) if r == repeat => varies[k] = true,
                Op::Slot(..) | Op::Left(..) => return None,
                op => {
                    let slotted = |v: Value| v.place().checked_sub(self.inputs.len()).is_some_and(|j| j >= looped.slots && varies[j]);
                    if op.operands().into_iter().any(slotted) {
                        varies[k] = true;
                        varying.push(k);
                    }
                }
            }
        }
        debug_assert!(varying.iter().all(|&k| k >= region));
        Some(varying)
    }

    /// What a repeat's end is made of in its region, in the line's order; None where a repeat within makes it.
    fn ends(&self, repeat: Repeat, end: Value) -> Option<Vec<usize>> {
        let looped = &self.repeats[repeat.0 as usize];
        let region = looped.slots + looped.from.len();
        let mut made = vec![false; self.ops.len()];
        let mut wanted = vec![end];
        while let Some(value) = wanted.pop() {
            let Some(k) = value.place().checked_sub(self.inputs.len()).filter(|&k| k >= region && !made[k]) else { continue };
            match self.ops[k] {
                Op::Slot(..) | Op::Left(..) => return None,
                op => wanted.extend(op.operands()),
            }
            made[k] = true;
        }
        Some((region..self.ops.len()).filter(|&k| made[k]).collect())
    }

    /// Say that a value is one the arrow gives.
    pub fn output(&mut self, value: Value) {
        self.outputs.push(value);
    }

    /// The operations in order, each with the value it makes.
    pub fn ops(&self) -> impl Iterator<Item = (Value, Op)> + '_ {
        self.ops.iter().enumerate().map(|(k, &op)| (Value((self.inputs.len() + k) as u32), op))
    }

    /// The values the arrow gives.
    pub fn outputs(&self) -> &[Value] {
        &self.outputs
    }

    /// Do another arrow's operations in this one, its inputs standing for the values given: where each of its
    /// values went, by its place there.
    fn take_in(&mut self, other: &Arrow, inputs: &[Value]) -> Vec<Value> {
        let mut went = inputs.to_vec();
        // Each of its repeats as made here, with its slots, and then what it leaves.
        let mut ours: Vec<Option<(Repeat, Vec<Value>)>> = vec![None; other.repeats.len()];
        for op in &other.ops {
            let here = match *op {
                Op::Slot(theirs, 0) => {
                    let looped = &other.repeats[theirs.0 as usize];
                    let from: Vec<Value> = looped.from.iter().map(|v| went[v.place()]).collect();
                    let (repeat, slots) = self.open(&from, looped.bound);
                    ours[theirs.0 as usize] = Some((repeat, slots));
                    ours[theirs.0 as usize].as_ref().expect("just made").1[0]
                }
                Op::Left(theirs, 0) => {
                    let looped = &other.repeats[theirs.0 as usize];
                    let next: Vec<Value> = looped.next.iter().map(|v| went[v.place()]).collect();
                    let (repeat, _) = ours[theirs.0 as usize].take().expect("a repeat is closed after it is opened");
                    let lefts = self.close(repeat, &next, went[looped.end.place()]);
                    ours[theirs.0 as usize] = Some((repeat, lefts));
                    ours[theirs.0 as usize].as_ref().expect("just made").1[0]
                }
                Op::Slot(theirs, k) | Op::Left(theirs, k) => ours[theirs.0 as usize].as_ref().expect("made at its first").1[k as usize],
                op => self.push(op.on(|value| went[value.place()])),
            };
            went.push(here);
        }
        went
    }

    /// One arrow and then another: what the first gives is what the second takes. Arrows compose, and this is
    /// how. The whole is one line, so a value both halves make is made once.
    pub fn then(&self, next: &Arrow) -> Result<Arrow, String> {
        if self.outputs.len() != next.inputs.len() {
            return Err(format!("the first gives {} values and the second takes {}", self.outputs.len(), next.inputs.len()));
        }
        let mut whole = Arrow::new(self.inputs.clone());
        let inputs: Vec<Value> = (0..self.inputs.len()).map(|k| whole.input(k)).collect();
        let first = whole.take_in(self, &inputs);
        let between: Vec<Value> = self.outputs.iter().map(|out| first[out.place()]).collect();
        let second = whole.take_in(next, &between);
        for out in &next.outputs {
            whole.output(second[out.place()]);
        }
        Ok(whole)
    }

    /// The arrow taken `n` times side by side, each copy its own inputs and outputs (all of the first copy's, then
    /// the next's), their operations interleaved, one of each in turn, so that a chip has a copy's operation to do
    /// while another's waits. A repeat is one repeat of all the copies' states, ended where every copy has ended;
    /// in its turn each copy keeps its own state where its own end held, so each gives the bits it gives alone.
    /// None where a repeat is within another, which is not widened.
    pub fn widened(&self, n: usize) -> Option<Arrow> {
        let mut open = 0;
        for op in &self.ops {
            match op {
                Op::Slot(_, 0) => open += 1,
                Op::Left(_, 0) => open -= 1,
                _ => {}
            }
            if open > 1 {
                return None;
            }
        }
        let n = n.max(1);
        let names: Vec<String> = (0..n).flat_map(|c| self.inputs.iter().map(move |name| format!("{name}#{c}"))).collect();
        let mut a = Arrow::new(names);
        let mut went: Vec<Vec<Value>> =
            (0..n).map(|c| (0..self.inputs.len()).map(|k| Value((c * self.inputs.len() + k) as u32)).collect()).collect();
        // A repeat of the copies' states, made at its first slot: the repeat, and its slots, then what it leaves.
        let mut made: Vec<Option<(Repeat, Vec<Value>)>> = vec![None; self.repeats.len()];
        for &op in &self.ops {
            match op {
                Op::Slot(theirs, k) => {
                    let looped = &self.repeats[theirs.0 as usize];
                    let m = looped.from.len();
                    if k == 0 {
                        let from: Vec<Value> =
                            (0..n).flat_map(|c| looped.from.iter().map(|v| went[c][v.place()]).collect::<Vec<_>>()).collect();
                        made[theirs.0 as usize] = Some(a.open(&from, looped.bound));
                    }
                    let slots = &made[theirs.0 as usize].as_ref().expect("opened at its first slot").1;
                    for (c, went) in went.iter_mut().enumerate() {
                        went.push(slots[c * m + k as usize]);
                    }
                }
                Op::Left(theirs, k) => {
                    let looped = &self.repeats[theirs.0 as usize];
                    let m = looped.from.len();
                    if k == 0 {
                        let (repeat, slots) = made[theirs.0 as usize].take().expect("a repeat is closed after it is opened");
                        let mut next = Vec::new();
                        let no = a.push(Op::Holds(false));
                        let mut all = None;
                        for (c, went) in went.iter().enumerate() {
                            let end = went[looped.end.place()];
                            for (j, v) in looped.next.iter().enumerate() {
                                next.push(a.push(Op::Choose(end, slots[c * m + j], went[v.place()])));
                            }
                            all = Some(match all {
                                None => end,
                                Some(before) => a.push(Op::Choose(end, before, no)),
                            });
                        }
                        let left = a.close(repeat, &next, all.expect("a copy at least"));
                        made[theirs.0 as usize] = Some((repeat, left));
                    }
                    let left = &made[theirs.0 as usize].as_ref().expect("closed at its first").1;
                    for (c, went) in went.iter_mut().enumerate() {
                        went.push(left[c * m + k as usize]);
                    }
                }
                op => {
                    for went in went.iter_mut() {
                        let here = a.push(op.on(|v| went[v.place()]));
                        went.push(here);
                    }
                }
            }
        }
        for went in &went {
            for output in &self.outputs {
                a.output(went[output.place()]);
            }
        }
        Some(a)
    }

    /// The arrow, said again: an expression for each value it gives, over its inputs' names. A value two things
    /// want is written out for each of them.
    pub fn written(&self) -> Vec<Expr> {
        if self.loops() {
            return self.unrolled().written();
        }
        let mut said: Vec<Expr> = self.inputs.iter().cloned().map(Expr::Symbol).collect();
        for op in &self.ops {
            let (name, operands) = match op {
                Op::Constant(number) => {
                    said.push(Expr::Number(*number));
                    continue;
                }
                Op::Holds(yes) => {
                    said.push(Expr::Symbol(if *yes { "yes" } else { "no" }.into()));
                    continue;
                }
                Op::Slot(..) | Op::Left(..) => unreachable!("an arrow with no repeat"),
                _ => (op.name().expect("an operation of the theory"), op.operands()),
            };
            let mut items = vec![Expr::Symbol(name.into())];
            items.extend(operands.iter().map(|operand| said[operand.place()].clone()));
            said.push(Expr::List(items));
        }
        self.outputs.iter().map(|output| said[output.place()].clone()).collect()
    }

    /// The most values held at once if the line is done in its order: an input is taken up where it is first
    /// wanted, a value is let go after the last operation that wants it, and that operation's own value may
    /// take its place. It is how many registers the line needs, and it depends on the order.
    pub fn most_held(&self) -> usize {
        assert!(!self.loops(), "how many values a line holds is asked of its unrolling");
        let uses = self.last_uses();
        let mut held: Vec<Value> = Vec::new();
        let mut most = 0;
        let mut take = |held: &mut Vec<Value>, value: Value| {
            if !held.contains(&value) {
                held.push(value);
                most = most.max(held.len());
            }
        };
        for (value, op) in self.ops() {
            if uses[value.place()] == Use::Never {
                continue;
            }
            let operands = op.operands();
            for &operand in &operands {
                take(&mut held, operand);
            }
            let dying = |operand: &Value| uses[operand.place()] == Use::Last(value);
            if operands.iter().any(dying) {
                held.retain(|operand| !dying(operand));
            }
            take(&mut held, value);
        }
        for &output in &self.outputs {
            take(&mut held, output);
        }
        most
    }

    /// The same arrow with its line in another order, if that order holds fewer values at once: each operation
    /// does first the operand that needs the most held to make it, so the least is held while the rest are
    /// made. For an expression with nothing shared this is the best order there is (Sethi and Ullman). Where
    /// values are shared it is a good guess, and it is kept only if it is better.
    pub fn ordered(&self) -> Option<Arrow> {
        assert!(!self.loops(), "a line is ordered unrolled");
        // What making each value needs held at once, were nothing shared: its operands' needs, the greatest
        // first, each with the ones before it held.
        let mut need = vec![1; self.values()];
        let greatest_first = |need: &[usize], op: Op| {
            let mut operands = op.operands();
            operands.sort_by_key(|operand| std::cmp::Reverse(need[operand.place()]));
            operands
        };
        for (value, op) in self.ops() {
            let operands = greatest_first(&need, op);
            let each = operands.iter().enumerate();
            need[value.place()] = each.map(|(k, o)| need[o.place()] + k).max().unwrap_or(1);
        }
        let mut again = Arrow::new(self.inputs.clone());
        let mut went: Vec<Option<Value>> =
            (0..self.values()).map(|place| (place < self.inputs.len()).then_some(Value(place as u32))).collect();
        // Each output in turn, and under each what it wants: operands before the operation, the neediest first.
        let mut wanted: Vec<Value> = self.outputs.iter().rev().copied().collect();
        while let Some(&value) = wanted.last() {
            if went[value.place()].is_some() {
                wanted.pop();
                continue;
            }
            let op = self.ops[value.place() - self.inputs.len()];
            let operands = greatest_first(&need, op);
            let unmade: Vec<Value> = operands.iter().rev().copied().filter(|operand| went[operand.place()].is_none()).collect();
            if unmade.is_empty() {
                let here = again.push(op.on(|operand| went[operand.place()].expect("made")));
                went[value.place()] = Some(here);
                wanted.pop();
            } else {
                wanted.extend(unmade);
            }
        }
        for output in &self.outputs {
            again.output(went[output.place()].expect("an output is made"));
        }
        (again.most_held() < self.most_held()).then_some(again)
    }

    /// How many operations it does: those something wants, a number that was said not being one. A repeat's
    /// region is counted once, its slots and what it leaves not at all.
    pub fn operations(&self) -> usize {
        let wanted = self.wanted();
        let counted = |op: &Op| !matches!(op, Op::Constant(_) | Op::Slot(..) | Op::Left(..));
        self.ops().filter(|(value, op)| wanted[value.place()] && counted(op)).count()
    }

    /// For each value wanted, by its place, the truths it is wanted under, each holding or not: what every use of it
    /// asks, where `choose` asks for its second only where its truth holds and its third only where it does not. In the
    /// order the truths are made, so a block outside is the one made first. A repeat's state, its turn's and its end
    /// are wanted under nothing.
    pub fn guards(&self, wanted: &[bool]) -> Vec<Option<Vec<Literal>>> {
        let mut guards: Vec<Option<Vec<Literal>>> = vec![None; wanted.len()];
        let meet = |guards: &mut Vec<Option<Vec<Literal>>>, value: Value, guard: Vec<Literal>| {
            let met = match guards[value.place()].take() {
                None => guard,
                Some(was) => was.into_iter().filter(|l| guard.contains(l)).collect(),
            };
            guards[value.place()] = Some(met);
        };
        let under = |guard: &[Literal], literal: Literal| {
            let mut guard = guard.to_vec();
            if !guard.contains(&literal) {
                guard.push(literal);
                guard.sort_by_key(|(truth, yes)| (truth.place(), !yes));
            }
            guard
        };
        for &output in self.outputs() {
            meet(&mut guards, output, Vec::new());
        }
        let ops: Vec<(Value, Op)> = self.ops().collect();
        for &(value, op) in ops.iter().rev() {
            let Some(guard) = guards[value.place()].clone().filter(|_| wanted[value.place()]) else { continue };
            match op {
                Op::Choose(when, then, otherwise) => {
                    meet(&mut guards, when, guard.clone());
                    meet(&mut guards, then, under(&guard, (when, true)));
                    meet(&mut guards, otherwise, under(&guard, (when, false)));
                }
                Op::Left(repeat, _) => {
                    let looping = self.looping(repeat);
                    for &v in looping.from.iter().chain(looping.next).chain([&looping.end]) {
                        meet(&mut guards, v, Vec::new());
                    }
                }
                op => op.operands().into_iter().for_each(|v| meet(&mut guards, v, guard.clone())),
            }
        }
        guards
    }

    /// What a point runs of the line, and what the line gives it: for each value, by its place, whether it is an
    /// operation counted (`operations`) wanted under truths that all hold at these inputs (`guards`). So a lane of a
    /// chip that blocks under truths runs it, and no other: what `operations` counts is what is written, and this is
    /// what is run. Every operation is done here, as `run` does them; of a line that does not loop, on f32.
    pub fn run_counted(&self, guards: &[Option<Vec<Literal>>], wanted: &[bool], inputs: &[f32]) -> (Vec<f32>, Vec<bool>) {
        assert!(!self.loops(), "what a point runs is asked of a line that does not loop");
        assert_eq!(inputs.len(), self.inputs.len(), "a value for each input");
        let mut representation = crate::represent::Float32;
        let mut running: Running<'_, crate::represent::Float32> = Running { arrow: self, values: Vec::with_capacity(self.values()) };
        running.values.extend(inputs.iter().map(|&n| Some(Held::Number(n))));
        running.values.resize(self.values(), None);
        let lent: RefCell<&mut crate::represent::Float32> = RefCell::new(&mut representation);
        running.span(&lent, 0, self.ops.len());
        let counted = |op: &Op| !matches!(op, Op::Constant(_) | Op::Slot(..) | Op::Left(..));
        let ran = |(value, op): (Value, Op)| {
            let holds = |&(truth, yes): &Literal| running.truth(truth) == yes;
            wanted[value.place()] && counted(&op) && guards[value.place()].iter().flatten().all(holds)
        };
        let mut run = vec![false; self.inputs.len()];
        run.extend(self.ops().map(ran));
        let gave = self.outputs.iter().map(|&output| running.number(output)).collect();
        (gave, run)
    }

    /// A run of the line's values, in the order a chip that blocks under truths wants them: what is wanted only under a
    /// truth (`guards`) put after the truth, where the truth is made later in the same run. Each such value waits, and
    /// is let go, in the order it came, once every truth it is wanted under that the run makes is made. A truth never
    /// waits on what is wanted only under it, which would then be wanted where it is not, so everything waited for is
    /// made, and every value still comes after what it is made of. The line says a truth after what it chooses between
    /// (a `let` before its `choose`), and a block can be opened only under a truth already made; the bits any lane
    /// gives are the same in either order.
    pub fn truths_first(&self, run: &[Value], guards: &[Option<Vec<Literal>>]) -> Vec<Value> {
        let mut later = vec![false; self.values()];
        for value in run {
            later[value.place()] = true;
        }
        let mut made = vec![false; self.values()];
        let ready = |value: &Value, made: &[bool]| {
            guards[value.place()].iter().flatten().all(|(truth, _)| made[truth.place()] || !later[truth.place()])
        };
        let (mut ordered, mut waiting): (Vec<Value>, Vec<Value>) = (Vec::with_capacity(run.len()), Vec::new());
        for &value in run {
            if !ready(&value, &made) {
                waiting.push(value);
                continue;
            }
            made[value.place()] = true;
            ordered.push(value);
            // What waited and may go now, in the order it came, until nothing more may.
            while let Some(k) = waiting.iter().position(|w| ready(w, &made)) {
                let value = waiting.remove(k);
                made[value.place()] = true;
                ordered.push(value);
            }
        }
        assert!(waiting.is_empty(), "a truth waited on what is wanted only under it");
        ordered
    }

    /// For each value, by its place, whether anything it gives is made of it: where a repeat leaves a value that
    /// is wanted, all it starts from, its turn's state and its end are wanted.
    pub fn wanted(&self) -> Vec<bool> {
        let mut wanted = vec![false; self.values()];
        let mut looped = vec![false; self.repeats.len()];
        let mut to_do: Vec<Value> = self.outputs.clone();
        while let Some(value) = to_do.pop() {
            if std::mem::replace(&mut wanted[value.place()], true) {
                continue;
            }
            let Some(k) = value.place().checked_sub(self.inputs.len()) else { continue };
            match self.ops[k] {
                Op::Slot(repeat, _) | Op::Left(repeat, _) => {
                    if !std::mem::replace(&mut looped[repeat.0 as usize], true) {
                        let it = &self.repeats[repeat.0 as usize];
                        to_do.extend(it.from.iter().chain(&it.next).chain([&it.end]));
                    }
                }
                op => to_do.extend(op.operands()),
            }
        }
        wanted
    }

    /// For each value, by its place, how long it is wanted. Found from the end of the line backwards, so an
    /// operation that nothing wants does not make its operands wanted.
    pub fn last_uses(&self) -> Vec<Use> {
        assert!(!self.loops(), "how long a value is wanted is asked of a line unrolled");
        let mut uses = vec![Use::Never; self.values()];
        for output in &self.outputs {
            uses[output.place()] = Use::Output;
        }
        for (value, op) in self.ops().collect::<Vec<_>>().into_iter().rev() {
            if uses[value.place()] == Use::Never {
                continue;
            }
            for operand in op.operands() {
                if uses[operand.place()] == Use::Never {
                    uses[operand.place()] = Use::Last(value);
                }
            }
        }
        uses
    }

    /// A digest of what the arrow computes, whatever order its line says it in: its graph's, not its line's. Each
    /// value is hashed from its operation and its operands' hashes: an input by its place; a slot by its place in its
    /// repeat's state and how deep the repeat lies; what a repeat leaves by the repeat's own hash, of its bound, the
    /// state it starts from, the state after a turn and its end. The arrow's is of how many it takes and what it
    /// gives, in order. So two lines of one graph have one digest, an operation no output is made of is no part of
    /// it, and a change of anything computed is a change of it. What the gate holds a walk's meaning by; a gem, which
    /// is of a kernel, is still keyed by the line the kernel is made from (`gems.rs`).
    pub fn graph(&self) -> u64 {
        let (inputs, mut hashes) = (self.inputs.len(), Vec::with_capacity(self.values()));
        hashes.extend((0..inputs).map(|k| mixed(b'i', [k as u64])));
        let of = |hashes: &[u64], value: Value| hashes[value.place()];
        let repeat = |hashes: &[u64], r: Repeat| {
            let looped = &self.repeats[r.place()];
            let state = |values: &[Value]| mixed(b's', values.iter().map(|&v| of(hashes, v)));
            mixed(b'r', [looped.bound as u64, state(&looped.from), state(&looped.next), of(hashes, looped.end)])
        };
        // How deep the repeat each slot is of lies: the repeats the line is in, as it is gone along.
        let mut open: Vec<Repeat> = Vec::new();
        for (k, &op) in self.ops.iter().enumerate() {
            if let Some(r) = self.repeats.iter().position(|looped| looped.slots == k) {
                open.push(Repeat(r as u32));
            }
            if open.last().is_some_and(|r| self.repeats[r.place()].lefts == k) {
                open.pop();
            }
            let hash = match op {
                Op::Constant(c) => {
                    let (top, bottom) = c.parts();
                    mixed(b'c', [top as u64, (top >> 64) as u64, bottom as u64, (bottom >> 64) as u64])
                }
                Op::Arith(arith, on) => mixed(b'a', std::iter::once(arith as u64).chain(on.iter().map(|&v| of(&hashes, v)))),
                Op::Above(a, b) => mixed(b'>', [of(&hashes, a), of(&hashes, b)]),
                Op::Holds(yes) => mixed(b'h', [yes as u64]),
                Op::Choose(when, a, b) => mixed(b'?', [of(&hashes, when), of(&hashes, a), of(&hashes, b)]),
                Op::Slot(r, place) => {
                    let depth = open.iter().position(|&o| o == r).expect("a slot is in its repeat's region");
                    mixed(b'l', [depth as u64, place as u64])
                }
                Op::Left(r, place) => mixed(b'L', [repeat(&hashes, r), place as u64]),
            };
            hashes.push(hash);
        }
        mixed(b'A', std::iter::once(inputs as u64).chain(self.outputs.iter().map(|&v| of(&hashes, v))))
    }

    /// Take the arrow through a representation, an operation at a time: what it gives for these inputs, held
    /// as that representation holds a number. A repeat is handed to the representation (`Representation::repeat`).
    pub fn run<R: Representation>(&self, representation: &mut R, inputs: &[R::Number]) -> Vec<R::Number> {
        self.run_held(representation, inputs)
            .into_iter()
            .map(|held| match held {
                Held::Number(number) => number,
                Held::Truth(_) => unreachable!("an arrow gives numbers"),
            })
            .collect()
    }

    /// As `run`, of an arrow that may give truths beside numbers: each as it is held. No chip is given such an arrow;
    /// a text runs one where it asks a truth of a representation (`lang`'s `in`).
    pub fn run_held<R: Representation>(&self, representation: &mut R, inputs: &[R::Number]) -> Vec<Held<R>> {
        assert_eq!(inputs.len(), self.inputs.len(), "a value for each input");
        let mut running = Running { arrow: self, values: Vec::with_capacity(self.values()) };
        running.values.extend(inputs.iter().map(|&n| Some(Held::Number(n))));
        running.values.resize(self.values(), None);
        running.span(&RefCell::new(representation), 0, self.ops.len());
        self.outputs.iter().map(|output| running.get(*output)).collect()
    }

    /// The same arrow with each repeat written as its unrolling: its region taken `bound` times, each turn's
    /// state kept where the end held. What a chip that does not loop is given; line for line what the turns
    /// were when they were composed by hand, each step ending in its keep (the census's `drawn` digests).
    pub fn unrolled(&self) -> Arrow {
        if !self.loops() {
            return self.clone();
        }
        let names: Vec<&str> = self.inputs.iter().map(String::as_str).collect();
        let mut writer = crate::writer::Writer::unrolling(&names);
        let given: Vec<Value> = (0..names.len()).map(|k| writer.input(k)).collect();
        let gave = self.run(&mut writer, &given);
        writer.finish(&gave)
    }
}

/// Some numbers hashed into one, under a tag that says what they are of: the same on every build, and mixed so that
/// each bit of each number moves every bit of what it comes to (the finishing steps of MurmurHash3).
pub fn mixed(tag: u8, parts: impl IntoIterator<Item = u64>) -> u64 {
    let mix = |mut h: u64| {
        h ^= h >> 33;
        h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
        h ^= h >> 33;
        h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        h ^ (h >> 33)
    };
    parts.into_iter().fold(mix(0x9e37_79b9_7f4a_7c15 ^ tag as u64), |h, part| mix(h.rotate_left(27) ^ mix(part)))
}

/// An arrow being run: each value as the representation holds it, by its place; a region's are the last turn's.
struct Running<'a, R: Representation> {
    arrow: &'a Arrow,
    values: Vec<Option<Held<R>>>,
}

impl<'a, R: Representation> Running<'a, R> {
    fn get(&self, value: Value) -> Held<R> {
        self.values[value.place()].expect("a value is made before it is read")
    }

    fn number(&self, value: Value) -> R::Number {
        match self.get(value) {
            Held::Number(number) => number,
            Held::Truth(_) => unreachable!("a truth where a number is wanted"),
        }
    }

    fn truth(&self, value: Value) -> R::Truth {
        match self.get(value) {
            Held::Truth(truth) => truth,
            Held::Number(_) => unreachable!("a number where a truth is wanted"),
        }
    }

    /// The operations from `from` to `to` (indices of the line), a repeat among them handed to the representation,
    /// which is lent on to it for as long.
    fn span(&mut self, lent: &dyn Lent<R>, from: usize, to: usize) {
        let arrow = self.arrow;
        let mut representation = lent.lent();
        let mut k = from;
        while k < to {
            if let Op::Slot(repeat, _) = arrow.ops[k] {
                let looped = &arrow.repeats[repeat.0 as usize];
                let state = looped.from.iter().map(|&value| self.get(value)).collect();
                drop(representation);
                let left = R::repeat(lent, looped.bound, state, &mut Turning { running: self, looped, first: true });
                representation = lent.lent();
                let first = arrow.inputs.len() + looped.lefts;
                for (j, held) in left.into_iter().enumerate() {
                    self.values[first + j] = Some(held);
                }
                k = looped.lefts + looped.from.len();
                continue;
            }
            self.one(&mut representation, k);
            k += 1;
        }
    }

    /// The k-th operation of the line, done. The kinds were found when the line was made, so each operand is what
    /// its operation wants.
    fn one(&mut self, representation: &mut R, k: usize) {
        let (n, t) = (|v| self.number(v), |v| self.truth(v));
        let held = match self.arrow.ops[k] {
            Op::Constant(constant) => Held::Number(representation.constant(constant)),
            Op::Arith(op, on) => Held::Number(match on[..] {
                [a] => representation.arith(op, &[n(a)]),
                // A product of one value by itself is a square: the arrow says the value once, and a representation
                // may hold a square nearer than a product (`Representation::square`).
                [a, b] if op == Arith::Mul && a == b => representation.square(&n(a)),
                [a, b] => representation.arith(op, &[n(a), n(b)]),
                [a, b, c] => representation.arith(op, &[n(a), n(b), n(c)]),
                _ => unreachable!("an operation takes one, two or three"),
            }),
            Op::Above(a, b) => Held::Truth(representation.above(&n(a), &n(b))),
            Op::Holds(yes) => Held::Truth(representation.holds(yes)),
            Op::Choose(when, a, b) => match self.get(a) {
                Held::Number(_) => Held::Number(representation.choose(&t(when), &n(a), &n(b))),
                Held::Truth(_) => Held::Truth(representation.either(&t(when), &t(a), &t(b))),
            },
            Op::Slot(..) | Op::Left(..) => unreachable!("a repeat's values are set by its turns"),
        };
        self.values[self.arrow.inputs.len() + k] = Some(held);
    }
}

/// A repeat's turn, as an arrow being run gives it to a representation.
struct Turning<'s, 'a, R: Representation> {
    running: &'s mut Running<'a, R>,
    looped: &'a Looped,
    /// Whether no turn has been taken yet: the first does the whole region.
    first: bool,
}

impl<R: Representation> Turning<'_, '_, R> {
    fn given(&mut self, state: &[Held<R>]) {
        let first = self.running.arrow.inputs.len() + self.looped.slots;
        for (k, &held) in state.iter().enumerate() {
            self.running.values[first + k] = Some(held);
        }
    }
}

impl<R: Representation> Turning<'_, '_, R> {
    /// Some operations of the region, done, or all of it where none are picked out.
    fn done(&mut self, lent: &dyn Lent<R>, some: Option<&[usize]>) {
        match some {
            Some(some) => {
                let mut representation = lent.lent();
                some.iter().for_each(|&k| self.running.one(&mut representation, k));
            }
            None => self.running.span(lent, self.looped.slots + self.looped.from.len(), self.looped.lefts),
        }
    }
}

impl<R: Representation> Turn<R> for Turning<'_, '_, R> {
    fn ended(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> R::Truth {
        self.given(state);
        self.done(lent, self.looped.ends.as_deref());
        self.running.truth(self.looped.end)
    }

    fn taken(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> (R::Truth, Vec<Held<R>>) {
        self.given(state);
        let first = std::mem::take(&mut self.first);
        self.done(lent, self.looped.varying.as_deref().filter(|_| !first));
        (self.running.truth(self.looped.end), self.looped.next.iter().map(|&value| self.running.get(value)).collect())
    }
}

/// A value as a representation holds it: a number, or a truth.
pub enum Held<R: Representation + ?Sized> {
    Number(R::Number),
    Truth(R::Truth),
}

impl<R: Representation + ?Sized> Clone for Held<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Representation + ?Sized> Copy for Held<R> {}

/// A representation lent for a while, to whatever does its operations in turn: an arrow being run, a text being
/// evaluated, a repeat and each of its turns. Each takes it only while it does an operation, and lets it go before it
/// hands on to another, so one representation is passed down through a repeat and back with no one keeping it.
pub trait Lent<R: ?Sized> {
    /// The representation, until what is given is let go.
    fn lent(&self) -> RefMut<'_, R>;
}

/// As a text has it, evaluated among numbers that each hold on to it (`writer::In`).
impl<R> Lent<R> for RefCell<R> {
    fn lent(&self) -> RefMut<'_, R> {
        self.borrow_mut()
    }
}

/// As a run has it, given it for the run.
impl<R: ?Sized> Lent<R> for RefCell<&mut R> {
    fn lent(&self) -> RefMut<'_, R> {
        RefMut::map(self.borrow_mut(), |held| &mut **held)
    }
}

/// A repeat's turn, given to a representation to hold the repeat its way: by an arrow being run, whose turn is its
/// region's operations, or by a text, whose turn is its step said (`lang`'s `repeat`). A turn is lent the
/// representation, and whoever asks one of it has let the representation go.
pub trait Turn<R: Representation + ?Sized> {
    /// Whether a lane given this state has ended: only what the end is made of is done.
    fn ended(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> R::Truth;
    /// The turn taken on this state: whether the lane had ended, and the state after the turn, nothing kept. Of an
    /// arrow's region, a turn after the first does only what a slot goes into; the rest is as the first made it, as
    /// the unrolling makes it once, so a representation is asked of each operation as often as the unrolling asks it.
    fn taken(&mut self, lent: &dyn Lent<R>, state: &[Held<R>]) -> (R::Truth, Vec<Held<R>>);
}

/// What a repeat means: its turn taken `bound` times, and each slot kept, after each turn, where the end held
/// of the state the turn was given (`choose`, or `either` for a truth), so a lane that has ended stays as it was.
pub fn unrolling<R: Representation + ?Sized>(
    lent: &dyn Lent<R>, bound: usize, mut state: Vec<Held<R>>, turn: &mut dyn Turn<R>,
) -> Vec<Held<R>> {
    for _ in 0..bound {
        let (end, next) = turn.taken(lent, &state);
        state = kept(&mut *lent.lent(), &end, &state, next);
    }
    state
}

/// A repeat's keep, said once: the state after a turn, each slot as it was where the end held of the state the turn
/// was given, and as the turn made it where it did not (`choose`, or `either` for a truth). Whatever takes a repeat as
/// its turns one after another keeps by this: the unrolling, lanes that end apart, a text said where no region is
/// written.
pub fn kept<R: Representation + ?Sized>(representation: &mut R, end: &R::Truth, was: &[Held<R>], now: Vec<Held<R>>) -> Vec<Held<R>> {
    was.iter()
        .zip(now)
        .map(|(was, now)| match (was, now) {
            (Held::Number(was), Held::Number(now)) => Held::Number(representation.choose(end, was, &now)),
            (Held::Truth(was), Held::Truth(now)) => Held::Truth(representation.either(end, was, &now)),
            _ => unreachable!("a turn gives the kinds it is given"),
        })
        .collect()
}

/// What a number is held as, and what each operation does to it. An f32, and the chip's arithmetic. A fraction,
/// and exact arithmetic. A cycle, and how long each operation takes. Each is a way of holding an arrow that makes
/// some of it explicit; none is the arrow, and none is first.
///
/// A representation may keep things of its own as it goes (`&mut self`): a count, a bound, what it has written.
pub trait Representation {
    /// What a number is held as. It is copied freely, as a number is.
    type Number: Copy;
    /// What a truth is held as: a yes or a no, of this representation's own kind. A bool at a point; yes, no
    /// or neither over a box; a mask on a chip.
    type Truth: Copy;
    /// A number that was said.
    fn constant(&mut self, value: Fraction) -> Self::Number;
    /// The arithmetic, as a table: each operation (`Arith`) on as many numbers as it takes, what it is here.
    fn arith(&mut self, op: Arith, on: &[Self::Number]) -> Self::Number;
    /// Whether the first is above the second.
    fn above(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Truth;
    /// The first number where the truth holds, else the second.
    fn choose(&mut self, when: &Self::Truth, then: &Self::Number, otherwise: &Self::Number) -> Self::Number;
    /// A truth that was said.
    fn holds(&mut self, yes: bool) -> Self::Truth;
    /// The first truth where the truth holds, else the second: every truth's logic, as `choose` is a number's
    /// choice.
    fn either(&mut self, when: &Self::Truth, then: &Self::Truth, otherwise: &Self::Truth) -> Self::Truth;
    /// The arithmetic by name, for what is written by hand: each is `arith` of its operation.
    fn add(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Number {
        self.arith(Arith::Add, &[*a, *b])
    }
    fn sub(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Number {
        self.arith(Arith::Sub, &[*a, *b])
    }
    fn mul(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Number {
        self.arith(Arith::Mul, &[*a, *b])
    }
    /// A number times itself, where an arrow says so (a product whose two operands are one value): the product,
    /// unless a representation knows more of a square than of a product, as an enclosure does, which forgets that
    /// two numbers are one.
    fn square(&mut self, a: &Self::Number) -> Self::Number {
        self.mul(a, a)
    }
    fn div(&mut self, a: &Self::Number, b: &Self::Number) -> Self::Number {
        self.arith(Arith::Div, &[*a, *b])
    }
    fn sqrt(&mut self, a: &Self::Number) -> Self::Number {
        self.arith(Arith::Sqrt, &[*a])
    }
    fn floor(&mut self, a: &Self::Number) -> Self::Number {
        self.arith(Arith::Floor, &[*a])
    }
    fn fma(&mut self, a: &Self::Number, b: &Self::Number, c: &Self::Number) -> Self::Number {
        self.arith(Arith::Fma, &[*a, *b, *c])
    }
    /// A repeat, from this state, of at most `bound` turns: the state it leaves. Its meaning is `unrolling`, which
    /// this is unless a representation holds a repeat its own way and gives what the unrolling would. The
    /// representation is lent, since each turn is lent it in its turn; whoever has a turn to give hands a repeat here,
    /// an arrow being run and a text alike, so a repeat is held one way wherever it was said.
    fn repeat(lent: &dyn Lent<Self>, bound: usize, state: Vec<Held<Self>>, turn: &mut dyn Turn<Self>) -> Vec<Held<Self>> {
        unrolling(lent, bound, state, turn)
    }
}

#[cfg(test)]
mod tests {
    //! One battery: a repeat is its unrolling however it is held, at every turn a lane can end on. It is the one thing
    //! of an arrow that does not hold by how an arrow is made. The rest does, and is held by no test:
    //!
    //! - an arrow run in a representation is its operations done there, one at a time (`run`), so what is written and
    //!   then run is what is run, a composite run is its parts run in turn, and each lane of `Lanes` is its point alone;
    //! - a value is read only where it is seen: `push` refuses any other, one already made too;
    //! - a repeat's keep is said once (`kept`), so an ended lane stays as it was, and turns past its end change nothing;
    //! - a text's repeat is handed to the representation as an arrow's is (`Representation::repeat`), so what is held
    //!   here of an arrow's turn is held of a text's.

    use super::*;
    use crate::narrow::{ANYWHERE, narrowed};
    use crate::number::Interval;
    use crate::represent::{Exact, Float32, Unkept, by_reference};

    fn said(n: i64) -> Op {
        Op::Constant(Fraction::whole(n))
    }

    /// From x: count up by one, doubling y from 1, until x is above 5; at most `bound` turns. Gives x and y.
    fn counting(bound: usize) -> Arrow {
        let mut a = Arrow::new(vec!["x".into()]);
        let (x, one, two, five) = (a.input(0), a.push(said(1)), a.push(said(2)), a.push(said(5)));
        let (repeat, s) = a.open(&[x, one], bound);
        let end = a.push(Op::Above(s[0], five));
        let next = [a.push(Op::of(Arith::Add, &[s[0], one])), a.push(Op::of(Arith::Mul, &[s[1], two]))];
        for value in a.close(repeat, &next, end) {
            a.output(value);
        }
        a
    }

    /// A repeat within a repeat: for i from x until above 3, add each j from 0 until above i to t, and i to j's own
    /// count, each counting at most `bound`. Gives i and t.
    fn nested(bound: usize) -> Arrow {
        let mut a = Arrow::new(vec!["x".into()]);
        let (x, zero, one, three) = (a.input(0), a.push(said(0)), a.push(said(1)), a.push(said(3)));
        let (outer, s) = a.open(&[x, zero], bound);
        let end = a.push(Op::Above(s[0], three));
        let (inner, u) = a.open(&[zero, s[1]], bound);
        let stop = a.push(Op::Above(u[0], s[0]));
        let next = [a.push(Op::of(Arith::Add, &[u[0], one])), a.push(Op::of(Arith::Add, &[u[1], u[0]]))];
        let left = a.close(inner, &next, stop);
        let next = [a.push(Op::of(Arith::Add, &[s[0], one])), left[1]];
        for value in a.close(outer, &next, end) {
            a.output(value);
        }
        a
    }

    /// As `counting`, with a truth among the state, turned over each turn, and a third number: the floor of a choice
    /// whose other arm is a root, no number where x is below nothing. Gives x times y plus the third, rounded once;
    /// and y, or the third less y where the truth holds at the end.
    fn flagged(bound: usize) -> Arrow {
        let mut a = Arrow::new(vec!["x".into()]);
        let (x, one, two, five) = (a.input(0), a.push(said(1)), a.push(said(2)), a.push(said(5)));
        let no = a.push(Op::Holds(false));
        let (repeat, s) = a.open(&[x, one, one, no], bound);
        let end = a.push(Op::Above(s[0], five));
        let root = a.push(Op::of(Arith::Sqrt, &[s[0]]));
        let low = a.push(Op::Above(one, s[0]));
        let either = a.push(Op::Choose(low, s[1], root));
        let floor = a.push(Op::of(Arith::Floor, &[either]));
        let yes = a.push(Op::Holds(true));
        let turned = a.push(Op::Choose(s[3], no, yes));
        let next = [a.push(Op::of(Arith::Add, &[s[0], one])), a.push(Op::of(Arith::Mul, &[s[1], two])), floor, turned];
        let left = a.close(repeat, &next, end);
        let fused = a.push(Op::of(Arith::Fma, &[left[0], left[1], left[2]]));
        let less = a.push(Op::of(Arith::Sub, &[left[2], left[1]]));
        let chosen = a.push(Op::Choose(left[3], less, left[1]));
        a.output(fused);
        a.output(chosen);
        a
    }

    fn bits(numbers: &[f32]) -> Vec<u32> {
        numbers.iter().map(|x| x.to_bits()).collect()
    }

    /// A repeat means its unrolling, and each representation that holds one its own way answers to it: the reference,
    /// which stops a lane at its end; lanes, which go on until every lane has ended; the writer, which writes a region;
    /// `Narrowed`, which leaves a repeat from a state of which nothing is known; an arrow widened, one repeat of every
    /// copy's state; and the turn itself, which after its first does only what a slot goes into (here under `Exact`,
    /// which takes the unrolling as it is).
    /// All that such a holding can get wrong is the turn a lane ends on, so every one is tried: a count from 6 − k
    /// ends on turn k, for each k from none to past the bound, the lanes of a batch ending turns apart; and what is no
    /// number, which never ends, with the infinities.
    #[test]
    fn a_repeat_is_its_unrolling_however_it_is_held() {
        for (made, make) in [("counting", counting as fn(usize) -> Arrow), ("nested", nested), ("flagged", flagged)] {
            for bound in [0, 1, 4, 9] {
                let arrow = make(bound);
                let unrolled = arrow.unrolled();
                assert!(arrow.loops() && !unrolled.loops());
                let ending = (0..=bound + 2).map(|k| 6.0 - k as f32);
                let starts: Vec<f32> = ending.chain([0.5, -0.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY]).collect();
                let meant: Vec<Vec<u32>> = starts.iter().map(|&x| bits(&unrolled.run(&mut Float32, &[x]))).collect();
                let points: Vec<Vec<f32>> = starts.iter().map(|&x| vec![x]).collect();
                let in_lanes = by_reference(&arrow, &points);
                let left = [false, true].map(|folding| narrowed(&arrow, &[ANYWHERE], folding));
                // The writer writes it back as it was, line for line: its region is the arrow's own.
                let mut writer = crate::writer::Writer::new(&["x"]);
                let given = [writer.input(0)];
                let gave = arrow.run(&mut writer, &given);
                assert_eq!(writer.finish(&gave).to_string(), arrow.to_string(), "{made} of {bound}: written back");
                for (k, &x) in starts.iter().enumerate() {
                    let held = |how: &str, gave: &[f32]| assert_eq!(bits(gave), meant[k], "{made} of {bound} from {x}: {how}");
                    held("the reference", &arrow.run(&mut Float32, &[x]));
                    held("in lanes", &in_lanes[k]);
                    held("narrowed", &left[0].run(&mut Float32, &[x]));
                    held("narrowed and folded", &left[1].run(&mut Float32, &[x]));
                    let exact = [Fraction::of_f32(x).ok_or(Unkept::TooLarge)];
                    let [a, b] = [&arrow, &unrolled].map(|arrow| arrow.run(&mut Exact { as_given: false }, &exact));
                    assert_eq!(a, b, "{made} of {bound} from {x}: exactly");
                }
                assert!(bound == 0 || left.iter().all(Arrow::loops), "{made} of {bound}: what is left of a repeat is a repeat");
                // Side by side, three copies that end turns apart; a repeat within another is not widened.
                let Some(wide) = arrow.widened(3) else {
                    assert_eq!(made, "nested");
                    continue;
                };
                for first in 0..starts.len() {
                    let three: Vec<usize> = (0..3).map(|c| (first + 2 * c) % starts.len()).collect();
                    let gave = wide.run(&mut Float32, &three.iter().map(|&k| starts[k]).collect::<Vec<_>>());
                    for (copy, &k) in three.iter().enumerate() {
                        assert_eq!(bits(&gave[2 * copy..2 * copy + 2]), meant[k], "{made} of {bound}: copy {copy} from {}", starts[k]);
                    }
                }
            }
        }
        // What it means, said once in numbers: six doublings from −3, and 0 + 1 + 3 + 6; and a turn short is short.
        assert_eq!(counting(9).run(&mut Float32, &[-3.0]), [6.0, 512.0]);
        assert_eq!(nested(7).run(&mut Float32, &[0.0]), [4.0, 10.0]);
        assert_ne!(nested(6).run(&mut Float32, &[-3.0]), nested(7).run(&mut Float32, &[-3.0]));
        // An end known to hold at the start leaves no repeat: every turn keeps what it is given.
        let above = Interval::around(Fraction::whole(6)).hull(Interval::around(Fraction::whole(9)));
        let at_once = narrowed(&counting(12), &[above], true);
        assert!(!at_once.loops() && at_once.run(&mut Float32, &[7.0]) == [7.0, 1.0], "{at_once}");
    }
}

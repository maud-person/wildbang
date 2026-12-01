//! An arrow, said in WGSL: a `let` for each value, named by its place, `v12`; a repeat a `for` loop, its state in
//! `var`s, its end tested at the top of a turn, where a lane that has ended breaks out alone. A value wanted only
//! under a truth made before it (`choose` wants its second only where its truth holds, its third only where it does
//! not) is made inside an `if` on that truth, so a lane runs only the arm it chooses; a value read outside its block
//! is a `var`. What each lane computes of what it chooses is the same, so no bit moves.
//!
//! This is one lowering, written once, for whatever on the card wants an arrow: a kernel over runs of points,
//! and a window's picture. What an input is, and where the values given go, is the caller's to say.
//!
//! A number that was said is written as its f32's bits, a constant of the shader; but nothing, one, and a number
//! that is not finite are joined to a zero the card reads from memory and cannot know is zero, so no operation is
//! said away by its identity (0 - x as -x is another zero's sign) and every operation is the card's own
//! arithmetic, which is what is held to the reference. (WGSL also refuses, at compile time, a constant that is not
//! finite; this keeps it from ever being asked.) What is all said is folded before the card sees it (`narrow::folded`).
//!
//! Every product goes through the same zero. The card's driver fuses a product with a sum that follows it into one
//! rounding unless kept from it: found by `--rules` on this machine, 2026-11-21, where `(+ (* a b) c)` came back as
//! `(fma a b c)` does. WGSL has no word to forbid it, so the product is passed through what the driver cannot see
//! into, and a product and a sum stay the two roundings they were said as. `fma` is said where one is meant.

use crate::arrow::{Arith, Arrow, Kind, Literal, Op, Repeat, Value};

/// An arrow as WGSL: the lines that make its values, and the name of each value it gives.
pub struct Said {
    pub lines: String,
    pub outputs: Vec<String>,
    /// How many statements the lines are.
    pub statements: usize,
}

/// Whether a number may be a constant of the shader: finite, and not one an operation can be said away by.
fn literal(x: f32) -> bool {
    x.is_finite() && x != 0.0 && x.abs() != 1.0
}

/// The name a value is given.
pub fn name(value: Value) -> String {
    format!("v{value}")
}

/// An arrow's lines. `input` says each input as an f32 expression, by its place; `zero` is a u32 expression the
/// card reads and which is zero. A repeat is said as a loop; what is wanted only under a truth, inside an `if`.
pub fn said(arrow: &Arrow, input: impl Fn(usize) -> String, zero: &str) -> Said {
    said_branching(arrow, input, zero, BRANCH)
}

/// The fewest operations a block holds to be said inside an `if`, where no knob says another. Measured on the 3080
/// (2026-11-26, a million points a picture, the least of nine), against how each of eight walks ran before a choice
/// by a number was a tree, with every block opened: a hall of six rooms, the crate through a door and round a ring,
/// the two Wells, a ball under a floor by chord, the ball in a 3-torus, two rooms in a ring. At 8 every one of the
/// eight runs faster, by 5 to 38 in a hundred; at 16 the two Wells, which march, run 4 and 5 slower than they did; at
/// 1, every block opened, each is faster by less.
pub const BRANCH: usize = 8;

/// As `said`, by a knob (`device::Tuning`): a value wanted only under a truth is made inside an `if` on it, where the
/// block so opened holds at least `branch` operations; a smaller one is not opened, and what it held is made where
/// the line makes it, as every value is where `branch` is nothing. A choice by a number of the run is a tree of
/// chooses (the book, chapter 1), and its small blocks, a few chooses each, cost a card more to branch on than to do.
pub fn said_branching(arrow: &Arrow, input: impl Fn(usize) -> String, zero: &str, branch: usize) -> Said {
    let wanted = arrow.wanted();
    let guards = match branch {
        0 => vec![Some(Vec::new()); wanted.len()],
        _ => arrow.guards(&wanted),
    };
    let mut writing = Writing { arrow, wanted, guards, zero, least: branch, lines: String::new(), statements: 0 };
    for k in 0..arrow.inputs().len() {
        let value = arrow.input(k);
        if writing.wanted[value.place()] {
            writing.lines += &format!("    let {}: f32 = {};\n", name(value), input(k));
            writing.statements += 1;
        }
    }
    let ops: Vec<(Value, Op)> = arrow.ops().collect();
    let plan = writing.plan(&ops, 0..ops.len(), &[]);
    let vars = writing.vars(&ops, &plan);
    for &value in &vars {
        writing.lines += &format!("    var {}: {};\n", name(value), writing.kind(value));
        writing.statements += 1;
    }
    writing.render(&ops, &plan, 1, &vars);
    Said { lines: writing.lines, outputs: arrow.outputs().iter().map(|&value| name(value)).collect(), statements: writing.statements }
}

/// What is said, in order: a block opened under a truth (or its not), one closed, an operation's line, a repeat's
/// loop and what is said inside it, and a turn's end.
enum Event {
    Open(Literal),
    Close,
    Line(usize),
    Loop(Repeat, Vec<Event>),
    Break(Value),
}

/// An arrow being said: what of it is wanted and under what, and the lines so far.
struct Writing<'a> {
    arrow: &'a Arrow,
    wanted: Vec<bool>,
    guards: Vec<Option<Vec<Literal>>>,
    zero: &'a str,
    /// The fewest operations a block holds to be opened.
    least: usize,
    lines: String,
    statements: usize,
}

impl Writing<'_> {
    fn kind(&self, value: Value) -> &'static str {
        match self.arrow.kind(value) {
            Kind::Number => "f32",
            Kind::Truth => "bool",
        }
    }

    /// What is said of the operations from `range` (indices of the line), those in `skip` left out, in the line's
    /// order: a value wanted only under truths made before it inside blocks opened under them, a block opened as late
    /// and closed as early as the line asks; a repeat as a loop, no block open across it. In the line's order, not
    /// truths first (`Arrow::truths_first`, as the 5800 jumps): said so, the card opened many more blocks and ran the
    /// gallery up to six times slower (2026-11-23, every walk by leap and chord, none faster), a thread's `if`
    /// dividing its warp where the 5800 jumps only where all eight lanes agree, and a value read past its block a `var`.
    fn plan(&self, ops: &[(Value, Op)], range: std::ops::Range<usize>, skip: &[usize]) -> Vec<Event> {
        let (mut events, mut open): (Vec<Event>, Vec<Literal>) = (Vec::new(), Vec::new());
        let mut k = range.start;
        while k < range.end {
            let (value, op) = ops[k];
            if let Op::Slot(repeat, _) = op {
                let looping = self.arrow.looping(repeat);
                k = looping.region.end + looping.lefts.len();
                if !looping.lefts.iter().any(|left| self.wanted[left.place()]) {
                    continue;
                }
                events.extend(open.drain(..).map(|_| Event::Close));
                // At the top of a turn what the end is made of, and a break where it holds, so a lane that has
                // ended leaves at once and alone; then the rest of the turn.
                let ends: Vec<usize> = looping.ends.map(<[usize]>::to_vec).unwrap_or_default();
                let mut body: Vec<Event> = ends.iter().map(|&k| Event::Line(k)).collect();
                if looping.ends.is_some() {
                    body.push(Event::Break(looping.end));
                }
                body.extend(self.plan(ops, looping.region.clone(), &ends));
                if looping.ends.is_none() {
                    body.push(Event::Break(looping.end));
                }
                events.push(Event::Loop(repeat, body));
                continue;
            }
            if self.wanted[value.place()] && !skip.contains(&k) {
                let guard: Vec<Literal> =
                    self.guards[value.place()].iter().flatten().copied().take_while(|(truth, _)| truth.place() < value.place()).collect();
                let common = open.iter().zip(&guard).take_while(|(a, b)| a == b).count();
                events.extend((common..open.len()).map(|_| Event::Close));
                open.truncate(common);
                for &literal in &guard[common..] {
                    events.push(Event::Open(literal));
                    open.push(literal);
                }
                events.push(Event::Line(k));
            }
            k += 1;
        }
        events.extend(open.iter().map(|_| Event::Close));
        self.without_small_blocks(events)
    }

    /// The plan without its small blocks: one that holds fewer than `least` operations, those of the blocks inside it
    /// among them, is neither opened nor closed, and what it held is said where it stood. What is wanted only under a
    /// truth is then made whether the truth holds or not, which changes nothing it is chosen for.
    fn without_small_blocks(&self, events: Vec<Event>) -> Vec<Event> {
        let mut dropped = vec![false; events.len()];
        let mut open: Vec<(usize, usize)> = Vec::new();
        for (at, event) in events.iter().enumerate() {
            match event {
                Event::Open(_) => open.push((at, 0)),
                Event::Line(_) => open.iter_mut().for_each(|(_, held)| *held += 1),
                Event::Close => {
                    let (opened, held) = open.pop().expect("a block is opened before it is closed");
                    if held < self.least {
                        (dropped[opened], dropped[at]) = (true, true);
                    }
                }
                Event::Loop(..) | Event::Break(_) => {}
            }
        }
        events.into_iter().zip(dropped).filter(|(_, dropped)| !dropped).map(|(event, _)| event).collect()
    }

    /// The values read outside the block they are made in, or one inside it: these are `var`s, said at the top and
    /// set where they are made; the rest are `let`s. Blocks are nested as said, a loop's turn inside where it is.
    fn vars(&self, ops: &[(Value, Op)], plan: &[Event]) -> Vec<Value> {
        let mut parent: Vec<usize> = vec![0];
        let mut made: std::collections::HashMap<Value, usize> = std::collections::HashMap::new();
        let mut uses: Vec<(Value, usize)> = self.arrow.outputs().iter().map(|&o| (o, 0)).collect();
        self.walk(ops, plan, 0, &mut parent, &mut made, &mut uses);
        let sees = |from: usize, of: usize| {
            let mut at = from;
            loop {
                if at == of {
                    return true;
                }
                if at == 0 {
                    return false;
                }
                at = parent[at];
            }
        };
        let mut vars: Vec<Value> = uses.iter().filter(|(v, at)| made.get(v).is_some_and(|&in_| !sees(*at, in_))).map(|&(v, _)| v).collect();
        vars.sort_by_key(|v| v.place());
        vars.dedup();
        vars
    }

    fn walk(
        &self, ops: &[(Value, Op)], plan: &[Event], at: usize, parent: &mut Vec<usize>, made: &mut std::collections::HashMap<Value, usize>,
        uses: &mut Vec<(Value, usize)>,
    ) {
        let mut stack = vec![at];
        for event in plan {
            let here = *stack.last().expect("a block");
            match event {
                Event::Open((truth, _)) => {
                    uses.push((*truth, here));
                    parent.push(here);
                    stack.push(parent.len() - 1);
                }
                Event::Close => {
                    stack.pop();
                }
                Event::Line(k) => {
                    let (value, op) = ops[*k];
                    made.insert(value, here);
                    uses.extend(op.operands().into_iter().map(|v| (v, here)));
                }
                Event::Break(end) => uses.push((*end, here)),
                Event::Loop(repeat, body) => {
                    let looping = self.arrow.looping(*repeat);
                    uses.extend(looping.from.iter().map(|&v| (v, here)));
                    parent.push(here);
                    let turn = parent.len() - 1;
                    made.extend(looping.slots.iter().map(|&v| (v, turn)));
                    self.walk(ops, body, turn, parent, made, uses);
                    uses.extend(looping.next.iter().map(|&v| (v, turn)));
                    made.extend(looping.lefts.iter().map(|&v| (v, here)));
                }
            }
        }
    }

    /// The plan said, at a depth: a `var` set, a `let` made, a block opened and closed, a loop.
    fn render(&mut self, ops: &[(Value, Op)], plan: &[Event], depth: usize, vars: &[Value]) {
        let mut depth = depth;
        for event in plan {
            let at = "    ".repeat(depth);
            match event {
                Event::Open((truth, yes)) => {
                    self.lines += &format!("{at}if ({}{}) {{\n", if *yes { "" } else { "!" }, name(*truth));
                    self.statements += 1;
                    depth += 1;
                }
                Event::Close => {
                    depth -= 1;
                    self.lines += &format!("{}}}\n", "    ".repeat(depth));
                }
                Event::Line(k) => {
                    let (value, op) = ops[*k];
                    let made = self.expr(op);
                    self.lines += &match vars.contains(&value) {
                        true => format!("{at}{} = {made};\n", name(value)),
                        false => format!("{at}let {}: {} = {made};\n", name(value), self.kind(value)),
                    };
                    self.statements += 1;
                }
                Event::Break(end) => {
                    self.lines += &format!("{at}if ({}) {{ break; }}\n", name(*end));
                    self.statements += 1;
                }
                Event::Loop(repeat, body) => {
                    let looping = self.arrow.looping(*repeat);
                    let (r, inside) = (repeat.place(), "    ".repeat(depth + 1));
                    for (j, &from) in looping.from.iter().enumerate() {
                        self.lines += &format!("{at}var s{r}_{j}: {} = {};\n", self.kind(from), name(from));
                    }
                    self.lines += &format!("{at}for (var turn{r} = 0u; turn{r} < {}u; turn{r}++) {{\n", looping.bound);
                    for (j, &slot) in looping.slots.iter().enumerate() {
                        if self.wanted[slot.place()] {
                            self.lines += &format!("{inside}let {}: {} = s{r}_{j};\n", name(slot), self.kind(slot));
                        }
                    }
                    self.render(ops, body, depth + 1, vars);
                    for (j, &next) in looping.next.iter().enumerate() {
                        self.lines += &format!("{inside}s{r}_{j} = {};\n", name(next));
                    }
                    self.lines += &format!("{at}}}\n");
                    self.statements += 2 + looping.from.len() + looping.next.len();
                    for (j, &left) in looping.lefts.iter().enumerate() {
                        if self.wanted[left.place()] {
                            self.lines += &format!("{at}let {}: {} = s{r}_{j};\n", name(left), self.kind(left));
                            self.statements += 1;
                        }
                    }
                }
            }
        }
    }

    /// What one operation makes, as an expression.
    fn expr(&self, op: Op) -> String {
        let (n, zero) = (|v: Value| name(v), self.zero);
        match op {
            Op::Slot(..) | Op::Left(..) => unreachable!("a repeat's values are said by its loop"),
            // A number is its bits as a constant of the shader, so the driver need not make it at every use: what is
            // all said was folded before (`narrow::folded`), and a product is kept from fusing by its own zero, below. But a
            // number an operation can be said away by is joined to the zero the card reads, so the driver cannot:
            // nothing (0 - x as -x is another zero's sign) and one (x * 1 as x keeps a NaN another NaN could not);
            // and one that is not finite, which WGSL would refuse as a constant.
            Op::Constant(number) if literal(number.to_f32()) => format!("bitcast<f32>({:#010x}u)", number.to_f32().to_bits()),
            Op::Constant(number) => {
                format!("bitcast<f32>({:#010x}u | {zero})", number.to_f32().to_bits())
            }
            Op::Arith(op, on) => match (op, &on[..]) {
                (Arith::Add, &[a, b]) => format!("{} + {}", n(a), n(b)),
                (Arith::Sub, &[a, b]) => format!("{} - {}", n(a), n(b)),
                // Through the zero too, so the driver cannot fuse the product with a sum after it (as it does, on
                // this card, unless kept from it): a product and a sum are two roundings, as they were said.
                (Arith::Mul, &[a, b]) => format!("bitcast<f32>(bitcast<u32>({} * {}) | {zero})", n(a), n(b)),
                // The card divides by a reciprocal, which past 2¹²⁶ is a subnormal and taken as nothing: there,
                // both are first scaled by a quarter, which is exact, and the quotient is the same.
                (Arith::Div, &[a, b]) => {
                    let quarter = format!("bitcast<f32>(0x3e800000u | {zero})");
                    format!(
                        "select({a} / {b}, ({a} * {quarter}) / ({b} * {quarter}), abs({b}) > bitcast<f32>(0x7e800000u | {zero}))",
                        a = n(a),
                        b = n(b)
                    )
                }
                (Arith::Sqrt, &[a]) => format!("sqrt({})", n(a)),
                (Arith::Floor, &[a]) => format!("floor({})", n(a)),
                (Arith::Fma, &[a, b, c]) => format!("fma({}, {}, {})", n(a), n(b), n(c)),
                _ => unreachable!("an operation is given as many as it takes"),
            },
            Op::Above(a, b) => format!("{} > {}", n(a), n(b)),
            Op::Holds(yes) => format!("{yes}"),
            // `select` takes what is not chosen first.
            Op::Choose(when, a, b) => format!("select({}, {}, {})", n(b), n(a), n(when)),
        }
    }
}

//! Affordances, and a solver that searches through them.
//!
//! An affordance is an offer with a promise. Here it is a rule, and a rule is data: two expressions, read from
//! `BAG/solve.bang` by the same parser as any program. An expression of the first shape may be rewritten to the
//! second. Its type is not declared: it is its first side, which one matcher fits against an expression.
//!
//! The solver searches. A rewrite that saves nothing may open the way to one that does, so it does not take the
//! first that helps: it goes from form to form, each one rewrite from the last, the cheapest first, and keeps
//! the best it has met. It has fuel, so it ends. What a form costs is not read off its text: the form is lowered
//! to an arrow, where a value two things want is made once, and counted there.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use crate::arrow::Arrow;
use crate::expr::{Expr, Program, parse};
use crate::lang;
use crate::narrow;
use crate::represent::Ready;

/// The rules, as they are written.
const RULES: &str = include_str!("../BAG/solve.bang");

/// An affordance: an expression of the shape `from` may be rewritten to `to`.
pub struct Rule {
    pub name: String,
    pub from: Expr,
    pub to: Expr,
    /// Whether what it gives back has the same bits. A rewrite may round differently and still be no further
    /// from the true value: fusing rounds once where there were two roundings. `--rules` holds a rule to this.
    pub same_bits: bool,
}

/// The rules of `BAG/solve.bang`.
pub fn rules() -> Result<Vec<Rule>, String> {
    let program = parse(RULES).map_err(|e| format!("BAG/solve.bang, {e}"))?;
    rules_of(&program).map_err(|e| format!("BAG/solve.bang: {e}"))
}

/// The rules a program states: each of its expressions must be one.
pub fn rules_of(program: &Program) -> Result<Vec<Rule>, String> {
    program.forms.iter().map(rule).collect()
}

/// The holes of a shape, in the order they are first met: every name but those that are applied.
fn holes(shape: &Expr, found: &mut Vec<String>) {
    match shape {
        Expr::Symbol(hole) if !found.contains(hole) => found.push(hole.clone()),
        Expr::List(items) => {
            let applied = matches!(items.first(), Some(Expr::Symbol(_))) as usize;
            for item in items.iter().skip(applied) {
                holes(item, found);
            }
        }
        _ => {}
    }
}

impl Rule {
    /// The rule's holes, in the order its first side meets them.
    pub fn holes(&self) -> Vec<String> {
        let mut found = Vec::new();
        holes(&self.from, &mut found);
        found
    }

    /// The rule as what it says: two arrows from the same inputs, its holes, which it holds to be equal.
    pub fn arrows(&self) -> Result<(Arrow, Arrow), String> {
        let holes = self.holes();
        Ok((lang::over(&holes, &self.from)?, lang::over(&holes, &self.to)?))
    }
}

/// `(rule name from to)` or `(rule name from to bits-may-differ)`, read as a rule.
fn rule(form: &Expr) -> Result<Rule, String> {
    let wrong = || format!("`{form}` is not (rule name from to) or (rule name from to bits-may-differ)");
    let Expr::List(items) = form else {
        return Err(wrong());
    };
    let (name, from, to, same_bits) = match items.as_slice() {
        [Expr::Symbol(rule), Expr::Symbol(name), from, to] if rule == "rule" => (name, from, to, true),
        [Expr::Symbol(rule), Expr::Symbol(name), from, to, Expr::Symbol(bits)] if rule == "rule" && bits == "bits-may-differ" => {
            (name, from, to, false)
        }
        _ => return Err(wrong()),
    };
    Ok(Rule { name: name.clone(), from: from.clone(), to: to.clone(), same_bits })
}

/// Fit a shape against an expression, adding what each hole is fitted by. In a shape, the name a list applies
/// stands for itself, a number for itself, and any other name is a hole. A hole met again must be fitted by
/// the same expression.
fn fit(shape: &Expr, expr: &Expr, holes: &mut Vec<(String, Expr)>) -> bool {
    match (shape, expr) {
        (Expr::Symbol(hole), _) => match holes.iter().find(|(name, _)| name == hole) {
            Some((_, fitted)) => fitted == expr,
            None => {
                holes.push((hole.clone(), expr.clone()));
                true
            }
        },
        (Expr::Number(a), Expr::Number(b)) => a == b,
        (Expr::List(shapes), Expr::List(items)) => {
            shapes.len() == items.len()
                && shapes.first() == items.first()
                && shapes.iter().zip(items).skip(1).all(|(shape, item)| fit(shape, item, holes))
        }
        _ => false,
    }
}

/// A shape with its holes filled.
fn fill(shape: &Expr, holes: &[(String, Expr)]) -> Expr {
    match shape {
        Expr::Symbol(hole) => holes.iter().find(|(name, _)| name == hole).map_or_else(|| shape.clone(), |(_, fitted)| fitted.clone()),
        Expr::List(items) => Expr::List(items.iter().map(|item| fill(item, holes)).collect()),
        number => number.clone(),
    }
}

/// What the solver is to make less of.
#[derive(Clone, Copy)]
pub enum Goal {
    /// How many operations the arrow does.
    Instructions,
    /// How long its longest chain is, by a chip's latencies.
    Cycles(Ready),
}

/// What a form costs: what the goal counts, and then the count of operations, so that of two forms as good by
/// the goal the smaller is the better.
type Cost = (usize, usize);

/// The cost of some expressions over some inputs, counted on the arrow they lower to as a chip would be given
/// it: folded, so that an operation on numbers that were all said costs nothing, being done before the run.
fn cost(inputs: &[String], forms: &[Expr], goal: Goal) -> Result<Cost, String> {
    let said = lang::over_all(inputs, forms)?;
    let arrow = narrow::folded(&said);
    let operations = arrow.operations();
    Ok(match goal {
        Goal::Instructions => (operations, operations),
        Goal::Cycles(mut ready) => {
            let starts = vec![0; inputs.len()];
            let cycles = arrow.run(&mut ready, &starts).into_iter().max().unwrap_or(0);
            (cycles as usize, operations)
        }
    })
}

/// One rewrite: the rule, and the piece it was fitted to before and after.
#[derive(Clone)]
struct Rewrite {
    name: String,
    before: Expr,
    after: Expr,
}

/// Every form that is one rewrite from an expression: each rule, fitted at the expression itself and at every
/// expression inside it. Each comes with the rewrite that made it.
fn rewrites(expr: &Expr, rules: &[Rule], same_bits: bool) -> Vec<(Expr, Rewrite)> {
    let mut found = Vec::new();
    for rule in rules.iter().filter(|rule| rule.same_bits || !same_bits) {
        let mut holes = Vec::new();
        if fit(&rule.from, expr, &mut holes) {
            let after = fill(&rule.to, &holes);
            let rewrite = Rewrite { name: rule.name.clone(), before: expr.clone(), after: after.clone() };
            found.push((after, rewrite));
        }
    }
    if let Expr::List(items) = expr {
        for (at, item) in items.iter().enumerate().skip(1) {
            for (rewritten, rewrite) in rewrites(item, rules, same_bits) {
                let mut items = items.clone();
                items[at] = rewritten;
                found.push((Expr::List(items), rewrite));
            }
        }
    }
    found
}

/// A form the search has met: its expressions, what they cost, and how it was reached.
struct Met {
    forms: Vec<Expr>,
    cost: Cost,
    /// The form it is one rewrite from, and the rewrite. `None` for the form the search began at.
    from: Option<(usize, Rewrite)>,
}

/// What a search found.
pub struct Found {
    /// The best form met.
    pub forms: Vec<Expr>,
    /// What the search did, in lines.
    pub told: String,
}

/// How many forms the search looks out from before it stops.
const FUEL: usize = 400;

/// Search the forms equal to an arrow under the rules for the one that costs least by a goal.
///
/// The arrow is written back as expressions, since the rules are fitted to expressions. Each form met is one
/// rewrite of one piece of a form met before. The search always looks out next from the cheapest form it has
/// not looked out from, so a rewrite that saves nothing is still followed, after those that save something.
pub fn search(arrow: &Arrow, rules: &[Rule], goal: Goal, same_bits: bool) -> Result<Found, String> {
    let inputs = arrow.inputs().to_vec();
    let start = arrow.written();
    let key = |forms: &[Expr]| forms.iter().map(Expr::to_string).collect::<Vec<_>>().join(" ");
    let mut met = vec![Met { cost: cost(&inputs, &start, goal)?, forms: start, from: None }];
    let mut seen: HashSet<String> = HashSet::from([key(&met[0].forms)]);
    // The forms not yet looked out from: the cheapest first, and of those as cheap, the one met first.
    let mut ahead = BinaryHeap::from([Reverse((met[0].cost, 0))]);
    let mut looked = 0;
    // Nothing costs less than nothing: once a form does, there is no more to find.
    let mut nothing = met[0].cost.0 == 0;
    while let Some(Reverse((_, at))) = ahead.pop() {
        if nothing {
            break;
        }
        if looked == FUEL {
            ahead.push(Reverse((met[at].cost, at)));
            break;
        }
        looked += 1;
        for which in 0..met[at].forms.len() {
            for (rewritten, rewrite) in rewrites(&met[at].forms[which], rules, same_bits) {
                let mut forms = met[at].forms.clone();
                forms[which] = rewritten;
                if !seen.insert(key(&forms)) {
                    continue;
                }
                let cost = cost(&inputs, &forms, goal)?;
                nothing |= cost.0 == 0;
                ahead.push(Reverse((cost, met.len())));
                met.push(Met { forms, cost, from: Some((at, rewrite)) });
            }
        }
    }
    let best = (0..met.len()).min_by_key(|&at| (met[at].cost, at)).unwrap_or(0);

    // The way to the best form, from the start.
    let mut way = Vec::new();
    let mut at = best;
    while let Some((before, rewrite)) = &met[at].from {
        way.push((rewrite, met[at].cost));
        at = *before;
    }
    way.reverse();
    let (what, other) = match goal {
        Goal::Instructions => ("instructions", None),
        Goal::Cycles(_) => ("cycles", Some("instructions")),
    };
    let said = |cost: Cost| match other {
        Some(other) => format!("{} {what}, {} {other}", cost.0, cost.1),
        None => format!("{} {what}", cost.0),
    };
    let fuel = match (nothing, ahead.is_empty()) {
        (true, _) => "it stopped there, nothing being less than nothing".to_string(),
        (_, true) => "every form the rules reach".to_string(),
        _ => format!("the fuel ran out with {} forms not looked out from", ahead.len()),
    };
    let mut told =
        format!("minimize {what}: {} to {}, in {} steps. {} forms met; {fuel}\n", met[0].cost.0, met[best].cost.0, way.len(), met.len());
    for (rewrite, cost) in way {
        told += &format!("  {}: {} to {}\n    which leaves {}\n", rewrite.name, rewrite.before, rewrite.after, said(cost));
    }
    Ok(Found { forms: met.swap_remove(best).forms, told: told + "\n" })
}

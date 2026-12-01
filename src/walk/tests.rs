//! The walk's tests: what a ray does is held to something that is not the stepper, and siblings to one another.
//!
//! - **To the exact region.** A leap ends on its room's edge, and a door is open to its patch's edge: each asked of
//!   the room's own polynomials at the very f32s a ray came to, exactly. No picture shows either.
//! - **Siblings.** Where a chord lands is where a leap does, by the formula and by the ladder alone; and the
//!   language's polynomials are the engine's, at every atom of the gallery.
//! - **Refusals.** A weave said wrongly, and what a walk cannot say, are refused in words.
//!
//! What follows from how a walk is made is held by no test: its ray and the walk whole are each one text
//! (`BAG/walk.bang`'s `rayed` and `walked`), of the three texts its three arrows are written from, and nothing of a
//! walk is composed in Rust; its repeat is an arrow's (`arrow.rs`'s battery); a weave's
//! folds are flattened where they are read, so weaving is associative; a room's sentence is said once
//! (`BAG/geometry.bang`) and asked three ways; a cover drops a box only where it is proved clear, so a danger is
//! covered and a singular point proved by the enclosures being sound; and how far a hair is enough is the greatest
//! power of two where Erring's bound is under a hair, by its saying (`BAG/steppers.bang`).

use std::cell::RefCell;

use super::*;
use crate::represent::Float32;

fn eye<'r, R: Representation>(r: &'r RefCell<R>) -> Eye<In<'r, R>> {
    let f = |a, b| In::said(r, Fraction::new(a, b).unwrap());
    Eye {
        at: [f(1, 5), f(-1, 7), f(1, 9)],
        room: In::whole(r, 0),
        right: [f(1, 2), f(0, 1), f(0, 1)],
        up: [f(0, 1), f(1, 2), f(0, 1)],
        forward: [f(0, 1), f(0, 1), f(1, 1)],
    }
}

fn space(text: &str) -> Space {
    let said = format!("maze a room\nroom r: {text}\neye in r at (1/5, −1/7, 1/9) facing (0, 0, 1)");
    Space::of(&crate::maze::Maze::parse(&said).unwrap())
}

const ROOMS: &[&str] =
    &["x² + y² + z² ≤ 4", "−1 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1", "x² + y² − z² ≤ 1", "z ≤ x² − y² + 2", "4(x² + y² + z²) + 16xyz ≤ 1"];

/// Rooms said with `or`: two balls that overlap, three in a row, two boxes that share a face (so a ray leaves the one
/// exactly where it enters the other), and a ball with a slab through it.
const UNIONS: &[&str] = &[
    "(x + 3/4)² + y² + z² ≤ 1 or (x − 3/4)² + y² + z² ≤ 1",
    "(x + 3/2)² + y² + z² ≤ 1 or x² + y² + z² ≤ 1 or (x − 3/2)² + y² + z² ≤ 1",
    "−1 ≤ x ≤ 0, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1 or 0 ≤ x ≤ 1, −1 ≤ y ≤ 1, −1 ≤ z ≤ 1",
    "x² + y² + z² ≤ 1 or −2 ≤ x ≤ 2, −2 ≤ y ≤ 2, −1/4 ≤ z ≤ 1/4",
];

/// The points of a small picture.
fn points() -> Vec<[f32; 2]> {
    (0..13).flat_map(|i| (0..13).map(move |j| [(i as f32 + 0.5) / 13.0, (j as f32 + 0.5) / 13.0])).collect()
}

/// Where a chord lands is where a leap does, the same surface at the same point, to a few f32s; and so does a leap by
/// the ladder alone, without the quadric's formula, its sibling that knows quadrics; and a fixed step lands past it, by no more
/// than its length. Each walk is run as its arrows, which are the walk (above).
#[test]
fn chords_land_where_leaps_do() {
    for room in ROOMS.iter().chain(UNIONS) {
        let space = space(room);
        let cell = RefCell::new(Float32);
        let given = eye(&cell).numbers();
        let eye_at: Vec<f32> = given.iter().take(3).map(|n| n.held()).collect();
        let walked = |weave: &str| {
            let arrows = Walk::new(&space, weave).unwrap().arrows().unwrap();
            let walk = arrows.ray().unwrap();
            move |inputs: &[f32]| walk.run(&mut Float32, inputs)
        };
        let leap = walked("(record (steps leaps) (folds (list)) (turns 1))");
        let chord = walked("(record (steps (chords 1/8)) (folds (list)) (turns 256))");
        let fixed = walked("(record (steps (fixed-steps 1/8)) (folds (list)) (turns 256))");
        // The general way alone, every rung of the ladder halved for, no sibling that knows our case: where the formula lands.
        let ladder = walked("(record (steps (leaps-by rising-general)) (folds (list)) (turns 1))");
        for p in points() {
            let mut inputs = p.to_vec();
            inputs.extend(given.iter().map(|n| n.held()));
            // A walk's numbers begin with where its ray is.
            let gone = |ray: Vec<f32>| (0..3).map(|k| (ray[k] - eye_at[k]).powi(2)).sum::<f32>().sqrt();
            let (l, c, f, g) = (gone(leap(&inputs)), gone(chord(&inputs)), gone(fixed(&inputs)), gone(ladder(&inputs)));
            if l > 100.0 {
                continue; // nothing met: no surface to land on
            }
            assert!((l - c).abs() <= 1e-4 * l.max(1.0), "{room} at {p:?}: a leap goes {l}, a chord {c}");
            assert!((l - g).abs() <= 1e-4 * l.max(1.0), "{room} at {p:?}: a leap goes {l}, by the ladder alone {g}");
            assert!(f >= l - 1e-4 && f <= l + 0.125 + 1e-4, "{room} at {p:?}: a leap goes {l}, a fixed step {f}");
        }
    }
}

/// A leap through a room said with `or` ends on the room's edge, held to the exact region (`Region::holds`), not to
/// the stepper's own way: every point of the way there is in the room, so no gap was flown over; a little past it is
/// out; and the surface met is nothing there. From points in one alternative, in another, and in both, along ways
/// spread over the sphere.
#[test]
fn a_leap_through_alternatives_ends_on_the_rooms_edge() {
    let exact = |[x, y, z]: [f32; 3]| [x, y, z, 0.0].map(|v| Fraction::of_f32(v).expect("an f32 that is a fraction"));
    // The first room's last two starts are on its edge, on the one ball's top, where a ray through a door arrives: one
    // on it exactly, one a millionth outside, as rounding puts such a point; either way the ray goes on through the
    // room, into the other ball where it heads there, and is not stopped where the two meet.
    let starts: [&[[f32; 3]]; 4] = [
        &[[-1.2, 0.0, 0.2], [1.3, 0.1, -0.2], [0.0, 0.1, 0.1], [0.75, 0.0, 1.0], [0.95, 0.1, 0.974_680_4]],
        &[[-2.0, 0.3, 0.1], [0.2, -0.3, 0.4], [1.9, 0.0, -0.5], [0.75, 0.2, 0.0]],
        &[[-0.5, 0.3, -0.7], [0.6, -0.8, 0.2], [0.0, 0.5, 0.5]],
        &[[0.0, 0.0, 0.8], [1.7, -1.5, 0.1], [0.3, 0.2, 0.1]],
    ];
    let mut tried = 0;
    for (room, starts) in UNIONS.iter().zip(starts) {
        let space = space(room);
        let region = &space.rooms()[0];
        let cell = RefCell::new(Float32);
        let scope = said(&space, &cell).unwrap();
        for &at in starts {
            let on_edge = at[2] > 0.9;
            assert!(on_edge || region.holds(exact(at)) == Some(true), "{room}: {at:?} is a point of it");
            for k in 0..240 {
                // Ways spread over the sphere, by the golden angle.
                let (z, turn) = (1.0 - (2.0 * k as f32 + 1.0) / 240.0, 2.399_963_2 * k as f32);
                let ring = (1.0 - z * z).sqrt();
                let way = [ring * turn.cos(), ring * turn.sin(), z];
                // From the edge, only ways into the room: those well below the plane touching the ball there.
                if on_edge && (way[0] * (at[0] - 0.75) + way[1] * at[1] + way[2] * at[2]) > -0.05 {
                    continue;
                }
                let given = |v: [f32; 3]| three(v.map(|x| In::of(&cell, x)));
                let met = lang::call(&scope, "leaps", vec![Meaning::Known(Fraction::whole(0)), given(at), given(way)], &cell).unwrap();
                let met: Vec<f32> = carried::numbers(&met, &cell).unwrap().iter().map(|n| n.held()).collect();
                let (length, surface) = (met[0], met[1]);
                let along = |t: f32| [0, 1, 2].map(|j| at[j] + t * way[j]);
                assert!(surface >= 0.0 && length < 10.0, "{room} from {at:?} along {way:?}: a wall is met, not {met:?}");
                for step in (on_edge as usize)..=64 {
                    let t = (length - 2e-3).max(0.0) * step as f32 / 64.0;
                    assert_eq!(region.holds(exact(along(t))), Some(true), "{room} from {at:?} along {way:?}: out at {t}, of {length}");
                }
                assert_eq!(region.holds(exact(along(length + 2e-3))), Some(false), "{room} from {at:?} along {way:?}: in past {length}");
                let wall = space.atoms().find(|&(_, place, _)| place == surface as usize).map(|(_, _, atom)| atom).expect("a surface");
                let there = wall.g().at(exact(along(length))).unwrap().about();
                assert!(there.abs() < 1e-3, "{room} from {at:?} along {way:?}: `{wall}` is {there} where it is met");
                tried += 1;
            }
        }
    }
    assert!(tried > 13 * 240 + 200, "{tried} rays: thirteen starts within, and two on an edge");
}

/// A door whose patch reaches its room's own edge is open to every ray that meets its surface: the ray is in the room,
/// so within the atoms the patch shares with it, though rounding may put the point where it meets the surface past
/// one. A tube's end, said as what of it lies within the tube: rays from within, aimed at the rim itself, where the
/// point's own sign turns either way. Of those that meet the end, a good many stand outside the tube as the exact atom
/// says, and the door is open to every one.
#[test]
fn a_door_is_open_to_its_patchs_edge() {
    let said = "maze a seam\nroom tube: x² + y² ≤ 1, −3 ≤ z ≤ 3\n\
                glue tube z ≤ 3 within x² + y² ≤ 1 ~ tube z ≥ −3 within x² + y² ≤ 1 by shift (0, 0, −6)\n\
                eye in tube at (0, 0, 0) facing (0, 0, 1)";
    let space = Space::of(&crate::maze::Maze::parse(said).unwrap());
    let cell = RefCell::new(Float32);
    let scope = super::said(&space, &cell).unwrap();
    let door = &space.doors()[0];
    let (mut met, mut past) = (0, 0);
    for k in 0..1500 {
        // A start within, and a point of the rim to aim at, each spread by the golden angle.
        let (a, b) = (2.399_963_2 * k as f32, (0.618_034 * k as f32).fract());
        let at = [0.6 * a.cos() * b, 0.6 * a.sin() * b, 2.95 - 1.9 * (0.37 * k as f32).fract()];
        let rim = [(1.7 * a).cos(), (1.7 * a).sin(), 3.0];
        let way: [f32; 3] = std::array::from_fn(|j| rim[j] - at[j]);
        let long = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
        let heading = way.map(|w| w / long);
        let given = |v: [f32; 3]| three(v.map(|x| In::of(&cell, x)));
        let leapt = lang::call(&scope, "leaps", vec![Meaning::Known(Fraction::whole(0)), given(at), given(heading)], &cell).unwrap();
        let leapt: Vec<f32> = carried::numbers(&leapt, &cell).unwrap().iter().map(|n| n.held()).collect();
        if leapt[1] as usize != door.surface() {
            continue;
        }
        let on: [f32; 3] = std::array::from_fn(|j| at[j] + leapt[0] * heading[j]);
        let exact = [on[0], on[1], on[2], 0.0].map(|v| Fraction::of_f32(v).expect("an f32 that is a fraction"));
        met += 1;
        past += usize::from(door.within().iter().any(|atom| atom.g().at(exact).unwrap().is_above_zero()));
        let open = lang::call(&scope, "open", vec![door_of(&scope, 0).unwrap(), given(on), given(heading)], &cell).unwrap();
        assert!(matches!(open, Meaning::Truth(true) | Meaning::Holds(true)), "from {at:?} along {heading:?}, shut at {on:?}");
    }
    assert!(met > 200 && past > 20, "{met} rays met the door, {past} of them at a point past the tube's atom");
}

/// A door's arrow and its way back: of every door of the gallery a ray from the eye comes to, whatever the door is: a
/// plain gluing's, a mirror's, or a cap laid on a square. A point by the door's surface, before it, on it and past it,
/// taken through by the door's arrow (`BAG/doors.bang`, `continued`) and then by the arrow of the door the other way,
/// is where it was; a point past the door comes to be within the room it opens into, and one before it without; and a
/// point of the surface goes where a ray through the door there goes. So the doors' arrows are
/// a groupoid's (the book, section 5.3): each has its way back, said by the one definition, which asks no door what
/// its way is inside.
#[test]
fn a_doors_arrow_has_its_way_back() {
    // What a door is, by what its gluing is: (whether it is a gluing of two shapes, whether it is a patch glued to
    // itself); and how many points of each were taken there and back.
    let mut tried = std::collections::BTreeMap::<(bool, bool), usize>::new();
    for maze in crate::mazes::gallery().iter().filter(|maze| maze.rooms().iter().all(|room| !room.region().moves())) {
        let space = Space::of(maze);
        let cell = RefCell::new(Float32);
        let scope = super::said(&space, &cell).unwrap();
        let given = |v: [f32; 3]| three(v.map(|x| In::of(&cell, x)));
        let held = |said: Meaning<Float32>| -> Vec<f32> { carried::numbers(&said, &cell).unwrap().iter().map(|n| n.held()).collect() };
        let asked = |name: &str, with: Vec<Meaning<Float32>>| held(lang::call(&scope, name, with, &cell).unwrap());
        let room = |k: usize| Meaning::Known(Fraction::whole(k as i64));
        let door = |k: usize| door_of(&scope, k).unwrap();
        let arrow = |k: usize, p: [f32; 3]| -> [f32; 3] {
            let through = lang::call(&scope, "continued", vec![door(k)], &cell).unwrap();
            let gone = held(lang::apply(&Expr::Symbol("continued".into()), &through, vec![given(p)], &cell).unwrap());
            [gone[0], gone[1], gone[2]]
        };
        // Rays from a point within each room the eye's rays reach, spread by the golden angle: where one comes to a
        // door open to it, a point of the door; and through it, a point within the room past it.
        let eye = maze.eye();
        let mut within: Vec<Option<[f32; 3]>> = vec![None; space.rooms().len()];
        within[eye.room()] = Some(eye.at().map(|c| c.to_f32()));
        let mut seen = vec![false; space.rooms().len()];
        while let Some(from) = (0..seen.len()).find(|&k| within[k].is_some() && !seen[k]) {
            seen[from] = true;
            let at = within[from].unwrap();
            for ray in 0..96 {
                let (turn, rise) = (2.399_963_2 * ray as f32, 1.0 - 2.0 * (ray as f32 + 0.5) / 96.0);
                let heading = [(1.0 - rise * rise).sqrt() * turn.cos(), (1.0 - rise * rise).sqrt() * turn.sin(), rise];
                let leapt = asked("leaps", vec![room(from), given(at), given(heading)]);
                if leapt[1] < 0.0 {
                    continue;
                }
                let on: [f32; 3] = std::array::from_fn(|j| at[j] + leapt[0] * heading[j]);
                let open = |k: usize| {
                    let open = lang::call(&scope, "open", vec![door(k), given(on), given(heading)], &cell).unwrap();
                    matches!(open, Meaning::Truth(true) | Meaning::Holds(true))
                };
                let doors = space.doors();
                let Some(k) = (0..doors.len()).find(|&k| doors[k].from() == from && doors[k].surface() == leapt[1] as usize && open(k))
                else {
                    continue;
                };
                let gone = asked("through", vec![door(k), given(on), given(heading)]);
                let to = doors[k].to();
                within[to].get_or_insert(std::array::from_fn(|j| gone[j] + 0.05 * gone[3 + j]));
                // The door the other way: of the room this one opens into, on the surface this one arrives on.
                let back =
                    (0..doors.len()).find(|&j| doors[j].from() == to && doors[j].to() == from && doors[j].surface() == doors[k].arrives());
                let back = back.unwrap_or_else(|| panic!("{}: door {k} has no door the other way", maze.name()));
                let out = asked("facing-out", vec![Meaning::Number(leapt[1]), given(on)]);
                for off in [0.0f32, 0.03, -0.03, 0.12] {
                    let p: [f32; 3] = std::array::from_fn(|j| on[j] + off * out[j]);
                    let there = arrow(k, p);
                    let home = arrow(back, there);
                    let apart = (0..3).map(|j| (home[j] - p[j]).abs()).fold(0.0, f32::max);
                    assert!(apart < 1e-5, "{}: door {k} at {p:?}, {off} off its surface: there {there:?}, and back {home:?}", maze.name());
                    // Past the door is within the room it opens into, and before it is without: by the atom of the
                    // surface it arrives on.
                    let far = asked("value", vec![Meaning::Known(Fraction::whole(doors[k].arrives() as i64)), given(there)])[0];
                    assert!(
                        far * off <= 0.0,
                        "{}: door {k}: {off} off its surface comes to {far} off the surface it arrives on",
                        maze.name()
                    );
                    if off == 0.0 {
                        let apart = (0..3).map(|j| (there[j] - gone[j]).abs()).fold(0.0, f32::max);
                        assert!(
                            apart < 1e-4,
                            "{}: door {k} at {on:?}: its arrow goes to {there:?}, a ray to {:?}",
                            maze.name(),
                            &gone[..3]
                        );
                    }
                    *tried.entry((doors[k].centred().is_some(), back == k)).or_default() += 1;
                }
            }
        }
    }
    let seen = |two_shapes: bool, folded: bool| tried.get(&(two_shapes, folded)).copied().unwrap_or(0);
    assert!(seen(false, false) > 100 && seen(false, true) > 20 && seen(true, false) > 100, "the test saw too little: {tried:?}");
}

/// Polynomials said in bangscript (`BAG/polynomial.bang`) are the engine's (`poly.rs`), over every atom of the
/// gallery that is still: an atom's value run everywhere is its terms as the engine gives them; pushed along each axis
/// there, its slope's. A wall said in bangscript is the wall said in school maths; and what is no polynomial is
/// refused. Everywhere is of space, a slice: an atom that says t is held to the engine a moment at a time instead
/// (`mazes::tests::a_moments_slice_is_the_maze_said_still_there`), until a text's polynomials are of the four.
#[test]
fn polynomials_said_are_the_engines() {
    let mut held = [0; 2];
    for maze in crate::mazes::gallery() {
        let space = Space::of(&maze);
        let cell = RefCell::new(crate::represent::Exact { as_given: false });
        let scope = lang::using(said(&space, &cell).unwrap(), &["polynomial"], &cell).unwrap();
        let asked = |text: &str| {
            let said = lang::line(&parse(text).unwrap().forms[0], &cell, scope.clone()).unwrap().1.unwrap();
            lang::said_back(&said).unwrap_or_else(|| panic!("{}: {text} is {}", maze.name(), said.what()))
        };
        for (_, place, atom) in space.atoms().filter(|(_, _, atom)| !atom.g().mentions(crate::poly::SPACE)) {
            let terms = asked(&format!("(get (nth polynomials {place}) terms)"));
            assert_eq!(asked(&format!("(everywhere (lambda (p) (value {place} p)))")), terms, "{}: {atom}", maze.name());
            let ways = "(list (list 1 0 0) (list 0 1 0) (list 0 0 1))";
            let pushed = asked(&format!("(map (lambda (e) (everywhere (lambda (p) (moves {place} p e)))) {ways})"));
            assert_eq!(pushed, asked(&format!("(get (nth polynomials {place}) slope)")), "{}: the slope of {atom}", maze.name());
            held[0] += 1;
            held[1] += 3;
        }
    }
    assert!(held.iter().all(|&n| n > 0), "the gallery has atoms: {held:?}");

    // A wall said in bangscript is the wall said in school maths; and what is no polynomial is refused, or not kept.
    let cell = RefCell::new(crate::represent::Exact { as_given: false });
    let scope = lang::using(Scope::default(), &["std", "polynomial"], &cell).unwrap();
    let asked = |text: &str| lang::line(&parse(text).unwrap().forms[0], &cell, scope.clone());
    let wall = |said: &str| {
        let terms = lang::said_back(
            &asked(&format!("(everywhere (lambda (p) (let ((x (nth p 0)) (y (nth p 1)) (z (nth p 2))) {said})))")).unwrap().1.unwrap(),
        );
        crate::atom::Atom::new(engine::polynomial_of(&terms.unwrap()).unwrap()).unwrap()
    };
    let parsed = |sentence: &str| crate::atom::Region::parse(sentence).unwrap().atoms()[0].clone();
    assert_eq!(wall("(- (+ (* x x) (+ (* y y) (* z z))) 4)"), parsed("x² + y² + z² ≤ 4"));
    assert_eq!(wall("(- z (- (* x x) (* y y)))"), parsed("z ≤ x² − y²"));
    assert_eq!(wall("(- (* (- x 1/3) (- x 1/3)) (/ y 2))"), parsed("(x − 1/3)² ≤ y/2"));
    let refused = |said: &str| matches!(asked(&format!("(everywhere (lambda (p) {said}))")), Ok((_, Some(Meaning::Refused(_)))));
    assert!(
        refused("(sqrt (nth p 0))") && refused("(/ (nth p 0) (nth p 1))") && refused("(choose (above (nth p 0) 0) (nth p 0) (nth p 1))")
    );
    assert!(!refused("(choose (above (nth p 0) 0) (nth p 1) (nth p 1))"));
    assert!(asked("(everywhere (lambda (p) (+ (sqrt 2) (nth p 0))))").err().is_some_and(|why| why.contains("its root is not a fraction")));
}

/// What cannot be walked is refused, in words. A weave said wrongly: not a weave, a function reading a name the walk
/// does not say, turns not a whole number, a name no weave has. And what the engine and the walk's libraries cannot
/// say, worded where it is shown (`engine::worded`): a square part asked of an atom past a quadric, by its polynomial
/// and its degree; and a sentence that is not alternatives of atoms said together, asked of a stepper. A room past
/// quadrics is not wrong: every stepper meets it, leaps and chords up the ladder.
#[test]
fn what_cannot_be_walked_is_refused_in_words() {
    let unwoven = |space: &Space, weave: &str| Walk::new(space, weave).and_then(|walk| walk.arrows().map(|_| ())).expect_err("refused");
    let ball = space(ROOMS[0]);
    assert!(unwoven(&ball, "(record (steps leaps) (turns 2))").contains("where a weave"));
    let reads = "(record (steps leaps) (folds (list (record (looks (lambda (colour) colour))))) (turns 2))";
    assert!(unwoven(&ball, reads).contains("the function reads `colour`"), "{}", unwoven(&ball, reads));
    assert!(unwoven(&ball, "(record (steps leaps) (folds (list)) (turns -1))").contains("a whole number of steps"));
    assert!(unwoven(&ball, "nowhere").contains("no weave is named"));
    let quartic = space("x⁴ + y² + z² ≤ 4");
    for weave in ["leap", "chord", "fixed"] {
        assert!(Walk::new(&quartic, weave).unwrap().arrows().is_ok(), "{weave} meets a quartic");
    }
    let cubic = space("4(x² + y² + z²) + 16xyz ≤ 1");
    let cell = RefCell::new(crate::represent::Exact { as_given: false });
    let scope = said(&cubic, &cell).unwrap();
    let refused = |text: &str| match lang::line(&parse(text).unwrap().forms[0], &cell, scope.clone()).unwrap().1 {
        Some(Meaning::Refused(why)) => engine::worded(&why),
        other => panic!("{text} is {}, not refused", other.map_or("nothing", |m| m.what())),
    };
    assert_eq!(
        refused("(square-part 0 (list 1 0 0))"),
        "a rising root meets quadrics alone: `xyz + 0.25x² + 0.25y² + 0.25z² − 0.0625` is of degree 3, and a quadric of two at most"
    );
    let odd = "(lambda (values) (choose (above (nth values 0) 0) (above (nth values 0) 0) (not (above (nth values 0) 0))))";
    let sentence = refused(&format!("(in (seen-along rising (list 0 0 0) (list 1 0 0) nothing nothing) {odd} (list 0))"));
    assert!(sentence.contains("a room's sentence is alternatives"), "{sentence}");
}

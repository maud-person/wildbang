//! The two devices: what each can do, said in one vocabulary, and how much of it is in use.
//!
//! A device keeps a model of its own, in its own words, each number with where it was read. From the model
//! comes its list of capabilities, which is inert. From the list comes a table, which is polled once a tick.
//!
//! The shared vocabulary is seven kinds. A *runner* executes a stream of instructions. A *pipe* is the part of
//! a runner that does one sort of work, once a cycle. A *register* holds a value where an instruction can use
//! it at once. *Lanes* are the numbers one instruction acts on together. A *store* is memory, nearer or
//! further. An *operation* is a family of instructions. A *link* carries values between stores.
//!
//! The kinds fall in two divisions. A runner, a pipe, a register, a store and a link are *chip*: parts that are
//! there, and counted. Lanes and operations are *mode*: ways the chip is put to use.
//!
//! Capabilities nest: a lane is within a register or a warp, a register within a thread or a multiprocessor,
//! and so on up to the device. `within` says what a capability is inside of, and `units` counts how many
//! there are in one of those.
//!
//! A run may be allowed less than there is: 2 cores of 8, 2 GiB of memory. A limit is set on a row, and what is
//! within a limited row is limited with it.

// A module's name cannot begin with a digit, so the directories are named for the chips and the modules spell
// them out. In each, `mod.rs` is the model, what the chip is, and `compile.rs` makes and runs its kernels.
#[path = "3080/mod.rs"]
pub mod rtx_3080;
#[path = "5800/mod.rs"]
pub mod ryzen_5800x;

use std::fmt;

use crate::arrow::Arrow;
use crate::number::Count;
use crate::represent::{Float32, Ready, Spread, Tolerance, Tolerant};
pub use ryzen_5800x::Spent;

/// One of the two devices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Ryzen5800x,
    Rtx3080,
}

impl Device {
    pub const ALL: [Device; 2] = [Device::Ryzen5800x, Device::Rtx3080];

    /// The device's name, as it reports it.
    pub fn name(self) -> &'static str {
        match self {
            Device::Ryzen5800x => ryzen_5800x::MODEL.name,
            Device::Rtx3080 => rtx_3080::MODEL.name,
        }
    }

    /// What the device can do: its own model, in the shared vocabulary.
    pub fn capabilities(self) -> Vec<Capability> {
        match self {
            Device::Ryzen5800x => ryzen_5800x::MODEL.capabilities(),
            Device::Rtx3080 => rtx_3080::MODEL.capabilities(),
        }
    }
}

/// Bring a device up, so that what follows is not charged for it: wgpu, the card's driver, and a device on it.
/// The CPU has nothing to bring up.
pub fn start(device: Device) -> Result<(), String> {
    match device {
        Device::Ryzen5800x => Ok(()),
        Device::Rtx3080 => rtx_3080::start(),
    }
}

/// How long a device's operations take, where that is known: what `Ready` wants. The card's are not known:
/// nothing on the shelf gives them, and they are to be measured.
pub fn latencies(device: Device) -> Option<Ready> {
    match device {
        Device::Ryzen5800x => Some(ryzen_5800x::MODEL.ready),
        Device::Rtx3080 => None,
    }
}

/// How near a device's answer is held to the reference's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// The same bits, a NaN being any NaN.
    Bits,
    /// Each operation no more than so many f32s from IEEE's as its tolerance says, counted along the line of f32s
    /// from the least to the greatest; a subnormal perhaps taken as nothing, and a NaN as the device makes it.
    Within(Tolerance),
}

impl Holding {
    /// The one that holds less tightly: what an answer passed from one device to the other is held to.
    pub fn looser(self, other: Holding) -> Holding {
        match (self, other) {
            (Holding::Bits, other) | (other, Holding::Bits) => other,
            (Holding::Within(a), Holding::Within(b)) => Holding::Within(a.looser(b)),
        }
    }

    /// What a device held so may give for each value an arrow gives at a point: the reference's bits; or, within
    /// a tolerance, every answer the tolerance could make of the arrow's operations (`represent::Tolerant`).
    pub fn allowed(self, arrow: &Arrow, point: &[f32]) -> Vec<Allowed> {
        match self {
            Holding::Bits => arrow.run(&mut Float32, point).into_iter().map(Allowed::Bits).collect(),
            Holding::Within(tolerance) => {
                let given: Vec<Spread> = point.iter().map(|&x| Spread::given(x)).collect();
                arrow.run(&mut Tolerant { tolerance }, &given).into_iter().map(Allowed::Among).collect()
            }
        }
    }
}

/// What a device may give for one value at one point, as it is held.
#[derive(Clone, Copy, Debug)]
pub enum Allowed {
    /// These bits, a NaN being any NaN.
    Bits(f32),
    /// One of these.
    Among(Spread),
}

impl Allowed {
    /// Whether what a device gave is allowed.
    pub fn admits(&self, gave: f32) -> bool {
        match self {
            Allowed::Bits(bits) => bits.to_bits() == gave.to_bits() || (bits.is_nan() && gave.is_nan()),
            Allowed::Among(spread) => spread.admits(gave),
        }
    }
}

/// As it is said of answers that are held.
impl fmt::Display for Holding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Holding::Bits => write!(f, "bit for bit"),
            Holding::Within(tolerance) => write!(f, "{tolerance}"),
        }
    }
}

/// So many f32s, in words: `1 f32`, `3 f32s`.
pub fn f32s(n: u64) -> String {
    match n {
        1 => "1 f32".into(),
        n => format!("{n} f32s"),
    }
}

/// How many steps apart two finite f32s are along the line of every f32, the two zeros being one place.
pub fn f32s_apart(a: f32, b: f32) -> u64 {
    // An f32's bits, read as a whole number, are in order for those of one sign; those below zero count back
    // from it.
    let place = |x: f32| {
        let bits = x.to_bits();
        match bits >> 31 {
            0 => bits as i64,
            _ => -((bits & 0x7FFF_FFFF) as i64),
        }
    };
    place(a).abs_diff(place(b))
}

impl Device {
    /// How near its answers are held to the reference's. The 5800's are its bits: its compiler is ours, and
    /// asks for IEEE's operations. The card's are WGSL's, which promises less than IEEE's rounding.
    pub fn holding(self) -> Holding {
        match self {
            Device::Ryzen5800x => Holding::Bits,
            Device::Rtx3080 => Holding::Within(rtx_3080::TOLERANCE),
        }
    }
}

/// An arrow as one device runs it.
pub enum Kernel {
    Ryzen5800x(ryzen_5800x::Kernel),
    Rtx3080(Box<rtx_3080::Kernel>),
}

/// How a kernel is made and run: a level of each of its device's knobs. Each knob is a name and a few levels
/// (`Tuning::knobs`), so that a search can go through them in a fixed order, point by point, and say the point
/// it found as an index and its levels (`Tuning::said`). The default is how every kernel was made and run before
/// there were knobs. None of them changes a bit of what a kernel gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tuning {
    /// On the 5800: how many groups of eight points a thread takes a turn, the arrow widened so its copies'
    /// operations interleave (`Arrow::widened`).
    pub groups: usize,
    /// On the 5800: how many points a thread takes at a time, from what is left of a run.
    pub batch: usize,
    /// On the 3080: the fewest operations a block wanted only under a truth holds for it to be said inside an `if` on
    /// the truth (`wgsl::said_branching`); 0, none is, and 1, every one.
    pub branch: usize,
    /// On the 5800: the fewest operations a block wanted only under a truth holds for it to be jumped over where no
    /// lane of the eight wants it; 0, none is.
    pub skip: usize,
    /// On either: whether a picture's points are given in tiles (8 by 4, of 4 by 2), so that the rays a chip runs
    /// together lie together (`picture::points`), or row by row.
    pub tiles: bool,
    /// On the 5800: whether an operation reads a spilled value from its slot, as its instruction's last source
    /// (`ymm3/mem256`, AMD's manual): never (0), where it reads the value for the last time (1), or wherever the
    /// value waits (2); else the value is brought back to a register first. The same bits. At 1, seven walks searched
    /// afresh (2026-11-26) ran no slower than at 0 and up to 4 in a hundred faster, each walk's best among them.
    pub in_place: usize,
    /// On either: whether a walk's step asks a room's own doors under the room (`Space::asking_doors_under_rooms`),
    /// or every door of the maze. The one knob of how a walk is written: its arrow is another, giving the same bits,
    /// so whoever makes a kernel by a tuning gives it the walk written that way (`mazes`, `gems::search`).
    pub rooms: bool,
}

/// A knob: its name, as `--tune` says it, and its levels, in order.
pub struct Knob {
    pub name: &'static str,
    pub levels: Vec<usize>,
}

impl Tuning {
    /// How kernels are made and run where no knob says another. Each was measured (2026-11-26, a million points a
    /// picture, the least of nine, eight walks) against how the walk ran before a choice by a number was a tree. On
    /// the 5800 a block of fewer than 16 operations is not jumped: of 8, 16 and 32, the level at which no walk ran
    /// slower than it had, and seven of the eight faster, by 8 to 66 in a hundred (at 8, two ran slower by a tenth;
    /// jumping none, as it did, three did). On the 3080, `wgsl::BRANCH`. A step asks every door (`rooms`): asking a
    /// room's doors under the room was slower or no faster but for two walks on the 5800. A value spilled is read
    /// where it waits at its last reading (`in_place`).
    pub const DEFAULT: Tuning =
        Tuning { groups: 1, batch: ryzen_5800x::BATCH, branch: crate::wgsl::BRANCH, skip: 16, tiles: false, in_place: 1, rooms: false };

    /// A device's knobs, each its levels in order; the default's level among them is not always the first.
    pub fn knobs(device: Device) -> Vec<Knob> {
        match device {
            Device::Ryzen5800x => vec![
                Knob { name: "groups", levels: vec![1, 2, 3, 4] },
                Knob { name: "batch", levels: vec![64, 128, 256, 512, 1024, 2048] },
                Knob { name: "skip", levels: vec![0, 8, 16, 32, 128] },
                Knob { name: "tiles", levels: vec![0, 1] },
                Knob { name: "inplace", levels: vec![0, 1, 2] },
                Knob { name: "rooms", levels: vec![0, 1] },
            ],
            Device::Rtx3080 => vec![
                Knob { name: "branch", levels: vec![0, 1, 8, 12, 16, 32, 64] },
                Knob { name: "tiles", levels: vec![0, 1] },
                Knob { name: "rooms", levels: vec![0, 1] },
            ],
        }
    }

    /// The tuning of a device at these levels of its knobs, by index, in `knobs`'s order; a knob not given is the
    /// default's.
    pub fn at(device: Device, levels: &[usize]) -> Tuning {
        let mut tuning = Tuning::DEFAULT;
        for (knob, &level) in Tuning::knobs(device).iter().zip(levels) {
            tuning.set(knob.name, knob.levels[level.min(knob.levels.len() - 1)]);
        }
        tuning
    }

    /// A knob set to a level, by its name.
    pub fn set(&mut self, name: &str, value: usize) {
        match name {
            "groups" => self.groups = value.max(1),
            "batch" => self.batch = value.max(1),
            "tiles" => self.tiles = value != 0,
            "rooms" => self.rooms = value != 0,
            "inplace" => self.in_place = value,
            "skip" => self.skip = value,
            _ => self.branch = value,
        }
    }

    /// A knob's level, by its name.
    pub fn get(&self, name: &str) -> usize {
        match name {
            "groups" => self.groups,
            "batch" => self.batch,
            "tiles" => self.tiles as usize,
            "rooms" => self.rooms as usize,
            "inplace" => self.in_place,
            "skip" => self.skip,
            _ => self.branch,
        }
    }

    /// A device's knobs as this tuning has them: "groups=2,batch=256".
    pub fn said(&self, device: Device) -> String {
        Tuning::knobs(device).iter().map(|knob| format!("{}={}", knob.name, self.get(knob.name))).collect::<Vec<_>>().join(",")
    }

    /// A tuning as `--tune` says it, "groups=2,batch=512,branch=0", after the default; a knob of either device.
    pub fn read(said: &str) -> Result<Tuning, String> {
        let mut tuning = Tuning::DEFAULT;
        for part in said.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (name, value) = part.split_once('=').ok_or_else(|| format!("--tune wants name=level, not \"{part}\""))?;
            let known = Device::ALL.iter().flat_map(|&d| Tuning::knobs(d)).any(|knob| knob.name == name);
            let value: usize = value.parse().map_err(|_| format!("--tune {name}: a whole number, not \"{value}\""))?;
            if !known {
                return Err(format!("--tune: no knob is named \"{name}\": groups, batch, skip, inplace, branch, tiles, rooms"));
            }
            tuning.set(name, value);
        }
        Ok(tuning)
    }
}

impl Kernel {
    /// Lower an arrow to a device's kernel, ready to run.
    pub fn new(device: Device, arrow: &Arrow) -> Result<Kernel, String> {
        Kernel::tuned(device, arrow, Tuning::DEFAULT)
    }

    /// What is written for a device to run an arrow, so tuned: the 5800's machine code, as its bytes; the 3080's WGSL.
    /// Nothing is made or run, and the card need not be there.
    pub fn written(device: Device, arrow: &Arrow, tuning: Tuning) -> Result<String, String> {
        match device {
            Device::Ryzen5800x => ryzen_5800x::written(arrow, tuning.groups, tuning.skip, tuning.in_place),
            Device::Rtx3080 => Ok(rtx_3080::written(arrow, tuning.branch)),
        }
    }

    /// Lower an arrow to a device's kernel, made and to be run as a tuning says.
    pub fn tuned(device: Device, arrow: &Arrow, tuning: Tuning) -> Result<Kernel, String> {
        Ok(match device {
            Device::Ryzen5800x => {
                Kernel::Ryzen5800x(ryzen_5800x::Kernel::tuned(arrow, tuning.groups, tuning.batch, tuning.skip, tuning.in_place)?)
            }
            Device::Rtx3080 => Kernel::Rtx3080(Box::new(rtx_3080::Kernel::tuned(arrow, tuning.branch)?)),
        })
    }

    /// Let it be run on so many cores at once. Only the 5800 has cores to share a run among; the 3080's launch
    /// is spread over its multiprocessors by the driver.
    pub fn allow_cores(&mut self, cores: usize) {
        if let Kernel::Ryzen5800x(kernel) = self {
            kernel.threads = cores.max(1);
        }
    }

    /// Let it be run on so many threads at once, held to the hardware threads of so many cores, the first of the
    /// machine's, each core's threads taken as there are threads to place: four cores and eight threads, on the
    /// 5800, are hardware threads 0 to 3 and 8 to 11.
    pub fn allow(&mut self, threads: usize, cores: usize) {
        if let Kernel::Ryzen5800x(kernel) = self {
            let machine = ryzen_5800x::cores_of_the_machine();
            let cores = cores.clamp(1, machine.len().max(1));
            let each = threads.div_ceil(cores).max(1);
            kernel.threads = threads.max(1);
            kernel.cpus = machine.iter().take(cores).flat_map(|siblings| siblings.iter().take(each).copied()).collect();
        }
    }

    /// How the last run's time divided: in the kernel itself, and in moving numbers to it and back.
    pub fn spent(&self) -> Spent {
        match self {
            Kernel::Ryzen5800x(kernel) => kernel.spent,
            Kernel::Rtx3080(kernel) => kernel.spent,
        }
    }

    /// The device it is for.
    pub fn device(&self) -> Device {
        match self {
            Kernel::Ryzen5800x(_) => Device::Ryzen5800x,
            Kernel::Rtx3080(_) => Device::Rtx3080,
        }
    }

    /// How many instructions the kernel is, as the device was given it.
    pub fn instructions(&self) -> usize {
        match self {
            Kernel::Ryzen5800x(kernel) => kernel.instructions,
            Kernel::Rtx3080(kernel) => kernel.instructions,
        }
    }

    /// How many registers it holds at once, and whose count that is. On the 5800 it is ours: the compiler
    /// allocates them. On the 3080 the driver does, and wgpu does not ask it how many it used.
    pub fn registers(&self) -> String {
        match self {
            Kernel::Ryzen5800x(kernel) => match kernel.spilled {
                0 => format!("{} of the {} ymm, held at once", kernel.registers, ryzen_5800x::MODEL.ymm_registers),
                n => format!(
                    "{} of the {} ymm, held at once, and {n} values spilled to {} slots of the stack, {} operations reading one where it waits",
                    kernel.registers,
                    ryzen_5800x::MODEL.ymm_registers,
                    kernel.slots,
                    kernel.in_place
                ),
            },
            Kernel::Rtx3080(_) => format!(
                "not told: the driver chose them, of {} a thread at most, and wgpu does not ask how many",
                rtx_3080::MODEL.registers_per_thread
            ),
        }
    }

    /// How many lanes it computes at once: each input is given as so many numbers, and so is the result.
    pub fn lanes(&self) -> usize {
        match self {
            Kernel::Ryzen5800x(_) => ryzen_5800x::LANES,
            Kernel::Rtx3080(_) => rtx_3080::LANES,
        }
    }

    /// Run it on some points: for each input, its value at every point. What it gives: for each value, that
    /// value at every point. The 5800 takes the points eight at a time; the 3080 takes them all in one launch.
    pub fn run(&mut self, inputs: &[Vec<f32>]) -> Result<Vec<Vec<f32>>, String> {
        match self {
            Kernel::Ryzen5800x(kernel) => kernel.run(inputs),
            Kernel::Rtx3080(kernel) => kernel.run(inputs),
        }
    }

    /// The capabilities it uses, each tick it runs.
    pub fn uses(&self) -> Vec<Specific> {
        match self {
            Kernel::Ryzen5800x(kernel) => kernel.uses.iter().map(|&k| Specific::Ryzen5800x(k)).collect(),
            Kernel::Rtx3080(kernel) => kernel.uses.iter().map(|&k| Specific::Rtx3080(k)).collect(),
        }
    }
}

/// How a chip holds a number: a format. Signed and unsigned integers of a width are one format here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// A single bit.
    B1,
    I4,
    I8,
    I16,
    I32,
    I64,
    F16,
    /// 16 bits: 8 of exponent, 7 of mantissa.
    Bf16,
    /// 32 bits kept, with the range of f32 and less of its precision.
    Tf32,
    F32,
    F64,
}

impl Format {
    /// How many bits one of them is kept in.
    pub fn bits(self) -> u32 {
        match self {
            Format::B1 => 1,
            Format::I4 => 4,
            Format::I8 => 8,
            Format::I16 | Format::F16 | Format::Bf16 => 16,
            Format::I32 | Format::F32 | Format::Tf32 => 32,
            Format::I64 | Format::F64 => 64,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Format::B1 => "b1",
            Format::I4 => "i4",
            Format::I8 => "i8",
            Format::I16 => "i16",
            Format::I32 => "i32",
            Format::I64 => "i64",
            Format::F16 => "f16",
            Format::Bf16 => "bf16",
            Format::Tf32 => "tf32",
            Format::F32 => "f32",
            Format::F64 => "f64",
        }
    }
}

/// A sort of work an instruction family does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// Add, multiply, divide, compare, choose: a number at a time, or a lane at a time.
    Arithmetic,
    /// A multiply and an add, rounded once.
    FusedMultiplyAdd,
    /// A product of two small matrices added to a third, in one instruction.
    MatrixMultiply,
    /// Counting, finding, depositing and extracting bits.
    Bits,
    /// Arithmetic on integers wider than a register, by carries.
    Carry,
    /// One kind of number to another.
    Convert,
    /// Rounds of a cipher or a hash; products without carries.
    Cipher,
    /// Numbers from the hardware's own noise.
    Random,
}

/// A kind of capability both devices have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Executes a stream of instructions on its own.
    Runner,
    /// The part of a runner that does one sort of work, once a cycle.
    Pipe,
    /// Holds a value where an instruction can use it at once.
    Register { bits: u32 },
    /// The numbers of one format that one instruction acts on together.
    Lanes(Format),
    /// Memory. Its units are bytes.
    Store,
    /// A family of instructions.
    Operation(Operation),
    /// Carries values between stores.
    Link,
}

/// The two divisions of capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Division {
    /// A part that is there, and counted.
    Chip,
    /// A way the chip is put to use.
    Mode,
}

impl Kind {
    pub fn division(self) -> Division {
        match self {
            Kind::Runner | Kind::Pipe | Kind::Register { .. } | Kind::Store | Kind::Link => Division::Chip,
            Kind::Lanes(_) | Kind::Operation(_) => Division::Mode,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Kind::Runner => write!(f, "runner"),
            Kind::Pipe => write!(f, "pipe"),
            Kind::Register { bits } => write!(f, "register, {bits} bits"),
            Kind::Lanes(format) => write!(f, "lanes of {}", format.name()),
            Kind::Store => write!(f, "store"),
            Kind::Operation(operation) => write!(f, "{operation:?}"),
            Kind::Link => write!(f, "link"),
        }
    }
}

/// A kind of capability in a device's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specific {
    Ryzen5800x(ryzen_5800x::Kind),
    Rtx3080(rtx_3080::Kind),
}

/// One thing a device can do.
#[derive(Clone, Debug)]
pub struct Capability {
    /// A plain name.
    pub name: String,
    /// One line on what it is.
    pub description: String,
    /// Its kind, in the vocabulary both devices share.
    pub kind: Kind,
    /// Its kind, in the device's own.
    pub specific: Specific,
    /// How many there are in one of what it is within, as far as is known. Bytes, for a store.
    pub units: Count,
    /// What each of these is inside of. `None`: nothing but the device itself.
    pub within: Option<Specific>,
}

impl Capability {
    pub fn new(
        name: impl Into<String>, description: impl Into<String>, kind: Kind, specific: Specific, units: impl Into<Count>,
    ) -> Capability {
        Capability { name: name.into(), description: description.into(), kind, specific, units: units.into(), within: None }
    }

    /// The same capability, said to be inside another.
    pub fn within(mut self, parent: Specific) -> Capability {
        self.within = Some(parent);
        self
    }
}

/// A capability, and whether it is used.
#[derive(Clone, Debug)]
pub struct Row {
    pub capability: Capability,
    /// The most of it, in all, a run may use. `None`: all there is.
    pub limit: Option<u64>,
    /// Being used this tick.
    pub used_this_tick: bool,
    /// Has been used at least once this run.
    pub used_this_run: bool,
}

/// A device's capabilities, a row each, with what is used of them.
pub struct Table {
    pub device: Device,
    pub rows: Vec<Row>,
}

impl Table {
    /// A device's table, with nothing used yet.
    pub fn new(device: Device) -> Table {
        let rows = device
            .capabilities()
            .into_iter()
            .map(|capability| Row { capability, limit: None, used_this_tick: false, used_this_run: false })
            .collect();
        Table { device, rows }
    }

    /// Mark which capabilities are in use now, from what the kernels running this tick use. Once a tick.
    pub fn poll(&mut self, uses: &[Specific]) {
        for row in &mut self.rows {
            row.used_this_tick = uses.contains(&row.capability.specific);
            row.used_this_run |= row.used_this_tick;
        }
    }

    /// How many capabilities the device has.
    pub fn count(&self) -> usize {
        self.rows.len()
    }

    /// Saturated: the share of capabilities in use this tick, as a percentage.
    pub fn saturated(&self) -> f32 {
        self.percent(|row| row.used_this_tick)
    }

    /// Exercised: the share of capabilities used at least once this run, as a percentage.
    pub fn exercised(&self) -> f32 {
        self.percent(|row| row.used_this_run)
    }

    fn percent(&self, used: impl Fn(&Row) -> bool) -> f32 {
        if self.rows.is_empty() {
            return 0.0;
        }
        let used = self.rows.iter().filter(|row| used(row)).count();
        100.0 * used as f32 / self.count() as f32
    }

    /// The capability a capability is within, if it is within one.
    fn parent(&self, capability: &Capability) -> Option<&Capability> {
        let parent = capability.within?;
        self.rows.iter().map(|row| &row.capability).find(|c| c.specific == parent)
    }

    /// How deep a capability is nested: 0 for what the device has directly.
    pub fn depth(&self, capability: &Capability) -> usize {
        self.parent(capability).map_or(0, |parent| 1 + self.depth(parent))
    }

    /// How many of a capability a run may use, in all: its own limit, and no more than fits in what is allowed
    /// of all it is within.
    pub fn allowed(&self, capability: &Capability) -> Count {
        let room = self.parent(capability).map_or(capability.units, |parent| self.allowed(parent).times(capability.units));
        let limit = self.rows.iter().find(|row| row.capability.specific == capability.specific).and_then(|row| row.limit);
        limit.map_or(room, |limit| room.at_most(limit))
    }

    /// Allow a run at most so many, in all, of the capability of this name. `Err` with how many there are if
    /// that is known to be fewer; `Ok(false)` if the device has no capability of the name.
    pub fn limit(&mut self, name: &str, most: u64) -> Result<bool, Count> {
        let Some(at) = self.rows.iter().position(|row| row.capability.name == name) else {
            return Ok(false);
        };
        let total = self.total(&self.rows[at].capability);
        if total.exceeded_by(most) == Some(true) {
            return Err(total);
        }
        self.rows[at].limit = Some(most);
        Ok(true)
    }

    /// How many of a capability the whole device has: its units, times those of all it is within.
    pub fn total(&self, capability: &Capability) -> Count {
        self.parent(capability).map_or(capability.units, |parent| self.total(parent).times(capability.units))
    }
}

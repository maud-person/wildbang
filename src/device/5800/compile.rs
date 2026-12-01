//! The kernel: AVX machine code of our own, written into memory and called.
//!
//! Every value of the arrow is in a YMM register while it is wanted: eight f32 lanes, a point each. A number is
//! broadcast from a pool of constants after the code; a sum or a product is one instruction.
//!
//! The kernel has its own loop, and reads and writes the caller's memory where it lies: nothing is laid out
//! for it first. Each input is a run of f32s, a point each, and so is each value given. The caller passes, as
//! the System V calling convention has them: in RDI, where the pointers to the runs it gives are; in RSI, where
//! the pointers to its inputs' runs are; in RDX, the point to begin at; in RCX, the point to end before. It
//! takes eight points a turn, so RDX and RCX are multiples of eight and the runs are as long. RAX is its own.
//!
//! Encodings: the manual, volume 3 (general instructions, VEX) and volume 4.

use std::ffi::c_void;
use std::time::{Duration, Instant};

use super::{Extension, Kind, MODEL};
use crate::arrow::{Arith, Arrow, Literal, Looping, Op, Repeat, Value};
use crate::device::Format;

/// The capabilities any kernel uses, each tick it runs: it is called, it loads or broadcasts into ymm registers,
/// and it stores what it gives. One that computes anything uses the pipes that compute, and one with a fused
/// multiply-add uses FMA too.
const USES: &[Kind] = &[
    Kind::Core,
    Kind::Thread,
    Kind::GeneralRegister,
    Kind::Ymm,
    Kind::Lanes(Format::F32),
    Kind::Agu,
    Kind::FpStorePipe,
    Kind::L1Data,
    Kind::L1Instructions,
    Kind::Extension(Extension::Avx),
];

/// How a run's time divides: in the kernel itself, and in moving numbers to where it reads them and back.
#[derive(Clone, Copy, Default)]
pub struct Spent {
    pub kernel: Duration,
    pub moving: Duration,
}

/// The fewest points worth a core of their own: starting a thread costs more than computing fewer.
// [adhoc] A number chosen, not read off the chip nor a knob the gems search (`device::Tuning`).
const WORTH_A_CORE: usize = 4096;

/// The points a thread takes at once, a whole number of eights: few enough that the threads finish together, many
/// enough that taking them costs nothing beside the work.
pub const BATCH: usize = 256;

unsafe extern "C" {
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
}

/// The thread that calls this held to these hardware threads (`sched_setaffinity`, Linux: 0 is the caller); where
/// none are named, it runs where the machine puts it.
fn pin(cpus: &[usize]) {
    if cpus.is_empty() {
        return;
    }
    let mut mask = [0u64; 16];
    for &cpu in cpus.iter().filter(|&&c| c < 1024) {
        mask[cpu / 64] |= 1 << (cpu % 64);
    }
    // SAFETY: the mask is as long as said, and only read.
    unsafe { sched_setaffinity(0, std::mem::size_of_val(&mask), mask.as_ptr()) };
}

/// The machine's cores, each as its hardware threads, in the order of their first: what Linux says of each
/// (`/sys/devices/system/cpu/cpuN/topology/thread_siblings_list`). On the 5800, eight of two: 0 and 8, 1 and 9.
pub fn cores_of_the_machine() -> Vec<Vec<usize>> {
    let count = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut cores: Vec<Vec<usize>> = Vec::new();
    for cpu in 0..count {
        let said = std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{cpu}/topology/thread_siblings_list")).unwrap_or_default();
        let mut siblings: Vec<usize> = said
            .trim()
            .split(',')
            .flat_map(|part| match part.split_once('-') {
                Some((a, b)) => (a.parse().unwrap_or(cpu)..=b.parse().unwrap_or(cpu)).collect::<Vec<_>>(),
                None => vec![part.parse().unwrap_or(cpu)],
            })
            .collect();
        siblings.sort();
        if !cores.contains(&siblings) {
            cores.push(siblings);
        }
    }
    cores.sort_by_key(|threads| threads.first().copied());
    cores
}

/// The bytes of a kernel as they are written, with how many instructions they are.
#[derive(Default)]
pub struct Code {
    bytes: Vec<u8>,
    pub instructions: usize,
    /// The most ymm registers held at once.
    pub registers: usize,
    /// How many values were spilled to the frame, and in how many slots (a slot is used again once its value is no
    /// longer wanted).
    pub spilled: usize,
    pub slots: usize,
    /// How many operations read a spilled value from its slot, as their own last source, and did not bring it back
    /// to a register first.
    pub in_place: usize,
}

impl std::ops::Deref for Code {
    type Target = Vec<u8>;
    fn deref(&self) -> &Vec<u8> {
        &self.bytes
    }
}

impl std::ops::DerefMut for Code {
    fn deref_mut(&mut self) -> &mut Vec<u8> {
        &mut self.bytes
    }
}

/// The start of an instruction: a VEX prefix of three bytes. `map`: 1 for 0F, 2 for 0F38, 3 for 0F3A. `pp`: 0 for none, 1 for 66. `reg` is the register
/// in ModRM.reg, `vvvv` the second source, `rm` the register in ModRM.rm (0 where that is memory).
fn vex(code: &mut Code, map: u8, pp: u8, reg: u8, vvvv: u8, rm: u8) {
    code.instructions += 1;
    let not_r = ((reg >> 3) ^ 1) & 1;
    let not_b = ((rm >> 3) ^ 1) & 1;
    code.push(0xC4);
    code.push(not_r << 7 | 1 << 6 | not_b << 5 | map);
    code.push((!vvvv & 0xF) << 3 | 1 << 2 | pp); // W = 0, L = 1: 256 bits
}

/// How many lanes a kernel computes at once: the f32s in a YMM register.
pub const LANES: usize = 8;

/// An instruction as the manual encodes it: its VEX map and prefix, and its opcode. Each is read off AMD's manual,
/// volume 4, by its name and its form on ymm registers (`references/40332_4.11_APM_Vol1-5.txt`: `VADDPS ymm1, ymm2,
/// ymm3/mem256  C4  RXB.00001  X.src.1.00  58 /r`, map 1, no prefix, 58); every one is written W 0, L 1 (`vex`).
#[derive(Clone, Copy)]
struct Instruction {
    map: u8,
    pp: u8,
    opcode: u8,
}

const VMOVAPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x28 };
const VMOVMSKPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x50 };
const VSQRTPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x51 };
const VXORPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x57 };
const VADDPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x58 };
const VMULPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x59 };
const VSUBPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x5C };
const VDIVPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0x5E };
const VCMPPS: Instruction = Instruction { map: 1, pp: 0, opcode: 0xC2 };
const VROUNDPS: Instruction = Instruction { map: 3, pp: 1, opcode: 0x08 };
const VBLENDVPS: Instruction = Instruction { map: 3, pp: 1, opcode: 0x4A };
const VFMADD213PS: Instruction = Instruction { map: 2, pp: 1, opcode: 0xA8 };
const VFMADD231PS: Instruction = Instruction { map: 2, pp: 1, opcode: 0xB8 };

/// An instruction between registers: its VEX prefix, its opcode, ModRM naming `reg` and `rm` as registers, and its
/// immediate where it takes one (a comparison's predicate, a rounding's control, a blend's mask register).
fn between(code: &mut Code, i: Instruction, reg: u8, vvvv: u8, rm: u8, immediate: Option<u8>) {
    vex(code, i.map, i.pp, reg, vvvv, rm);
    code.extend([i.opcode, 0xC0 | (reg & 7) << 3 | (rm & 7)]);
    code.extend(immediate);
}

/// An instruction whose last source is a slot of the kernel's frame, read where it waits: as `between`, with ModRM
/// naming memory at `[rsp + disp32]` (mod 10, rm 100, and a SIB byte 24h: base rsp, no index), the displacement,
/// and then its immediate where it takes one. AMD's manual gives every instruction here its last source as
/// `ymm3/mem256` (volume 4), a register or memory alike; VEX-encoded, the memory need not be aligned.
fn with_slot(code: &mut Code, i: Instruction, reg: u8, vvvv: u8, slot: u32, immediate: Option<u8>) {
    vex(code, i.map, i.pp, reg, vvvv, 0);
    code.extend([i.opcode, 0x84 | (reg & 7) << 3, 0x24]);
    code.extend((32 * slot).to_le_bytes());
    code.extend(immediate);
    code.in_place += 1;
}

/// What an arithmetic operation is on the 5800.
enum Form {
    /// An instruction that writes a register of its own, written `to, ymm_x[, ymm_y]` so that x − y is x − y and
    /// x / y is x / y; and its immediate, where it takes one.
    Writes(Instruction, Option<u8>),
    /// A fused multiply-add, which writes over one of its three operands, and has a form for each.
    Fused,
}

fn form(op: Arith) -> Form {
    match op {
        Arith::Add => Form::Writes(VADDPS, None),
        Arith::Sub => Form::Writes(VSUBPS, None),
        Arith::Mul => Form::Writes(VMULPS, None),
        Arith::Div => Form::Writes(VDIVPS, None),
        Arith::Sqrt => Form::Writes(VSQRTPS, None),
        // Rounded down (RC 01), by the immediate's own control (bit 2 clear), and the inexact result raises
        // nothing (bit 3).
        Arith::Floor => Form::Writes(VROUNDPS, Some(0x09)),
        Arith::Fma => Form::Fused,
    }
}

/// `vmovaps to, from`: one register copied to another.
fn copy(code: &mut Code, to: u8, from: u8) {
    between(code, VMOVAPS, to, 0, from, None);
}

/// The bytes of a kernel for an arrow: code, then its constants.
///
/// A value keeps its register until the last operation that wants it, and that operation may write its own value
/// there. Where an operation wants a register and none is free, the value held whose next want is farthest gives
/// its register up (Belady's choice): an input is read from its run again where it is next wanted, a constant
/// broadcast again, and any other value is spilled, kept in a slot of the kernel's frame on the stack, and loaded
/// from there. Spilling moves where a value waits, never what it is: the bits are the same.
pub fn assemble(arrow: &Arrow, groups: usize, skip: usize, in_place: usize) -> Result<Code, String> {
    // A repeat is looped here where it stands alone, its end made of its turn's own operations and no slot of its
    // state handed to another's: else the arrow is given unrolled.
    if !loops_alone(arrow) {
        return assemble(&arrow.unrolled(), groups, skip, in_place);
    }
    // The order of the line is this compiler's to choose, where it does not loop: the one that holds the fewest
    // values at once.
    let ordered = if arrow.loops() { None } else { arrow.ordered() };
    let arrow = ordered.as_ref().unwrap_or(arrow);
    let in_use = arrow.wanted();
    let all: Vec<(Value, Op)> = arrow.ops().collect();
    // What is done, in order: each operation wanted, and each repeat as its entering, the end's own operations, the
    // test, the rest of its turn, and the way back.
    let mut schedule: Vec<Step> = Vec::new();
    let mut k = 0;
    while k < all.len() {
        let (value, op) = all[k];
        if let Op::Slot(repeat, _) = op {
            let looping = arrow.looping(repeat);
            k = looping.region.end + looping.lefts.len();
            if !looping.lefts.iter().any(|left| in_use[left.place()]) {
                continue;
            }
            let ends = looping.ends.expect("a repeat looped alone has its end's operations");
            schedule.push(Step::Enter(repeat));
            schedule.extend(ends.iter().map(|&j| Step::Op(all[j].0, all[j].1)));
            schedule.push(Step::Test(repeat));
            schedule.extend(
                looping.region.clone().filter(|j| !ends.contains(j) && in_use[all[*j].0.place()]).map(|j| Step::Op(all[j].0, all[j].1)),
            );
            schedule.push(Step::Back(repeat));
            continue;
        }
        if in_use[value.place()] {
            schedule.push(Step::Op(value, op));
        }
        k += 1;
    }
    if skip > 0 {
        schedule = blocked(arrow, &in_use, schedule, skip);
    }
    // Where each value is wanted, by the steps that read it, and past them all for an output, in order; a value made
    // before a loop and read inside it is wanted through the loop's last turn, at its way back.
    let mut wanted: Vec<Vec<usize>> = vec![Vec::new(); in_use.len()];
    let mut made_at: Vec<usize> = vec![0; in_use.len()];
    let mut entered: Vec<usize> = Vec::new();
    for (p, step) in schedule.iter().enumerate() {
        match *step {
            Step::Op(value, op) => {
                op.operands().into_iter().for_each(|o| wanted[o.place()].push(p));
                made_at[value.place()] = p;
            }
            Step::Enter(repeat) => {
                let looping = arrow.looping(repeat);
                looping.from.iter().for_each(|v| wanted[v.place()].push(p));
                looping.slots.iter().for_each(|v| made_at[v.place()] = p);
                entered.push(p);
            }
            Step::Test(repeat) => wanted[arrow.looping(repeat).end.place()].push(p),
            Step::Open((truth, _), _) => wanted[truth.place()].push(p),
            Step::Close => {}
            Step::Back(repeat) => {
                let looping = arrow.looping(repeat);
                let enter = entered.pop().expect("a loop is entered before its way back");
                looping.next.iter().chain(&looping.slots).chain([&looping.end]).for_each(|v| wanted[v.place()].push(p));
                for (place, wants) in wanted.iter_mut().enumerate() {
                    let before = place < arrow.inputs().len() || made_at[place] < enter;
                    if before && wants.last().is_some_and(|&w| w >= enter && w < p) {
                        wants.push(p);
                    }
                }
                looping.lefts.iter().for_each(|v| made_at[v.place()] = p);
            }
        }
    }
    for output in arrow.outputs() {
        wanted[output.place()].push(schedule.len());
    }
    let last: Vec<Option<usize>> = wanted.iter().map(|w| w.last().copied()).collect();
    let uses = &in_use;
    let constant: Vec<Option<f32>> = (0..uses.len())
        .map(|place| match place.checked_sub(arrow.inputs().len()) {
            Some(k) => match arrow.ops().nth(k).map(|(_, op)| op) {
                Some(Op::Constant(c)) => Some(c.to_f32()),
                _ => None,
            },
            None => None,
        })
        .collect();
    let mut a = Assembler {
        code: Code::default(),
        constants: Vec::new(),
        fixups: Vec::new(),
        free: (0..MODEL.ymm_registers as u8).rev().collect(),
        holds: vec![None; MODEL.ymm_registers as usize],
        at: vec![None; uses.len()],
        slot: vec![None; uses.len()],
        slots: 0,
        unused: Vec::new(),
        reserved: Vec::new(),
        spills: 0,
        inputs: arrow.inputs().len(),
        constant,
        wanted,
    };
    // push rbp; mov rbp, rsp; sub rsp, imm32 (the frame's size, once it is known): a frame for spilled values.
    a.code.extend([0x55, 0x48, 0x89, 0xE5, 0x48, 0x81, 0xEC]);
    let frame = a.code.len();
    a.code.extend([0; 4]);
    a.code.instructions += 3;
    let top = a.code.len();
    // Where each loop's way out is to be written, as its jumps are made; and each open block's way past it.
    let mut exits: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut pasts: Vec<usize> = Vec::new();
    for (k, step) in schedule.iter().enumerate() {
        let (value, op) = match *step {
            Step::Op(value, op) => (value, op),
            Step::Open(literal, close) => {
                pasts.push(a.open(literal, k, close, &last));
                continue;
            }
            Step::Close => {
                a.close(k, &last, pasts.pop().expect("a block is opened before it is closed"));
                continue;
            }
            Step::Enter(repeat) => {
                exits.push(a.enter(arrow.looping(repeat), k, &last));
                continue;
            }
            Step::Test(repeat) => {
                let end = arrow.looping(repeat).end;
                let exit = exits.last_mut().expect("a test is inside a loop");
                exit.1.push(a.test(end, k));
                continue;
            }
            Step::Back(repeat) => {
                let (head, jumps) = exits.pop().expect("a way back is inside a loop");
                a.back(arrow.looping(repeat), k, &last, head, jumps);
                continue;
            }
        };
        let operands = op.operands();
        // The operand the instruction takes last may be read from the slot it waits in (`with_slot`), where the
        // knob says so: it is not brought back to a register, which would cost a load of its own and, with every
        // register held, another value its place.
        let waits = match in_place {
            0 => None,
            // Only where nothing wants the value after: brought back, it would hold a register for one reading.
            1 => a.waits(op).filter(|(value, _)| last[value.place()] == Some(k)),
            _ => a.waits(op),
        };
        for &operand in &operands {
            if waits.map(|(value, _)| value) != Some(operand) {
                a.bring(operand, &operands, k);
            }
        }
        // What the operation may write over: its operands in registers.
        let held = |on: &[Value]| -> Vec<Value> { on.iter().copied().filter(|v| waits.map(|(value, _)| value) != Some(*v)).collect() };
        let register = |a: &Assembler, operand: Value| a.at[operand.place()].expect("an operand is brought before it is used");
        // Whether this operation is the last to want one of its operands: it may then write over it.
        let dies = |operand: Value| last[operand.place()] == Some(k);
        let made = match op {
            Op::Slot(..) | Op::Left(..) => unreachable!("a chip that does not loop is given the line unrolled"),
            Op::Constant(c) => {
                let r = a.take(&operands, k);
                a.broadcast(r, c.to_f32());
                r
            }
            Op::Holds(yes) => {
                let r = a.take(&operands, k);
                match yes {
                    // vcmpps ymm, ymm, ymm, 0Fh: "true, unordered, quiet" holds of any lanes: every bit set.
                    true => between(&mut a.code, VCMPPS, r, r, r, Some(0x0F)),
                    // vxorps ymm, ymm, ymm: a register with itself, none.
                    false => between(&mut a.code, VXORPS, r, r, r, None),
                }
                r
            }
            Op::Arith(op, on) => match (form(op), &on[..]) {
                (Form::Writes(instruction, immediate), &[x]) => {
                    let to = a.written(&held(&on), &operands, k, &last);
                    match waits {
                        Some((_, slot)) => with_slot(&mut a.code, instruction, to, 0, slot, immediate),
                        None => {
                            let rx = register(&a, x);
                            between(&mut a.code, instruction, to, 0, rx, immediate)
                        }
                    }
                    to
                }
                (Form::Writes(instruction, immediate), &[x, y]) => {
                    let to = a.written(&held(&on), &operands, k, &last);
                    let rx = register(&a, x);
                    match waits {
                        Some((_, slot)) => with_slot(&mut a.code, instruction, to, rx, slot, immediate),
                        None => {
                            let ry = register(&a, y);
                            between(&mut a.code, instruction, to, rx, ry, immediate)
                        }
                    }
                    to
                }
                // 231 over the one added, 213 over one of the two multiplied. Where none of them dies, the one
                // added is copied first.
                (Form::Fused, &[x, y, z]) => {
                    let (rx, ry, rz) = (register(&a, x), register(&a, y), register(&a, z));
                    let (to, form, second, third) = if dies(z) {
                        (rz, VFMADD231PS, rx, ry) // z = x * y + z
                    } else if dies(x) {
                        (rx, VFMADD213PS, ry, rz) // x = y * x + z
                    } else if dies(y) {
                        (ry, VFMADD213PS, rx, rz) // y = x * y + z
                    } else {
                        let to = a.take(&operands, k);
                        copy(&mut a.code, to, rz);
                        (to, VFMADD231PS, rx, ry)
                    };
                    between(&mut a.code, form, to, second, third, None);
                    to
                }
                _ => unreachable!("an operation is given as many as it takes"),
            },
            Op::Above(x, y) => {
                let to = a.written(&held(&[x, y]), &operands, k, &last);
                let rx = register(&a, x);
                // vcmpps to, ymm_x, ymm_y, 1Eh: a truth is a lane with every bit set, or none. The predicate is
                // "greater, ordered, quiet": no where either is a NaN.
                match waits {
                    Some((_, slot)) => with_slot(&mut a.code, VCMPPS, to, rx, slot, Some(0x1E)),
                    None => {
                        let ry = register(&a, y);
                        between(&mut a.code, VCMPPS, to, rx, ry, Some(0x1E))
                    }
                }
                to
            }
            Op::Choose(when, x, y) => {
                let to = a.written(&held(&[when, x, y]), &operands, k, &last);
                let (rw, ry) = (register(&a, when), register(&a, y));
                // vblendvps to, ymm_y, ymm_x, ymm_when: each lane of x where the truth's lane is set, else of y.
                // A branch in lanes is a mask and a blend: both numbers are there, and one is taken.
                match waits {
                    Some((_, slot)) => with_slot(&mut a.code, VBLENDVPS, to, ry, slot, Some(rw << 4)),
                    None => {
                        let rx = register(&a, x);
                        between(&mut a.code, VBLENDVPS, to, ry, rx, Some(rw << 4))
                    }
                }
                to
            }
        };
        // The registers of operands that die here go back, but for the one the new value was written to.
        for &operand in &operands {
            if let Some(r) = a.at[operand.place()]
                && dies(operand)
                && r != made
            {
                a.release(r);
            }
        }
        for &operand in &operands {
            if dies(operand) && a.at[operand.place()] == Some(made) {
                a.at[operand.place()] = None;
            }
            // A value no longer wanted gives its slot back, but a loop's state's, which the loop keeps.
            if dies(operand)
                && let Some(slot) = a.slot[operand.place()].take()
                && !a.reserved.contains(&slot)
            {
                a.unused.push(slot);
            }
        }
        a.hold(value, made);
    }
    for (j, output) in arrow.outputs().iter().enumerate() {
        a.bring(*output, &[*output], schedule.len());
        let result = a.at[output.place()].expect("an output is brought");
        // mov rax, [rdi + disp32]: where the j-th run given is.
        a.code.extend([0x48, 0x8B, 0x87]);
        a.code.extend(((8 * j) as u32).to_le_bytes());
        // vmovups [rax + rdx*4], ymm: eight points of it.
        vex(&mut a.code, 1, 0, result, 0, 0);
        a.code.extend([0x11, (result & 7) << 3 | 0b100, 0x90]);
        a.code.instructions += 1;
    }
    let mut code = a.code;
    // The next eight points, and round again while there are any: the loop begins after the frame is made.
    code.extend([0x48, 0x83, 0xC2, (LANES * groups) as u8]); // add rdx, eight points a group
    code.extend([0x48, 0x39, 0xCA]); // cmp rdx, rcx
    let back = top as i32 - (code.len() as i32 + 6);
    code.extend([0x0F, 0x82]); // jb, to the loop's first byte
    code.extend(back.to_le_bytes());
    code.extend([0x48, 0x89, 0xEC, 0x5D]); // mov rsp, rbp; pop rbp
    code.extend([0xC5, 0xF8, 0x77]); // vzeroupper
    code.push(0xC3); // ret
    code.instructions += 7;
    (code.spilled, code.slots) = (a.spills, a.slots as usize);
    let bytes = (32 * a.slots).to_le_bytes();
    code[frame..frame + 4].copy_from_slice(&bytes);
    let pool = code.len();
    for (i, &fixup) in a.fixups.iter().enumerate() {
        let displacement = (pool + 4 * i) as i32 - (fixup + 4) as i32;
        code[fixup..fixup + 4].copy_from_slice(&displacement.to_le_bytes());
    }
    for constant in a.constants {
        code.extend(constant.to_le_bytes());
    }
    Ok(code)
}

/// What the assembler does, in order: an operation, a part of a loop, or a block opened under a truth (with the
/// step that closes it) and closed.
enum Step {
    Op(Value, Op),
    Enter(Repeat),
    Test(Repeat),
    Back(Repeat),
    Open(Literal, usize),
    Close,
}

/// The schedule with what is wanted only under a truth put after the truth, each run of operations between the parts
/// of a loop ordered as the arrow says (`Arrow::truths_first`).
fn truths_first(arrow: &Arrow, schedule: Vec<Step>, guards: &[Option<Vec<Literal>>]) -> Vec<Step> {
    let mut steps: Vec<Step> = Vec::new();
    let mut run: Vec<(Value, Op)> = Vec::new();
    let flush = |run: &mut Vec<(Value, Op)>, steps: &mut Vec<Step>| {
        let values: Vec<Value> = run.iter().map(|&(value, _)| value).collect();
        let ops: std::collections::HashMap<Value, Op> = run.iter().copied().collect();
        steps.extend(arrow.truths_first(&values, guards).into_iter().map(|value| Step::Op(value, ops[&value])));
        run.clear();
    };
    for step in schedule {
        match step {
            Step::Op(value, op) => run.push((value, op)),
            _ => {
                flush(&mut run, &mut steps);
                steps.push(step);
            }
        }
    }
    flush(&mut run, &mut steps);
    steps
}

/// The schedule with blocks: a run of operations wanted only under a truth made before them (`Arrow::guards`) is
/// opened under it and closed after, as the card's `if` is (`wgsl::said_branching`), a block opened as late and
/// closed as early as the schedule asks, and none open across a part of a loop. A block of fewer than `skip`
/// operations is not worth its jump, and is not opened.
fn blocked(arrow: &Arrow, in_use: &[bool], schedule: Vec<Step>, skip: usize) -> Vec<Step> {
    let guards = arrow.guards(in_use);
    let schedule = truths_first(arrow, schedule, &guards);
    let mut made = vec![false; in_use.len()];
    let (mut steps, mut open): (Vec<Step>, Vec<Literal>) = (Vec::new(), Vec::new());
    for step in schedule {
        let guard: Vec<Literal> = match step {
            Step::Op(value, _) => guards[value.place()].iter().flatten().copied().take_while(|(truth, _)| made[truth.place()]).collect(),
            _ => Vec::new(),
        };
        let common = open.iter().zip(&guard).take_while(|(a, b)| a == b).count();
        steps.extend((common..open.len()).map(|_| Step::Close));
        open.truncate(common);
        for &literal in &guard[common..] {
            steps.push(Step::Open(literal, 0));
            open.push(literal);
        }
        if let Step::Op(value, _) = step {
            made[value.place()] = true;
        }
        steps.push(step);
    }
    steps.extend(open.iter().map(|_| Step::Close));
    // Each block's close, and how many operations it holds; one too small is not opened.
    let mut opened: Vec<(usize, usize)> = Vec::new();
    let mut small: Vec<usize> = Vec::new();
    for k in 0..steps.len() {
        match steps[k] {
            Step::Open(..) => opened.push((k, 0)),
            Step::Op(..) => opened.iter_mut().for_each(|(_, ops)| *ops += 1),
            Step::Close => {
                let (at, ops) = opened.pop().expect("a block is opened before it is closed");
                if let Step::Open(literal, _) = steps[at] {
                    steps[at] = Step::Open(literal, k);
                }
                if ops < skip {
                    small.extend([at, k]);
                }
            }
            _ => {}
        }
    }
    let kept: Vec<Step> = steps.into_iter().enumerate().filter(|(k, _)| !small.contains(k)).map(|(_, step)| step).collect();
    // Where each block closes, again, now the small ones are gone.
    let mut steps = kept;
    let mut opened: Vec<usize> = Vec::new();
    for k in 0..steps.len() {
        match steps[k] {
            Step::Open(..) => opened.push(k),
            Step::Close => {
                let at = opened.pop().expect("a block is opened before it is closed");
                if let Step::Open(literal, _) = steps[at] {
                    steps[at] = Step::Open(literal, k);
                }
            }
            _ => {}
        }
    }
    steps
}

/// Whether every repeat of an arrow can be looped here: none within another, each with its end made of its turn's
/// own operations, and no slot of its state handed on to another slot of it.
fn loops_alone(arrow: &Arrow) -> bool {
    let mut open = 0;
    for (_, op) in arrow.ops() {
        match op {
            Op::Slot(repeat, 0) => {
                open += 1;
                let looping = arrow.looping(repeat);
                let handed =
                    looping.next.iter().enumerate().any(|(j, n)| looping.slots.iter().position(|s| s == n).is_some_and(|i| i != j));
                if open > 1 || looping.ends.is_none() || handed {
                    return false;
                }
            }
            Op::Left(_, 0) => open -= 1,
            _ => {}
        }
    }
    true
}

/// The assembler's state: the code so far and its constants; which register holds which value, which are free;
/// where each value is, in a register or a slot of the frame; and, to choose what gives a register up, where each
/// value is wanted.
struct Assembler {
    code: Code,
    constants: Vec<f32>,
    /// Where each constant's displacement goes, in the order of `constants`.
    fixups: Vec<usize>,
    free: Vec<u8>,
    holds: Vec<Option<Value>>,
    at: Vec<Option<u8>>,
    slot: Vec<Option<u32>>,
    slots: u32,
    /// Slots whose values are no longer wanted, to be spilled to again.
    unused: Vec<u32>,
    /// The slots of the state of a loop being written, kept through it.
    reserved: Vec<u32>,
    /// How many values were spilled in all.
    spills: usize,
    inputs: usize,
    constant: Vec<Option<f32>>,
    wanted: Vec<Vec<usize>>,
}

impl Assembler {
    /// The first operation at or after `k` that wants a value: never, past them all.
    fn next(&self, value: Value, k: usize) -> usize {
        let wanted = &self.wanted[value.place()];
        wanted.get(wanted.partition_point(|&w| w < k)).copied().unwrap_or(usize::MAX)
    }

    /// A register for a value about to be made at operation `k`: a free one, or the one whose value is next wanted
    /// farthest from here, of those the operation does not read; that value is spilled, if nothing else can bring
    /// it back.
    fn take(&mut self, keep: &[Value], k: usize) -> u8 {
        if let Some(r) = self.free.pop() {
            self.code.registers = self.code.registers.max(self.holds.len() - self.free.len());
            return r;
        }
        let (r, value) = self
            .holds
            .iter()
            .enumerate()
            .filter_map(|(r, v)| v.filter(|v| !keep.contains(v)).map(|v| (r as u8, v)))
            .max_by_key(|&(_, v)| self.next(v, k))
            .expect("an operation reads at most three values, and there are sixteen registers");
        if value.place() >= self.inputs && self.constant[value.place()].is_none() && self.slot[value.place()].is_none() {
            let slot = self.new_slot();
            self.spills += 1;
            self.slot[value.place()] = Some(slot);
            // vmovups [rsp + disp32], ymm
            vex(&mut self.code, 1, 0, r, 0, 0);
            self.code.extend([0x11, 0x84 | (r & 7) << 3, 0x24]);
            self.code.extend((32 * slot).to_le_bytes());
        }
        self.holds[r as usize] = None;
        self.at[value.place()] = None;
        r
    }

    /// The operand an operation may read where it waits, and its slot: the one its instruction takes as its last
    /// source (the one thing a unary operation reads; what is taken away, or divided by, or added, or multiplied by;
    /// what a compare holds its first against; what a choice takes where its truth holds), where that value is in no
    /// register but in a slot, and the operation reads it once. A sum and a product are not turned about to make
    /// their first source the last: which of two NaNs comes through is which came first.
    fn waits(&self, op: Op) -> Option<(Value, u32)> {
        let last = match op {
            Op::Arith(arith, on) => match (form(arith), &on[..]) {
                (Form::Writes(..), &[x]) => x,
                (Form::Writes(..), &[_, y]) => y,
                _ => return None,
            },
            Op::Above(_, y) => y,
            Op::Choose(_, x, _) => x,
            _ => return None,
        };
        let once = op.operands().iter().filter(|operand| **operand == last).count() == 1;
        let slot = self.slot[last.place()]?;
        (once && self.at[last.place()].is_none()).then_some((last, slot))
    }

    /// A value into a register where an operation at `k` reads it, those it reads kept where they are: an input
    /// read from its run, a constant broadcast, a spilled value loaded from its slot.
    fn bring(&mut self, value: Value, keep: &[Value], k: usize) {
        if self.at[value.place()].is_some() {
            return;
        }
        let r = self.take(keep, k);
        if value.place() < self.inputs {
            // mov rax, [rsi + disp32]: where the input's run is. An input's place is which input it is.
            self.code.extend([0x48, 0x8B, 0x86]);
            self.code.extend(((8 * value.place()) as u32).to_le_bytes());
            // vmovups ymm, [rax + rdx*4]: eight points of it, from the point this turn begins at.
            vex(&mut self.code, 1, 0, r, 0, 0);
            self.code.extend([0x10, (r & 7) << 3 | 0b100, 0x90]);
            self.code.instructions += 1;
        } else if let Some(c) = self.constant[value.place()] {
            self.broadcast(r, c);
        } else {
            let slot = self.slot[value.place()].expect("a value not held was spilled");
            // vmovups ymm, [rsp + disp32]
            vex(&mut self.code, 1, 0, r, 0, 0);
            self.code.extend([0x10, 0x84 | (r & 7) << 3, 0x24]);
            self.code.extend((32 * slot).to_le_bytes());
        }
        self.hold(value, r);
    }

    /// A slot of the frame: one given back, or a new one.
    /// The register a value made at the `k`-th step is written to: that of the first of `over` the step is the last
    /// to want, which it may write over; else one taken, keeping `keep`.
    fn written(&mut self, over: &[Value], keep: &[Value], k: usize, last: &[Option<usize>]) -> u8 {
        match over.iter().find(|v| last[v.place()] == Some(k)) {
            Some(v) => self.at[v.place()].expect("an operand is brought before it is used"),
            None => self.take(keep, k),
        }
    }

    fn new_slot(&mut self) -> u32 {
        self.unused.pop().unwrap_or_else(|| {
            self.slots += 1;
            self.slots - 1
        })
    }

    /// vmovups [rsp + disp32], ymm: a register into a slot.
    fn store(&mut self, r: u8, slot: u32) {
        vex(&mut self.code, 1, 0, r, 0, 0);
        self.code.extend([0x11, 0x84 | (r & 7) << 3, 0x24]);
        self.code.extend((32 * slot).to_le_bytes());
    }

    /// Every register let go, and nothing said of what they held: where several ways meet, or one begins, nothing
    /// is known to be held. What is still wanted can be brought back: it was put somewhere first.
    fn forget(&mut self) {
        for r in 0..self.holds.len() as u8 {
            self.release(r);
        }
    }

    /// A value, if it was wanted no later than here, let go of: its register, and its slot, but a loop's state's.
    fn retire(&mut self, value: Value, k: usize, last: &[Option<usize>]) {
        if last[value.place()] > Some(k) {
            return;
        }
        if let Some(r) = self.at[value.place()] {
            self.release(r);
        }
        if let Some(slot) = self.slot[value.place()].take()
            && !self.reserved.contains(&slot)
        {
            self.unused.push(slot);
        }
    }

    /// A loop entered: its state put in slots of its own, kept through the loop; everything held that is wanted
    /// later put where it can be brought back from, and every register let go, so every turn begins with none held;
    /// the turns counted down in R8. Where its way out is to be written, and its head.
    fn enter(&mut self, looping: Looping<'_>, k: usize, last: &[Option<usize>]) -> (usize, Vec<usize>) {
        let state: Vec<u32> = looping.from.iter().map(|_| self.new_slot()).collect();
        for (&from, &slot) in looping.from.iter().zip(&state) {
            self.bring(from, &[from], k);
            let r = self.at[from.place()].expect("brought");
            self.store(r, slot);
        }
        for r in 0..self.holds.len() as u8 {
            if let Some(value) = self.holds[r as usize] {
                let computed = value.place() >= self.inputs && self.constant[value.place()].is_none();
                if last[value.place()] > Some(k) && computed && self.slot[value.place()].is_none() {
                    let slot = self.new_slot();
                    self.spills += 1;
                    self.slot[value.place()] = Some(slot);
                    self.store(r, slot);
                }
            }
        }
        self.forget();
        for &from in looping.from {
            self.retire(from, k, last);
        }
        for (&slot_value, &slot) in looping.slots.iter().zip(&state) {
            self.slot[slot_value.place()] = Some(slot);
        }
        self.reserved.extend(&state);
        // mov r8d, imm32: the turns
        self.code.extend([0x41, 0xB8]);
        self.code.extend((looping.bound as u32).to_le_bytes());
        let head = self.code.len();
        // test r8, r8; jz out: no turns left
        self.code.extend([0x4D, 0x85, 0xC0, 0x0F, 0x84]);
        let out = self.code.len();
        self.code.extend([0; 4]);
        self.code.instructions += 3;
        (head, vec![out])
    }

    /// The end tested at the top of a turn: where every lane of the eight has ended, out of the loop. Where its jump
    /// out is to be written.
    fn test(&mut self, end: Value, k: usize) -> usize {
        self.bring(end, &[end], k);
        let r = self.at[end.place()].expect("brought");
        // vmovmskps eax, ymm: a bit a lane, set where its truth is
        between(&mut self.code, VMOVMSKPS, 0, 0, r, None);
        // cmp eax, 0xFF; je out
        self.code.extend([0x3D, 0xFF, 0, 0, 0, 0x0F, 0x84]);
        let out = self.code.len();
        self.code.extend([0; 4]);
        self.code.instructions += 2;
        out
    }

    /// The way back: each slot of the state set to the state after the turn, but in a lane that had ended, which
    /// keeps what it was (a blend on the end); a turn counted, and round again. Then the way out, where the state's
    /// slots are what the loop leaves.
    fn back(&mut self, looping: Looping<'_>, k: usize, last: &[Option<usize>], head: usize, jumps: Vec<usize>) {
        let end = looping.end;
        for (j, (&next, &slot_value)) in looping.next.iter().zip(&looping.slots).enumerate() {
            if next == slot_value {
                continue;
            }
            let keep = [next, slot_value, end];
            for v in keep {
                self.bring(v, &keep, k);
            }
            let (rn, rs, re) = (self.at[next.place()].unwrap(), self.at[slot_value.place()].unwrap(), self.at[end.place()].unwrap());
            let to = self.take(&keep, k);
            // vblendvps to, ymm_next, ymm_kept, ymm_end: the kept lane where the end is set, else the next
            between(&mut self.code, VBLENDVPS, to, rn, rs, Some(re << 4));
            let slot = self.slot[slot_value.place()].expect("a slot of the state");
            self.store(to, slot);
            if !self.free.contains(&to) {
                self.free.push(to);
            }
            let _ = j;
        }
        // dec r8; jmp head
        self.code.extend([0x49, 0xFF, 0xC8, 0xE9]);
        let back = head as i32 - (self.code.len() as i32 + 4);
        self.code.extend(back.to_le_bytes());
        self.code.instructions += 2;
        let out = self.code.len();
        for jump in jumps {
            let by = out as i32 - (jump as i32 + 4);
            self.code[jump..jump + 4].copy_from_slice(&by.to_le_bytes());
        }
        self.forget();
        let state: Vec<u32> = looping.slots.iter().map(|v| self.slot[v.place()].expect("a slot of the state")).collect();
        self.reserved.retain(|s| !state.contains(s));
        for &v in looping.next.iter().chain(&looping.slots).chain([&end]) {
            self.slot[v.place()] = self.slot[v.place()].filter(|s| !state.contains(s));
            self.retire(v, k, last);
        }
        for (&left, slot) in looping.lefts.iter().zip(state) {
            self.slot[left.place()] = Some(slot);
        }
        // What was made before the loop and wanted only through it is let go of now.
        for place in 0..self.slot.len() {
            if last[place] == Some(k) {
                self.retire(Value::at(place), k, last);
            }
        }
    }

    /// What is held and wanted past step `k`, and is nowhere else, put in a slot: what a block's way past it, or
    /// its end, leaves to be brought back.
    fn home(&mut self, k: usize, last: &[Option<usize>]) {
        for r in 0..self.holds.len() as u8 {
            if let Some(value) = self.holds[r as usize] {
                let computed = value.place() >= self.inputs && self.constant[value.place()].is_none();
                if last[value.place()] > Some(k) && computed && self.slot[value.place()].is_none() {
                    let slot = self.new_slot();
                    self.spills += 1;
                    self.slot[value.place()] = Some(slot);
                    self.store(r, slot);
                }
            }
        }
    }

    /// A block opened at step `k` under a truth, holding or not, and closed at step `close`: what is wanted past
    /// it put where it can be brought back from; then, where no lane of the eight wants the block (the truth held
    /// in none, or not held in none), over it. Where its jump past is to be written.
    fn open(&mut self, (truth, yes): Literal, k: usize, close: usize, last: &[Option<usize>]) -> usize {
        self.bring(truth, &[truth], k);
        self.home(close, last);
        let r = self.at[truth.place()].expect("brought");
        // vmovmskps eax, ymm: a bit a lane, set where its truth is
        between(&mut self.code, VMOVMSKPS, 0, 0, r, None);
        match yes {
            // test eax, eax; jz past: the truth holds in no lane
            true => self.code.extend([0x85, 0xC0, 0x0F, 0x84]),
            // cmp eax, 0xFF; je past: it holds in every lane
            false => self.code.extend([0x3D, 0xFF, 0, 0, 0, 0x0F, 0x84]),
        }
        let past = self.code.len();
        self.code.extend([0; 4]);
        self.code.instructions += 3;
        past
    }

    /// A block closed at step `k`: what it made that is wanted past it put in a slot, every register let go, as
    /// where two ways meet; and its jump past it written here. A value made in it is wanted past it only under the
    /// same truth, so where the block was jumped over, what its slot holds is never chosen.
    fn close(&mut self, k: usize, last: &[Option<usize>], past: usize) {
        self.home(k, last);
        self.forget();
        let by = self.code.len() as i32 - (past as i32 + 4);
        self.code[past..past + 4].copy_from_slice(&by.to_le_bytes());
    }

    /// vbroadcastss ymm, dword [rip + disp32]: a constant into every lane of a register.
    fn broadcast(&mut self, r: u8, c: f32) {
        vex(&mut self.code, 2, 1, r, 0, 0);
        self.code.extend([0x18, (r & 7) << 3 | 0b101]);
        self.fixups.push(self.code.len());
        self.code.extend([0; 4]);
        self.constants.push(c);
    }

    fn hold(&mut self, value: Value, r: u8) {
        self.holds[r as usize] = Some(value);
        self.at[value.place()] = Some(r);
        self.code.registers = self.code.registers.max(self.holds.len() - self.free.len());
    }

    fn release(&mut self, r: u8) {
        if let Some(value) = self.holds[r as usize].take() {
            self.at[value.place()] = None;
        }
        if !self.free.contains(&r) {
            self.free.push(r);
        }
    }
}

unsafe extern "C" {
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
    fn mprotect(addr: *mut c_void, len: usize, prot: i32) -> i32;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}

const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const PROT_EXEC: i32 = 4;
const MAP_PRIVATE: i32 = 2;
const MAP_ANONYMOUS: i32 = 0x20;

/// A kernel in memory the CPU may execute.
pub struct Kernel {
    bytes: Vec<u8>,
    /// How many instructions it is.
    pub instructions: usize,
    /// The most ymm registers it holds at once, how many values it spills to its frame, and in how many slots.
    pub registers: usize,
    pub spilled: usize,
    pub slots: usize,
    /// How many of its operations read a spilled value from its slot, as their last source.
    pub in_place: usize,
    memory: *mut c_void,
    /// How many inputs it takes, and how many values it gives.
    inputs: usize,
    outputs: usize,
    /// The capabilities it uses, each tick it runs.
    pub uses: Vec<Kind>,
    /// How many threads it may be run on at once, and the hardware threads they are held to (any, where none).
    pub threads: usize,
    pub cpus: Vec<usize>,
    /// How many groups of eight points it takes a turn, and how many points a thread takes at a time (a whole
    /// number of turns).
    pub groups: usize,
    pub batch: usize,
    /// How the last run's time divided.
    pub spent: Spent,
}

/// The code for an arrow, so many groups of eight points a turn where it widens to them, else one; and how many.
fn grouped(arrow: &Arrow, groups: usize, skip: usize, in_place: usize) -> Result<(Code, usize), String> {
    let wide = (groups > 1).then(|| arrow.widened(groups)).flatten();
    let groups = if wide.is_some() { groups } else { 1 };
    Ok((assemble(wide.as_ref().unwrap_or(arrow), groups, skip, in_place)?, groups))
}

/// What the 5800 is given for an arrow, as its kernel would be made: its bytes, in hexadecimal.
pub fn written(arrow: &Arrow, groups: usize, skip: usize, in_place: usize) -> Result<String, String> {
    let (code, _) = grouped(arrow, groups, skip, in_place)?;
    let hex: Vec<String> = code.bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    Ok(hex.join(" ") + "\n")
}

impl Kernel {
    /// A kernel for an arrow, so many groups of eight points a turn (the arrow widened: `Arrow::widened`, its
    /// copies' operations interleaved, so one copy's has the pipes while another's waits), its threads taking so
    /// many points at a time. An arrow that cannot be widened is taken one group a turn.
    pub fn tuned(arrow: &Arrow, groups: usize, batch: usize, skip: usize, in_place: usize) -> Result<Kernel, String> {
        let (code, groups) = grouped(arrow, groups, skip, in_place)?;
        let read_in_place = code.in_place;
        let (instructions, registers, spilled, slots, bytes) = (code.instructions, code.registers, code.spilled, code.slots, code.bytes);
        // SAFETY: a fresh private mapping, written while writable and then made read-and-execute only.
        let memory = unsafe {
            let memory = mmap(std::ptr::null_mut(), bytes.len(), PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
            if memory as isize == -1 {
                return Err("mmap would not give memory for the kernel".into());
            }
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), memory as *mut u8, bytes.len());
            if mprotect(memory, bytes.len(), PROT_READ | PROT_EXEC) != 0 {
                munmap(memory, bytes.len());
                return Err("mprotect would not make the kernel executable".into());
            }
            memory
        };
        let mut uses = USES.to_vec();
        if arrow.ops().any(|(_, op)| !matches!(op, Op::Constant(_))) {
            uses.push(Kind::FpPipe);
        }
        if arrow.ops().any(|(_, op)| matches!(op, Op::Arith(Arith::Fma, _))) {
            uses.push(Kind::Extension(Extension::Fma));
        }
        Ok(Kernel {
            bytes,
            instructions,
            registers,
            spilled,
            slots,
            in_place: read_in_place,
            memory,
            inputs: arrow.inputs().len(),
            outputs: arrow.outputs().len(),
            uses,
            threads: 1,
            cpus: Vec::new(),
            groups,
            batch: batch.div_ceil(LANES * groups).max(1) * LANES * groups,
            spent: Spent::default(),
        })
    }

    /// Run it on some points: for each input, its value at every point. What it gives: for each value, that
    /// value at every point. The kernel reads the inputs where they lie and writes what it gives where it is
    /// wanted, eight points a turn. Where there are points enough, the points are shared out among the cores
    /// it may use, a thread to a core. A kernel that takes no inputs is run at eight points.
    pub fn run(&mut self, inputs: &[Vec<f32>]) -> Result<Vec<Vec<f32>>, String> {
        let points = inputs.first().map_or(LANES, Vec::len);
        if inputs.len() != self.inputs || inputs.iter().any(|input| input.len() != points) {
            return Err(format!("the kernel takes {} inputs, each at as many points as the others", self.inputs));
        }
        let started = Instant::now();
        // The kernel takes whole eights. Where the points are not a whole number of them, the inputs are copied
        // out to runs that are; else they are read where they lie.
        let stride = LANES * self.groups;
        let whole = points.div_ceil(stride) * stride;
        let longer: Vec<Vec<f32>> = match whole == points {
            true => Vec::new(),
            false => inputs
                .iter()
                .map(|input| {
                    let mut run = input.clone();
                    run.resize(whole, 0.0);
                    run
                })
                .collect(),
        };
        // Each group's inputs eight points on from the last's: a turn's group c reads its points at RDX + 8c.
        let runs: Vec<*const f32> = match whole == points {
            true => inputs.iter().map(|input| input.as_ptr()).collect(),
            false => longer.iter().map(|input| input.as_ptr()).collect(),
        };
        // SAFETY: within each run, which is `whole` long and `whole` a whole number of strides.
        let reads: Vec<*const f32> = (0..self.groups).flat_map(|c| runs.iter().map(move |&run| unsafe { run.add(LANES * c) })).collect();
        // Room for what it gives, written to once here so that the memory is really there: memory asked for and
        // not yet written to is only promised, and the first write to each page of it stops for the machine to
        // make the promise good. That is not the kernel's work, and is not to be timed as if it were.
        let mut gave = vec![vec![f32::NAN; whole]; self.outputs];
        let bases: Vec<*mut f32> = gave.iter_mut().map(|value| value.as_mut_ptr()).collect();
        // SAFETY: as the reads.
        let writes: Vec<*mut f32> = (0..self.groups).flat_map(|c| bases.iter().map(move |&run| unsafe { run.add(LANES * c) })).collect();
        let ready = started.elapsed();

        // SAFETY: the mapping holds what `assemble` wrote: a function that takes, in RDI and RSI, where a
        // pointer for each output and for each input is, and in RDX and RCX two multiples of eight. It reads
        // each input and writes each output from the first to before the second, and nowhere else. Every run
        // is `whole` long, and no two calls below are given points in common.
        let kernel: extern "C" fn(*const *mut f32, *const *const f32, usize, usize) = unsafe { std::mem::transmute(self.memory) };
        // Batches of points, each a whole number of eights, taken one after another by whichever thread is free:
        // a ray that bends costs many more turns than one that meets a wall, so a share fixed at the start would
        // leave threads idle while one works on.
        let threads = self.threads.min(points / WORTH_A_CORE).max(1);
        if threads == 1 {
            pin(&self.cpus);
            kernel(writes.as_ptr(), reads.as_ptr(), 0, whole);
        } else {
            // The pointers are told to each thread as the numbers they are, since a pointer is not let across
            // threads as it stands.
            let (writes, reads) = (writes.as_ptr() as usize, reads.as_ptr() as usize);
            let next = std::sync::atomic::AtomicUsize::new(0);
            let work =
                Work { kernel: self.memory as usize, writes, reads, whole, batch: self.batch, next: &next as *const _ as usize, threads };
            Crew::of(self.threads, &self.cpus).run(work);
        }
        let computed = started.elapsed();

        for value in &mut gave {
            value.truncate(points);
        }
        self.spent = Spent { kernel: computed - ready, moving: ready + (started.elapsed() - computed) };
        Ok(gave)
    }
}

/// A run's work, as a crew's threads are told it: the kernel, where its pointers are, its points, the batch a
/// thread takes at a time, where the next batch is counted, and how many threads are to take it. Pointers are told as
/// the numbers they are, since a pointer is not let across threads as it stands.
#[derive(Clone, Copy)]
struct Work {
    kernel: usize,
    writes: usize,
    reads: usize,
    whole: usize,
    batch: usize,
    next: usize,
    threads: usize,
}

/// Threads kept for running kernels: as many as a kernel may use, each held to the hardware threads it may run on,
/// waiting for a run. A run used to make its threads and let them go, which costs about a quarter of a millisecond
/// (measured 2026-11-26: a cube's kernel over 64 by 64 points, on one thread, 0.019 ms; over 128 by 128, on threads
/// made for it, 0.31): more than a small picture's kernel. A crew is made once for each set of threads asked, and
/// kept while the program runs.
struct Crew {
    threads: usize,
    told: std::sync::Mutex<Told>,
    wake: std::sync::Condvar,
    done: std::sync::Condvar,
}

/// What a crew's threads are told: the run's number, its work, and how many of them have yet to finish it.
struct Told {
    run: u64,
    work: Option<Work>,
    left: usize,
}

impl Crew {
    /// The crew of so many threads held to these hardware threads: the one kept, or made.
    fn of(threads: usize, cpus: &[usize]) -> std::sync::Arc<Crew> {
        type Kept = Vec<(usize, Vec<usize>, std::sync::Arc<Crew>)>;
        static CREWS: std::sync::Mutex<Kept> = std::sync::Mutex::new(Vec::new());
        let mut crews = CREWS.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, _, crew)) = crews.iter().find(|(n, held, _)| *n == threads && held == cpus) {
            return crew.clone();
        }
        let crew = std::sync::Arc::new(Crew {
            threads,
            told: std::sync::Mutex::new(Told { run: 0, work: None, left: 0 }),
            wake: std::sync::Condvar::new(),
            done: std::sync::Condvar::new(),
        });
        for index in 0..threads {
            let (crew, cpus) = (crew.clone(), cpus.to_vec());
            std::thread::spawn(move || {
                pin(&cpus);
                let mut seen = 0;
                loop {
                    let work = {
                        let mut told = crew.told.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                        while told.run == seen {
                            told = crew.wake.wait(told).unwrap_or_else(|poisoned| poisoned.into_inner());
                        }
                        seen = told.run;
                        told.work.expect("a run is told with its work")
                    };
                    if index < work.threads {
                        // SAFETY: as `Kernel::run` says of its kernel and its pointers, which it keeps until every
                        // thread has finished: it waits for that below.
                        let kernel: extern "C" fn(*const *mut f32, *const *const f32, usize, usize) =
                            unsafe { std::mem::transmute(work.kernel) };
                        let next = unsafe { &*(work.next as *const std::sync::atomic::AtomicUsize) };
                        loop {
                            let first = next.fetch_add(work.batch, std::sync::atomic::Ordering::Relaxed);
                            if first >= work.whole {
                                break;
                            }
                            kernel(work.writes as _, work.reads as _, first, work.whole.min(first + work.batch));
                        }
                    }
                    let mut told = crew.told.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    told.left -= 1;
                    if told.left == 0 {
                        crew.done.notify_all();
                    }
                }
            });
        }
        crews.push((threads, cpus.to_vec(), crew.clone()));
        crew
    }

    /// A run's work given to the crew, and waited for: batches of points, each a whole number of eights, taken one
    /// after another by whichever thread is free. One run at a time.
    fn run(&self, work: Work) {
        static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut told = self.told.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        told.run += 1;
        told.work = Some(work);
        told.left = self.threads;
        self.wake.notify_all();
        while told.left > 0 {
            told = self.done.wait(told).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

impl Drop for Kernel {
    fn drop(&mut self) {
        // SAFETY: the mapping is this kernel's own, and nothing runs in it once the kernel is dropped.
        unsafe {
            munmap(self.memory, self.bytes.len());
        }
    }
}

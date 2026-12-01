//! The Ryzen 7 5800X. `lscpu` on this machine, 2026-11-18:
//!
//!     Architecture:                            x86_64
//!     CPU op-mode(s):                          32-bit, 64-bit
//!     Address sizes:                           48 bits physical, 48 bits virtual
//!     Byte Order:                              Little Endian
//!     CPU(s):                                  16
//!     On-line CPU(s) list:                     0-15
//!     Vendor ID:                               AuthenticAMD
//!     Model name:                              AMD Ryzen 7 5800X 8-Core Processor
//!     CPU family:                              25
//!     Model:                                   33
//!     Thread(s) per core:                      2
//!     Core(s) per socket:                      8
//!     Socket(s):                               1
//!     Stepping:                                0
//!     Microcode version:                       0xa20102e
//!     Frequency boost:                         enabled
//!     CPU(s) scaling MHz:                      52%
//!     CPU max MHz:                             4853.5850
//!     CPU min MHz:                             555.5310
//!     BogoMIPS:                                7585.68
//!     Flags:                                   fpu vme de pse tsc msr pae mce cx8 apic sep mtrr pge mca cmov pat pse36
//!                                              clflush mmx fxsr sse sse2 ht syscall nx mmxext fxsr_opt pdpe1gb rdtscp
//!                                              lm constant_tsc rep_good nopl xtopology nonstop_tsc cpuid extd_apicid
//!                                              aperfmperf rapl pni pclmulqdq monitor ssse3 fma cx16 sse4_1 sse4_2
//!                                              x2apic movbe popcnt aes xsave avx f16c rdrand lahf_lm cmp_legacy svm
//!                                              extapic cr8_legacy abm sse4a misalignsse 3dnowprefetch osvw ibs skinit
//!                                              wdt tce topoext perfctr_core perfctr_nb bpext perfctr_llc mwaitx cpb
//!                                              cat_l3 cdp_l3 hw_pstate ssbd mba ibrs ibpb stibp vmmcall fsgsbase bmi1
//!                                              avx2 smep bmi2 erms invpcid cqm rdt_a rdseed adx smap clflushopt clwb
//!                                              sha_ni xsaveopt xsavec xgetbv1 xsaves cqm_llc cqm_occup_llc
//!                                              cqm_mbm_total cqm_mbm_local user_shstk clzero irperf xsaveerptr rdpru
//!                                              wbnoinvd arat npt lbrv svm_lock nrip_save tsc_scale vmcb_clean
//!                                              flushbyasid decodeassists pausefilter pfthreshold avic v_vmsave_vmload
//!                                              vgif v_spec_ctrl umip pku ospke vaes vpclmulqdq rdpid overflow_recov
//!                                              succor smca fsrm debug_swap
//!     Virtualization:                          AMD-V
//!     L1d cache:                               256 KiB (8 instances)
//!     L1i cache:                               256 KiB (8 instances)
//!     L2 cache:                                4 MiB (8 instances)
//!     L3 cache:                                32 MiB (1 instance)
//!     NUMA node(s):                            1
//!     NUMA node0 CPU(s):                       0-15
//!     Vulnerability Gather data sampling:      Not affected
//!     Vulnerability Ghostwrite:                Not affected
//!     Vulnerability Indirect target selection: Not affected
//!     Vulnerability Itlb multihit:             Not affected
//!     Vulnerability L1tf:                      Not affected
//!     Vulnerability Mds:                       Not affected
//!     Vulnerability Meltdown:                  Not affected
//!     Vulnerability Mmio stale data:           Not affected
//!     Vulnerability Old microcode:             Not affected
//!     Vulnerability Reg file data sampling:    Not affected
//!     Vulnerability Retbleed:                  Not affected
//!     Vulnerability Spec rstack overflow:      Mitigation; Safe RET
//!     Vulnerability Spec store bypass:         Mitigation; Speculative Store Bypass disabled via prctl
//!     Vulnerability Spectre v1:                Mitigation; usercopy/swapgs barriers and __user pointer sanitization
//!     Vulnerability Spectre v2:                Mitigation; Retpolines; IBPB conditional; IBRS_FW; STIBP always-on; RSB
//!                                              filling; PBRSB-eIBRS Not affected; BHI Not affected
//!     Vulnerability Srbds:                     Not affected
//!     Vulnerability Tsa:                       Mitigation; Clear CPU buffers
//!     Vulnerability Tsx async abort:           Not affected
//!     Vulnerability Vmscape:                   Mitigation; IBPB before exit to userspace
//!
//! `lscpu -C`, for the shape of each cache:
//!
//!     NAME ONE-SIZE ALL-SIZE WAYS TYPE        LEVEL  SETS PHY-LINE COHERENCY-SIZE
//!     L1d       32K     256K    8 Data            1    64        1             64
//!     L1i       32K     256K    8 Instruction     1    64        1             64
//!     L2       512K       4M    8 Unified         2  1024        1             64
//!     L3        32M      32M   16 Unified         3 32768        1             64
//!
//! `/proc/meminfo`: `MemTotal: 32763544 kB`.
//!
//! What the tools do not report is read from the makers' documents in `references/`:
//!
//! - Registers: AMD64 Architecture Programmer's Manual (40332, rev 4.11), volume 1. "All 16 GPRs are 64 bits
//!   wide." "There are 32 YMM registers on processors that support AVX512 and 16 on processors that support
//!   AVX."
//! - Pipes: Software Optimization Guide for AMD Family 19h Processors (56665, rev 3.00), 2.10 and 2.11. The
//!   schedulers issue to "the four ALU pipes, one branch pipe, two store data pipes, three Address Generation
//!   Unit (AGU) pipes, and six FPU pipes". Of the six, "4 execution pipes (pipes 0 through 3)" compute, and
//!   stores and moves to the general registers "have 2 dedicated pipelines".
//! - Which pipe does what: the same guide, 2.11.1. Multiplies and FMA on pipes 0 and 1; adds on 2 and 3;
//!   divides and square roots on 1.
//! - Rates: its spreadsheet, `references/56665/19h_latencies.tsv`, for the forms on ymm registers. VADDPS and
//!   VSUBPS: latency 3, two a cycle. VMULPS: latency 3, two a cycle. VFMADD132PS, 213PS and 231PS: latency 4,
//!   two a cycle. VSQRTPS: latency 14, one in seven cycles. VDIVPS: latency 10, one in five cycles.
//!   VROUNDPS: latency 3, two a cycle. VCMPccPS and VBLENDVPS: latency 1, two a cycle.
//!
//! Not modelled yet: the physical register files and the windows of the out-of-order engine; the op cache; the
//! memory channels (`dmidecode` wants root); a rate for each instruction.

mod compile;

pub use compile::{BATCH, Kernel, LANES, Spent, cores_of_the_machine, written};

use super::{Capability, Format, Operation, Specific};
use crate::represent::Ready;

/// A level of cache, by its shape.
#[derive(Clone, Copy, Debug)]
pub struct Cache {
    pub ways: u32,
    pub sets: u32,
    /// Bytes in a line.
    pub line: u32,
}

impl Cache {
    /// The size of one, in bytes.
    pub fn bytes(self) -> u64 {
        self.ways as u64 * self.sets as u64 * self.line as u64
    }
}

/// The pipes of one core.
#[derive(Clone, Copy, Debug)]
pub struct Pipes {
    /// Integer arithmetic and logic.
    pub alu: u32,
    /// Address generation, for loads and stores.
    pub agu: u32,
    /// Branches, beside the one an ALU can take.
    pub branch: u32,
    /// Floating-point and vector execution: pipes 0 to 3.
    pub fp: u32,
    /// Floating-point stores, and moves to the general registers.
    pub fp_store: u32,
}

/// A family of instructions, by its flag in `lscpu`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extension {
    Avx,
    Avx2,
    Fma,
    F16c,
    Bmi1,
    Bmi2,
    Popcnt,
    Lzcnt,
    Movbe,
    Adx,
    Aes,
    Vaes,
    Pclmulqdq,
    Vpclmulqdq,
    Sha,
    Rdrand,
    Rdseed,
}

/// The CPU, in its own words.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// lscpu, "Model name".
    pub name: &'static str,
    /// lscpu, "Core(s) per socket", on one socket.
    pub cores: u32,
    /// lscpu, "Thread(s) per core".
    pub threads_per_core: u32,
    /// lscpu, "CPU max MHz": 4853.5850.
    pub max_mhz: u32,
    /// The guide, 2.10 and 2.11.
    pub pipes: Pipes,
    /// The guide's spreadsheet: the latency, in cycles, of each operation on ymm registers.
    pub ready: Ready,
    /// The manual, volume 1: general registers, of 64 bits, for each thread.
    pub general_registers: u32,
    /// The manual, volume 1: YMM registers, of 256 bits, for each thread.
    pub ymm_registers: u32,
    /// lscpu -C: for each core.
    pub l1_data: Cache,
    /// lscpu -C: for each core.
    pub l1_instructions: Cache,
    /// lscpu -C: for each core.
    pub l2: Cache,
    /// lscpu -C: one, shared by the cores.
    pub l3: Cache,
    /// /proc/meminfo, "MemTotal", in bytes: what the kernel has of the machine's memory.
    pub memory: u64,
    /// lscpu, "Flags": the families that compute. SSE to SSE4.2 are there too, under AVX's wider forms.
    pub extensions: &'static [Extension],
}

pub const MODEL: Model = Model {
    name: "AMD Ryzen 7 5800X 8-Core Processor",
    cores: 8,
    threads_per_core: 2,
    max_mhz: 4853,
    pipes: Pipes { alu: 4, agu: 3, branch: 1, fp: 4, fp_store: 2 },
    ready: Ready { add: 3, sub: 3, mul: 3, div: 10, sqrt: 14, floor: 3, fma: 4, above: 1, choose: 1 },
    general_registers: 16,
    ymm_registers: 16,
    l1_data: Cache { ways: 8, sets: 64, line: 64 },
    l1_instructions: Cache { ways: 8, sets: 64, line: 64 },
    l2: Cache { ways: 8, sets: 1024, line: 64 },
    l3: Cache { ways: 16, sets: 32768, line: 64 },
    memory: 32_763_544 * 1024,
    extensions: &[
        Extension::Avx,
        Extension::Avx2,
        Extension::Fma,
        Extension::F16c,
        Extension::Bmi1,
        Extension::Bmi2,
        Extension::Popcnt,
        Extension::Lzcnt,
        Extension::Movbe,
        Extension::Adx,
        Extension::Aes,
        Extension::Vaes,
        Extension::Pclmulqdq,
        Extension::Vpclmulqdq,
        Extension::Sha,
        Extension::Rdrand,
        Extension::Rdseed,
    ],
};

/// The bits of a YMM register.
const YMM_BITS: u32 = 256;

/// The formats a YMM register holds in lanes.
const LANE_FORMATS: [Format; 6] = [Format::F32, Format::F64, Format::I8, Format::I16, Format::I32, Format::I64];

/// A kind of capability, in the CPU's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Core,
    Thread,
    Alu,
    Agu,
    BranchUnit,
    FpPipe,
    FpStorePipe,
    GeneralRegister,
    Ymm,
    Lanes(Format),
    L1Data,
    L1Instructions,
    L2,
    L3,
    Memory,
    Extension(Extension),
}

impl Extension {
    fn name(self) -> &'static str {
        match self {
            Extension::Avx => "AVX",
            Extension::Avx2 => "AVX2",
            Extension::Fma => "FMA",
            Extension::F16c => "F16C",
            Extension::Bmi1 => "BMI1",
            Extension::Bmi2 => "BMI2",
            Extension::Popcnt => "POPCNT",
            Extension::Lzcnt => "LZCNT",
            Extension::Movbe => "MOVBE",
            Extension::Adx => "ADX",
            Extension::Aes => "AES",
            Extension::Vaes => "VAES",
            Extension::Pclmulqdq => "PCLMULQDQ",
            Extension::Vpclmulqdq => "VPCLMULQDQ",
            Extension::Sha => "SHA",
            Extension::Rdrand => "RDRAND",
            Extension::Rdseed => "RDSEED",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Extension::Avx => "256-bit registers, and floating-point arithmetic on them",
            Extension::Avx2 => "integer arithmetic on 256-bit registers; gathers; permutes",
            Extension::Fma => "a multiply and an add, rounded once",
            Extension::F16c => "half-precision floats to single precision and back",
            Extension::Bmi1 => "and-not, lowest set bit, trailing zeros",
            Extension::Bmi2 => "deposit, extract, a multiply that leaves the flags",
            Extension::Popcnt => "the count of set bits",
            Extension::Lzcnt => "the count of leading zeros; `abm` in the flags",
            Extension::Movbe => "loads and stores with the bytes reversed",
            Extension::Adx => "addition with carry on two carry chains at once",
            Extension::Aes => "a round of AES on 128 bits",
            Extension::Vaes => "rounds of AES on a 256-bit register",
            Extension::Pclmulqdq => "a product of 64-bit polynomials over two elements, without carries",
            Extension::Vpclmulqdq => "carry-less products on a 256-bit register",
            Extension::Sha => "rounds of SHA-1 and SHA-256; `sha_ni` in the flags",
            Extension::Rdrand => "random numbers from the chip",
            Extension::Rdseed => "seeds from the chip's own noise",
        }
    }

    fn operation(self) -> Operation {
        match self {
            Extension::Avx | Extension::Avx2 => Operation::Arithmetic,
            Extension::Fma => Operation::FusedMultiplyAdd,
            Extension::F16c => Operation::Convert,
            Extension::Bmi1 | Extension::Bmi2 | Extension::Popcnt | Extension::Lzcnt | Extension::Movbe => Operation::Bits,
            Extension::Adx => Operation::Carry,
            Extension::Aes | Extension::Vaes | Extension::Pclmulqdq | Extension::Vpclmulqdq | Extension::Sha => Operation::Cipher,
            Extension::Rdrand | Extension::Rdseed => Operation::Random,
        }
    }
}

impl Model {
    /// The model, as a list in the shared vocabulary.
    pub fn capabilities(&self) -> Vec<Capability> {
        use super::Kind::{Lanes, Operation as Op, Pipe, Register, Runner, Store};
        let own = Specific::Ryzen5800x;
        let row = |name: &str, description: String, kind, specific: Kind, units: u64| {
            Capability::new(name, description, kind, own(specific), units)
        };
        let cache = |c: Cache| format!("{} ways of {} sets, lines of {} bytes", c.ways, c.sets, c.line);
        let p = self.pipes;

        let mut list = vec![
            row("core", format!("a Zen 3 core, to {} MHz", self.max_mhz), Runner, Kind::Core, self.cores as u64),
            row(
                "thread",
                "a hardware thread: its own registers, a share of its core's pipes".into(),
                Runner,
                Kind::Thread,
                self.threads_per_core as u64,
            )
            .within(own(Kind::Core)),
            row(
                "general register",
                "an integer or an address".into(),
                Register { bits: 64 },
                Kind::GeneralRegister,
                self.general_registers as u64,
            )
            .within(own(Kind::Thread)),
            row("ymm register", "numbers of one kind, in lanes".into(), Register { bits: YMM_BITS }, Kind::Ymm, self.ymm_registers as u64)
                .within(own(Kind::Thread)),
        ];
        for format in LANE_FORMATS {
            list.push(
                row(
                    &format!("{} lanes", format.name()),
                    format!("{} bits a lane", format.bits()),
                    Lanes(format),
                    Kind::Lanes(format),
                    (YMM_BITS / format.bits()) as u64,
                )
                .within(own(Kind::Ymm)),
            );
        }
        let pipes = [
            ("ALU pipe", "integer arithmetic and logic; one multiplies, one divides", Kind::Alu, p.alu),
            ("AGU pipe", "the address of a load or a store", Kind::Agu, p.agu),
            ("branch pipe", "branches, beside the one an ALU can take", Kind::BranchUnit, p.branch),
            ("FP pipe", "vector and floating-point work: multiplies and FMA on two, adds on the other two", Kind::FpPipe, p.fp),
            ("FP store pipe", "vector stores, and moves to the general registers", Kind::FpStorePipe, p.fp_store),
        ];
        for (name, description, specific, units) in pipes {
            list.push(row(name, description.into(), Pipe, specific, units as u64).within(own(Kind::Core)));
        }
        let caches = [
            ("L1 data cache", Kind::L1Data, self.l1_data),
            ("L1 instruction cache", Kind::L1Instructions, self.l1_instructions),
            ("L2 cache", Kind::L2, self.l2),
        ];
        for (name, specific, c) in caches {
            list.push(row(name, cache(c), Store, specific, c.bytes()).within(own(Kind::Core)));
        }
        list.push(row("L3 cache", format!("{}; shared by the cores", cache(self.l3)), Store, Kind::L3, self.l3.bytes()));
        list.push(row("RAM", "the machine's memory, as the kernel has it".into(), Store, Kind::Memory, self.memory));
        for &extension in self.extensions {
            list.push(row(extension.name(), extension.description().into(), Op(extension.operation()), Kind::Extension(extension), 1));
        }
        list
    }
}

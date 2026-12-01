//! The RTX 3080. `nvidia-smi` on this machine, 2026-11-18:
//!
//!     Wed Nov 18 22:45:34 2026
//!     +-----------------------------------------------------------------------------------------+
//!     | NVIDIA-SMI 620.70.06              KMD Version: 620.70.06     CUDA UMD Version: 13.5     |
//!     +-----------------------------------------+------------------------+----------------------+
//!     | GPU  Name                 Persistence-M | Bus-Id          Disp.A | Volatile Uncorr. ECC |
//!     | Fan  Temp   Perf          Pwr:Usage/Cap |           Memory-Usage | GPU-Util  Compute M. |
//!     |                                         |                        |               MIG M. |
//!     |=========================================+========================+======================|
//!     |   0  NVIDIA GeForce RTX 3080        Off |   00000000:06:00.0  On |                  N/A |
//!     | 30%   36C    P8             24W /  320W |     221MiB /  10240MiB |      9%      Default |
//!     |                                         |                        |                  N/A |
//!     +-----------------------------------------+------------------------+----------------------+
//!
//! The table of processes under it is left out: it is what was running, not what the card is.
//!
//! `nvidia-smi` says little of what the card is. The CUDA driver says more: `cuDeviceGetAttribute`, asked for
//! every attribute `cuda.h` names, through `libcuda.so.1`. Of some 160, the ones the model takes:
//!
//!     COMPUTE_CAPABILITY_MAJOR                    8
//!     COMPUTE_CAPABILITY_MINOR                    6
//!     MULTIPROCESSOR_COUNT                       68  Number of multiprocessors on device
//!     WARP_SIZE                                  32  Warp size in threads
//!     MAX_THREADS_PER_MULTIPROCESSOR           1536  Maximum resident threads per multiprocessor
//!     MAX_REGISTERS_PER_MULTIPROCESSOR        65536  Maximum number of 32-bit registers available per multiprocessor
//!     MAX_SHARED_MEMORY_PER_MULTIPROCESSOR   102400  Maximum shared memory available per multiprocessor in bytes
//!     TOTAL_CONSTANT_MEMORY                   65536  Memory available on device for __constant__ variables, in bytes
//!     L2_CACHE_SIZE                         5242880  Size of L2 cache in bytes
//!     CLOCK_RATE                            1710000  Typical clock frequency in kilohertz
//!     MEMORY_CLOCK_RATE                     9501000  Peak memory clock frequency in kilohertz
//!     GLOBAL_MEMORY_BUS_WIDTH                   320  Global memory bus width in bits
//!     ASYNC_ENGINE_COUNT                          2  Number of asynchronous engines
//!     SINGLE_TO_DOUBLE_PRECISION_PERF_RATIO      64  Ratio of single precision performance to double precision
//!
//! and `cuDeviceTotalMem`: 10374217728 bytes, which is the 10240 MiB above less what the driver reserves.
//!
//! `nvidia-smi -q`, for the link to the machine:
//!
//!     GPU Link Info
//!         PCIe Generation
//!             Max                                    : 4
//!             Current                                : 1
//!         Link Width
//!             Max                                    : 16x
//!             Current                                : 16x
//!
//! What neither reports is read from NVIDIA's documents in `references/nvidia/`:
//!
//! - Registers a thread: the CUDA Programming Guide's table of technical specifications, for compute capability
//!   8.6. "Maximum number of 32-bit registers per thread: 255".
//! - Formats: PTX ISA 9.4, 5.2.1, the fundamental types. 8-bit integers and f16 are restricted to a few
//!   instructions (5.2.2), and are left out of the lanes below.
//! - Instruction families: PTX ISA 9.4, 9.7.1 to 9.7.3, by the instructions those sections list.
//! - Tensor cores: PTX ISA 9.4, 9.7.16, `mma`. The formats and the shapes below are those its notes
//!   allow on `sm_80` or higher and not only on something later than `sm_86`.
//!
//! Not known: how many tensor cores there are. No attribute and no document on the shelf says. They are there,
//! since the modes are, so the model has them as one or more to a multiprocessor. Not modelled: the size of a multiprocessor's L1; any rate. A rate is not reported by anything. It is measured.

mod compile;

pub use compile::{Kernel, LANES, TOLERANCE, card, start, written};

use super::{Capability, Format, Operation, Specific};
use crate::number::Count;

/// The link between the card and the machine.
#[derive(Clone, Copy, Debug)]
pub struct Pcie {
    /// The highest generation the link runs at. It idles at generation 1.
    pub generation: u32,
    /// How many lanes wide.
    pub width: u32,
}

/// A format the tensor cores multiply, with the largest shape for it.
#[derive(Clone, Copy, Debug)]
pub struct Tensor {
    pub format: Format,
    /// M, N, K: an M by K matrix times a K by N matrix, added to an M by N matrix.
    pub shape: (u32, u32, u32),
}

/// The card, in its own words.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// nvidia-smi, "Name".
    pub name: &'static str,
    /// The driver: COMPUTE_CAPABILITY_MAJOR and _MINOR.
    pub compute_capability: (u32, u32),
    /// The driver: MULTIPROCESSOR_COUNT.
    pub multiprocessors: u32,
    /// The driver: WARP_SIZE.
    pub warp_lanes: u32,
    /// The driver: MAX_THREADS_PER_MULTIPROCESSOR.
    pub threads_per_multiprocessor: u32,
    /// The driver: MAX_REGISTERS_PER_MULTIPROCESSOR. Each is 32 bits.
    pub registers_per_multiprocessor: u32,
    /// The Programming Guide, for compute capability 8.6.
    pub registers_per_thread: u32,
    /// The driver: MAX_SHARED_MEMORY_PER_MULTIPROCESSOR, in bytes.
    pub shared_memory_per_multiprocessor: u64,
    /// The driver: TOTAL_CONSTANT_MEMORY, in bytes.
    pub constant_memory: u64,
    /// The driver: L2_CACHE_SIZE, in bytes.
    pub l2_cache: u64,
    /// The driver: cuDeviceTotalMem, in bytes.
    pub memory: u64,
    /// The driver: CLOCK_RATE, in MHz.
    pub clock_mhz: u32,
    /// The driver: MEMORY_CLOCK_RATE, in MHz.
    pub memory_clock_mhz: u32,
    /// The driver: GLOBAL_MEMORY_BUS_WIDTH, in bits.
    pub memory_bus_bits: u32,
    /// The driver: ASYNC_ENGINE_COUNT.
    pub copy_engines: u32,
    /// The driver: SINGLE_TO_DOUBLE_PRECISION_PERF_RATIO.
    pub single_to_double: u32,
    /// nvidia-smi -q, "GPU Link Info".
    pub pcie: Pcie,
    /// PTX ISA 9.4, 9.7.16.
    pub tensor: &'static [Tensor],
}

pub const MODEL: Model = Model {
    name: "NVIDIA GeForce RTX 3080",
    compute_capability: (8, 6),
    multiprocessors: 68,
    warp_lanes: 32,
    threads_per_multiprocessor: 1536,
    registers_per_multiprocessor: 65536,
    registers_per_thread: 255,
    shared_memory_per_multiprocessor: 102_400,
    constant_memory: 65_536,
    l2_cache: 5_242_880,
    memory: 10_374_217_728,
    clock_mhz: 1710,
    memory_clock_mhz: 9501,
    memory_bus_bits: 320,
    copy_engines: 2,
    single_to_double: 64,
    pcie: Pcie { generation: 4, width: 16 },
    tensor: &[
        Tensor { format: Format::F16, shape: (16, 8, 16) },
        Tensor { format: Format::Bf16, shape: (16, 8, 16) },
        Tensor { format: Format::Tf32, shape: (16, 8, 8) },
        Tensor { format: Format::F64, shape: (8, 8, 4) },
        Tensor { format: Format::I8, shape: (16, 8, 32) },
        Tensor { format: Format::I4, shape: (16, 8, 64) },
        Tensor { format: Format::B1, shape: (16, 8, 256) },
    ],
};

/// The formats a warp's lanes hold, with every instruction open to them.
const LANE_FORMATS: [Format; 4] = [Format::F32, Format::F64, Format::I32, Format::I64];

/// A family of PTX instructions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// 9.7.1: add, sub, mul, mad, div, rem, min, max.
    Integer,
    /// 9.7.1: popc, clz, bfind, brev, bfe, bfi.
    Bits,
    /// 9.7.2: add.cc, addc, sub.cc, subc, mad.cc, madc.
    Carry,
    /// 9.7.3: add, sub, mul, div, sqrt, rsqrt, rcp, sin, cos, lg2, ex2.
    Float,
    /// 9.7.3: fma.
    Fma,
}

/// A kind of capability, in the card's own words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Multiprocessor,
    Warp,
    Lanes(Format),
    Register,
    SharedMemory,
    ConstantMemory,
    L2,
    Memory,
    Family(Family),
    TensorCore,
    Tensor(Format),
    Pcie,
    MemoryBus,
    CopyEngine,
}

impl Family {
    fn name(self) -> &'static str {
        match self {
            Family::Integer => "integer arithmetic",
            Family::Bits => "bit instructions",
            Family::Carry => "carry arithmetic",
            Family::Float => "floating-point arithmetic",
            Family::Fma => "fma",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Family::Integer => "add, sub, mul, mad, div, rem, min, max",
            Family::Bits => "popc, clz, bfind, brev, bfe, bfi",
            Family::Carry => "add.cc, addc, sub.cc, subc, mad.cc, madc",
            Family::Float => "add, sub, mul, div, sqrt, rsqrt, rcp, sin, cos, lg2, ex2",
            Family::Fma => "a multiply and an add, rounded once",
        }
    }

    fn operation(self) -> Operation {
        match self {
            Family::Integer | Family::Float => Operation::Arithmetic,
            Family::Bits => Operation::Bits,
            Family::Carry => Operation::Carry,
            Family::Fma => Operation::FusedMultiplyAdd,
        }
    }
}

impl Model {
    /// The model, as a list in the shared vocabulary.
    pub fn capabilities(&self) -> Vec<Capability> {
        use super::Kind::{Lanes, Link, Operation as Op, Pipe, Register, Runner, Store};
        let own = Specific::Rtx3080;
        let row = |name: &str, description: String, kind, specific: Kind, units: u64| {
            Capability::new(name, description, kind, own(specific), units)
        };
        let (major, minor) = self.compute_capability;

        let mut list = vec![
            row(
                "multiprocessor",
                format!("a streaming multiprocessor of compute capability {major}.{minor}, at {} MHz", self.clock_mhz),
                Runner,
                Kind::Multiprocessor,
                self.multiprocessors as u64,
            ),
            row(
                "warp",
                "threads that take each instruction together".into(),
                Runner,
                Kind::Warp,
                (self.threads_per_multiprocessor / self.warp_lanes) as u64,
            )
            .within(own(Kind::Multiprocessor)),
        ];
        for format in LANE_FORMATS {
            let description = match format {
                Format::F64 => format!("a thread a lane; at 1/{} of the rate of f32, by the driver", self.single_to_double),
                _ => "a thread a lane".into(),
            };
            list.push(
                row(&format!("{} lanes", format.name()), description, Lanes(format), Kind::Lanes(format), self.warp_lanes as u64)
                    .within(own(Kind::Warp)),
            );
        }
        list.push(
            row(
                "register",
                format!("shared out among the resident threads, {} a thread at most", self.registers_per_thread),
                Register { bits: 32 },
                Kind::Register,
                self.registers_per_multiprocessor as u64,
            )
            .within(own(Kind::Multiprocessor)),
        );
        list.push(
            row(
                "shared memory",
                "memory the threads of a block share".into(),
                Store,
                Kind::SharedMemory,
                self.shared_memory_per_multiprocessor,
            )
            .within(own(Kind::Multiprocessor)),
        );
        list.push(row("constant memory", "read-only to a kernel".into(), Store, Kind::ConstantMemory, self.constant_memory));
        list.push(row("L2 cache", "between the multiprocessors and the memory".into(), Store, Kind::L2, self.l2_cache));
        list.push(row("VRAM", "the card's own memory, less what the driver reserves".into(), Store, Kind::Memory, self.memory));
        for family in [Family::Integer, Family::Bits, Family::Carry, Family::Float, Family::Fma] {
            list.push(row(family.name(), family.description().into(), Op(family.operation()), Kind::Family(family), 1));
        }
        list.push(
            Capability::new(
                "tensor core",
                "multiplies small matrices; how many there are is not known",
                Pipe,
                own(Kind::TensorCore),
                Count::at_least(1),
            )
            .within(own(Kind::Multiprocessor)),
        );
        for tensor in self.tensor {
            let (m, n, k) = tensor.shape;
            list.push(
                row(
                    &format!("tensor {}", tensor.format.name()),
                    format!("matrices of {}, to {m} by {k} times {k} by {n}", tensor.format.name()),
                    Op(Operation::MatrixMultiply),
                    Kind::Tensor(tensor.format),
                    1,
                )
                .within(own(Kind::TensorCore)),
            );
        }
        list.push(row(
            "PCIe link",
            format!("to the machine: generation {}, {} lanes wide", self.pcie.generation, self.pcie.width),
            Link,
            Kind::Pcie,
            1,
        ));
        list.push(row(
            "memory bus",
            format!("to the card's memory: {} bits wide, to {} MHz", self.memory_bus_bits, self.memory_clock_mhz),
            Link,
            Kind::MemoryBus,
            1,
        ));
        list.push(row("copy engine", "copies memory while kernels run".into(), Link, Kind::CopyEngine, self.copy_engines as u64));
        list
    }
}

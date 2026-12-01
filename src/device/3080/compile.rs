//! The kernel: WGSL of our own (`wgsl.rs`), handed to wgpu, which has the card's driver compile it when its
//! pipeline is made. On this machine wgpu reaches the card through Vulkan.
//!
//! Each invocation is one point, and invocations come in workgroups of `GROUP`. An invocation reads its own point
//! of each input's run from one buffer on the card and writes what it gives at its own point of each run in
//! another. Each input is written up from where it lies and each value given is copied back to where it is
//! wanted. Any number of points is one dispatch: the workgroups are laid out in rows, as many to a row as
//! a dispatch allows, so a point is its row times a row's width, and its place in its row.
//!
//! WGSL does not promise IEEE's rounding as PTX's `.rn` did, so the card is held to the reference within a
//! tolerance (`device::Holding`). The card, wgpu and the driver are brought up once, by the first thing that
//! wants them, and every kernel is made on that one device.

use std::sync::OnceLock;
use std::time::Instant;

use super::{Family, Kind, MODEL};
use crate::arrow::{Arith, Arrow, Op};
use crate::device::Format;
use crate::device::Spent;
use crate::represent::Tolerance;

/// The capabilities any kernel uses, each tick it runs, beside the instruction families of its operations.
const USES: &[Kind] = &[Kind::Multiprocessor, Kind::Warp, Kind::Lanes(Format::F32), Kind::Register, Kind::Memory, Kind::Pcie];

/// How many f32s each of the card's operations may be from IEEE's answer (`device::Holding::Within`). Measured on
/// this machine, 2026-11-21, by `--edges`, over its edges and 65 536 numbers spread over every f32: away from
/// subnormals and NaNs, +, −, ×, fma and floor give IEEE's bits; sqrt is one f32 off at about one root in six;
/// a quotient is two off at most, once `wgsl.rs` keeps a divisor past 2¹²⁶ from making a subnormal reciprocal.
/// WGSL's own promise is not on the shelf; until it is, this is what was measured, and `--edges` holds it each
/// time it is run.
pub const TOLERANCE: Tolerance = Tolerance::IEEE.within(Arith::Div, 2).within(Arith::Sqrt, 1);

/// How many lanes a kernel computes at once: the threads of a warp.
pub const LANES: usize = MODEL.warp_lanes as usize;

/// How many invocations a workgroup is: eight warps.
const GROUP: usize = 8 * LANES;

/// The most workgroups a dispatch has along one side: wgpu's default limit, which every adapter meets.
const MOST_ALONG: usize = 65_535;

/// The card, as wgpu has it.
pub struct Card {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Whether the card can say when a pass begins and ends, and how many nanoseconds a tick of that is.
    pub timestamps: Option<f32>,
    /// What the adapter says it is.
    pub named: String,
}

/// The card, brought up the first time it is wanted.
pub fn card() -> Result<&'static Card, String> {
    static CARD: OnceLock<Result<Card, String>> = OnceLock::new();
    CARD.get_or_init(|| pollster::block_on(bring_up())).as_ref().map_err(Clone::clone)
}

async fn bring_up() -> Result<Card, String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })
        .await
        .map_err(|e| format!("no card to be had through wgpu: {e}"))?;
    let info = adapter.get_info();
    let timestamps = adapter.features() & wgpu::Features::TIMESTAMP_QUERY;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("wildbang"),
            required_features: timestamps,
            // As much as the adapter allows: a picture's runs are larger than wgpu's defaults.
            required_limits: adapter.limits(),
            ..Default::default()
        })
        .await
        .map_err(|e| format!("the card would not give a device: {e}"))?;
    let period = (!timestamps.is_empty()).then(|| queue.get_timestamp_period());
    Ok(Card { device, queue, timestamps: period, named: format!("{} ({:?}, {})", info.name, info.backend, info.driver_info) })
}

/// Bring the card up, if nothing has yet.
pub fn start() -> Result<(), String> {
    card().map(|_| ())
}

/// What the 3080 is given for an arrow: its WGSL, as we write it; what the card's driver makes of it is its own.
pub fn written(arrow: &Arrow, branch: usize) -> String {
    kernel_text(arrow, branch).0
}

/// The kernel's WGSL for an arrow: a run of f32s for each input in `given`, a point each, the runs one after
/// another and `stride` apart; and so for each value given, in `gave`.
fn kernel_text(arrow: &Arrow, branch: usize) -> (String, usize) {
    let said = crate::wgsl::said_branching(
        arrow,
        |k| match k {
            0 => "given[point]".into(),
            k => format!("given[{k}u * shape.stride + point]"),
        },
        "shape.zero",
        branch,
    );
    let mut text = String::new();
    text += "struct Shape { stride: u32, width: u32, zero: u32, unused: u32 }\n\n";
    text += "@group(0) @binding(0) var<storage, read> given: array<f32>;\n";
    text += "@group(0) @binding(1) var<storage, read_write> gave: array<f32>;\n";
    text += "@group(0) @binding(2) var<uniform> shape: Shape;\n\n";
    text += &format!("@compute @workgroup_size({GROUP})\n");
    text += "fn bang(@builtin(global_invocation_id) id: vec3<u32>) {\n";
    text += "    let point = id.y * shape.width + id.x;\n";
    text += &said.lines;
    for (j, output) in said.outputs.iter().enumerate() {
        text += &match j {
            0 => format!("    gave[point] = {output};\n"),
            j => format!("    gave[{j}u * shape.stride + point] = {output};\n"),
        };
    }
    text += "}\n";
    (text, said.statements + said.outputs.len())
}

/// The buffers a kernel runs over, made for so many points.
struct Room {
    points: usize,
    given: wgpu::Buffer,
    gave: wgpu::Buffer,
    back: wgpu::Buffer,
    shape: wgpu::Buffer,
    group: wgpu::BindGroup,
}

/// A kernel made on the card, with the buffers it reads from and writes to.
pub struct Kernel {
    pipeline: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    /// How many inputs it takes, and how many values it gives.
    inputs: usize,
    outputs: usize,
    room: Option<Room>,
    /// When a pass began and ended, where the card can say.
    times: Option<(wgpu::QuerySet, wgpu::Buffer, wgpu::Buffer)>,
    /// How many statements its WGSL is: every `let`, and every value written.
    pub instructions: usize,
    /// The capabilities it uses, each tick it runs.
    pub uses: Vec<Kind>,
    /// How the last run's time divided: the dispatch itself, and the numbers moved to the card and back.
    pub spent: Spent,
}

impl Kernel {
    /// Write an arrow's WGSL and make it on the card.
    /// A kernel for an arrow, branching on what is wanted only under a truth or not (`wgsl::said_branching`).
    pub fn tuned(arrow: &Arrow, branch: usize) -> Result<Kernel, String> {
        let card = card()?;
        let device = &card.device;
        let (text, instructions) = kernel_text(arrow, branch);
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bang"),
            source: wgpu::ShaderSource::Wgsl(text.as_str().into()),
        });
        let storage = |binding, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bang"),
            entries: &[
                storage(0, true),
                storage(1, false),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bang"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("bang"),
            layout: Some(&pipeline_layout),
            module: &module,
            entry_point: Some("bang"),
            compilation_options: Default::default(),
            cache: None,
        });
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(format!("the card refused the kernel: {error}"));
        }
        let times = card.timestamps.map(|_| {
            let set = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("bang"), ty: wgpu::QueryType::Timestamp, count: 2 });
            let buffer =
                |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("times"), size: 16, usage, mapped_at_creation: false });
            (
                set,
                buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
                buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
            )
        });
        let mut uses = USES.to_vec();
        if arrow.ops().any(|(_, op)| !matches!(op, Op::Constant(_) | Op::Arith(Arith::Fma, _))) {
            uses.push(Kind::Family(Family::Float));
        }
        if arrow.ops().any(|(_, op)| matches!(op, Op::Arith(Arith::Fma, _))) {
            uses.push(Kind::Family(Family::Fma));
        }
        Ok(Kernel {
            pipeline,
            layout,
            inputs: arrow.inputs().len(),
            outputs: arrow.outputs().len(),
            room: None,
            times,
            instructions,
            uses,
            spent: Spent::default(),
        })
    }

    /// Buffers for so many points, made where those there are too few.
    fn room_for(&mut self, device: &wgpu::Device, points: usize) -> (usize, usize) {
        let groups = points.div_ceil(GROUP).max(1);
        let along = groups.min(MOST_ALONG);
        let rows = groups.div_ceil(along);
        let stride = along * rows * GROUP;
        if self.room.as_ref().is_none_or(|room| room.points < stride) {
            let buffer = |label, size: usize, usage| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: size.max(4) as u64,
                    usage,
                    mapped_at_creation: false,
                })
            };
            use wgpu::BufferUsages as B;
            let given = buffer("given", 4 * stride * self.inputs, B::STORAGE | B::COPY_DST);
            let gave = buffer("gave", 4 * stride * self.outputs, B::STORAGE | B::COPY_SRC);
            let back = buffer("back", 4 * stride * self.outputs, B::MAP_READ | B::COPY_DST);
            let shape = buffer("shape", 16, B::UNIFORM | B::COPY_DST);
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bang"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: given.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: gave.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 2, resource: shape.as_entire_binding() },
                ],
            });
            self.room = Some(Room { points: stride, given, gave, back, shape, group });
        }
        (along, rows)
    }

    /// Run it on some points, in one dispatch: for each input, its value at every point. There may be
    /// invocations past the last point, whose places in the buffers are there for them and are never read back.
    /// What it gives: for each value, that value at every point. A kernel that takes no inputs is run at a warp
    /// of points.
    pub fn run(&mut self, inputs: &[Vec<f32>]) -> Result<Vec<Vec<f32>>, String> {
        let points = inputs.first().map_or(LANES, Vec::len);
        if inputs.len() != self.inputs || inputs.iter().any(|input| input.len() != points) {
            return Err(format!("the kernel takes {} inputs, each at as many points as the others", self.inputs));
        }
        let card = card()?;
        let (device, queue) = (&card.device, &card.queue);
        let started = Instant::now();
        let (along, rows) = self.room_for(device, points);
        let room = self.room.as_ref().expect("made above");
        let stride = room.points;
        let shape = [stride as u32, (along * GROUP) as u32, 0, 0];
        queue.write_buffer(&room.shape, 0, bytemuck::cast_slice(&shape));
        for (k, input) in inputs.iter().enumerate() {
            queue.write_buffer(&room.given, (4 * k * stride) as u64, bytemuck::cast_slice(input));
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let writes = self.times.as_ref().map(|(set, _, _)| wgpu::ComputePassTimestampWrites {
                query_set: set,
                beginning_of_pass_write_index: Some(0),
                end_of_pass_write_index: Some(1),
            });
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some("bang"), timestamp_writes: writes });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &room.group, &[]);
            pass.dispatch_workgroups(along as u32, rows as u32, 1);
        }
        for j in 0..self.outputs {
            let at = (4 * j * stride) as u64;
            encoder.copy_buffer_to_buffer(&room.gave, at, &room.back, at, (4 * points) as u64);
        }
        if let Some((set, resolve, read)) = &self.times {
            encoder.resolve_query_set(set, 0..2, resolve, 0);
            encoder.copy_buffer_to_buffer(resolve, 0, read, 0, 16);
        }
        queue.submit([encoder.finish()]);
        let back = room.back.slice(..);
        back.map_async(wgpu::MapMode::Read, |_| {});
        if let Some((_, _, read)) = &self.times {
            read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        }
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("waiting on the card: {e}"))?;
        let gave = {
            let view = back.get_mapped_range().map_err(|e| format!("reading what the card gave: {e}"))?;
            let all: &[f32] = bytemuck::cast_slice(&view);
            (0..self.outputs).map(|j| all[j * stride..j * stride + points].to_vec()).collect()
        };
        room.back.unmap();
        let elapsed = started.elapsed();
        self.spent.kernel = match (&self.times, card.timestamps) {
            (Some((_, _, read)), Some(period)) => {
                let ticks: [u64; 2] = {
                    let view = read.slice(..).get_mapped_range().map_err(|e| format!("reading the card's times: {e}"))?;
                    bytemuck::cast_slice::<u8, u64>(&view).try_into().expect("two times")
                };
                read.unmap();
                let nanoseconds = ticks[1].saturating_sub(ticks[0]) as f64 * period as f64;
                std::time::Duration::from_nanos(nanoseconds as u64).min(elapsed)
            }
            // A card that cannot say has its whole run counted as moving numbers, which is the larger part.
            _ => std::time::Duration::ZERO,
        };
        self.spent.moving = elapsed - self.spent.kernel;
        Ok(gave)
    }
}

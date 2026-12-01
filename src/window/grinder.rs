//! The grinder: frameless drawing. A frame need not wait for every ray to end: each pixel keeps its walk where it
//! got to, in the card's own memory, and every frame takes each a few turns further. The window shows what each
//! pixel has, so a frame takes as long as its budget of turns, not as long as its slowest ray, and a ray that needs
//! many turns settles over a few frames while the rest are already there. Nothing crosses to the CPU but the eye.
//!
//! What a pixel shows while its ray is on its way is a matter for the eye (maud's: what it cannot tell apart, about
//! 4/255 or 8/255 of a colour): held, the last colour its ray came to, so a moving eye sees the picture lag; or not
//! held, what its walk would come to if it ended where it is now. The eye moving gives a new epoch: a pixel whose
//! ray has ended starts again from the eye as it is; one whose ray is on its way runs on to its end, is shown, and
//! then starts again (streaming: every pixel samples the eye at its own pace, and a long ray is never starved by a
//! moving eye), or, restarting, starts again at once.
//!
//! On the card: for each pixel its walk's state (the numbers a walk carries), the epoch it was started in, and the
//! colour it shows, packed in four bytes. A compute pass grinds; a render pass shows. The walk is its three arrows
//! (start, step, finish), each a function, the step taken until the walk has ended or the frame's turns are spent.

use crate::walk::{Arrows, EYE, Eye};

/// The grind's numbers, as the card reads them: the eye's, the picture's width and height, the zero, and the knobs
/// (the turns a frame, the epoch, whether a pixel holds its colour while its ray is on its way).
const UNIFORM: u64 = 112;

/// A walk's compute shader: its three arrows, and the grind.
fn shader(arrows: &Arrows) -> String {
    let width = arrows.start.outputs().len();
    let zero = "grind.zero.x";
    let mut text = String::new();
    text += "struct Grind { eye: array<vec4<f32>, 4>, size: vec4<f32>, zero: vec4<u32>, knobs: vec4<u32> }\n";
    text += "@group(0) @binding(0) var<uniform> grind: Grind;\n";
    text += "@group(0) @binding(1) var<storage, read_write> states: array<f32>;\n";
    text += "@group(0) @binding(2) var<storage, read_write> epochs: array<u32>;\n";
    text += "@group(0) @binding(3) var<storage, read_write> shown: array<u32>;\n\n";
    let state = format!("array<f32, {width}>");
    let gives = |outputs: &[String]| outputs.join(", ");
    let start = crate::wgsl::said(
        &arrows.start,
        |k| match k {
            0 => "x".into(),
            1 => "y".into(),
            k => format!("grind.eye[{}][{}]", (k - 2) / 4, (k - 2) % 4),
        },
        zero,
    );
    text += &format!("fn start(x: f32, y: f32) -> {state} {{\n{}    return {state}({});\n}}\n\n", start.lines, gives(&start.outputs));
    // A step reads its state, and after it what the frame says after the eye: the moment, where the space says t.
    let stepped = |k: usize| match k < width {
        true => format!("s[{k}]"),
        false => format!("grind.eye[{}][{}]", (k - width + EYE.len()) / 4, (k - width + EYE.len()) % 4),
    };
    let step = crate::wgsl::said(&arrows.step, stepped, zero);
    text += &format!("fn step(s: {state}) -> {state} {{\n{}    return {state}({});\n}}\n\n", step.lines, gives(&step.outputs));
    let finish = crate::wgsl::said(&arrows.finish, |k| format!("s[{k}]"), zero);
    text += &format!("fn finish(s: {state}) -> vec3<f32> {{\n{}    return vec3<f32>({});\n}}\n\n", finish.lines, gives(&finish.outputs));
    text += "@compute @workgroup_size(8, 8)\nfn grinds(@builtin(global_invocation_id) id: vec3<u32>) {\n";
    text += "    let w = u32(grind.size.x);\n    let h = u32(grind.size.y);\n";
    text += "    if (id.x >= w || id.y >= h) { return; }\n";
    text += "    let p = id.y * w + id.x;\n";
    text += &format!("    let base = p * {width}u;\n");
    text += &format!("    var s: {state};\n");
    // A pixel starts again from the eye as it is now where its epoch is old and its ray has ended (streaming: a ray
    // on its way when the eye moves runs on to its end, is shown, and then starts again), or at once where it
    // restarts (knobs.w), or where it was never started.
    text += &format!("    let ended_before = states[base + {}u] > 0.5;\n", arrows.ended);
    text += "    if (epochs[p] != grind.knobs.y && (ended_before || grind.knobs.w != 0u || epochs[p] == 0u)) {\n";
    text += "        s = start((f32(id.x) + 0.5) / grind.size.x, (f32(id.y) + 0.5) / grind.size.y);\n";
    text += "        epochs[p] = grind.knobs.y;\n";
    text += &format!("    }} else {{\n        for (var k = 0u; k < {width}u; k++) {{ s[k] = states[base + k]; }}\n    }}\n");
    text += &format!(
        "    for (var turn = 0u; turn < grind.knobs.x; turn++) {{\n        if (s[{e}] > 0.5) {{ break; }}\n        s = step(s);\n    }}\n",
        e = arrows.ended
    );
    text += &format!("    for (var k = 0u; k < {width}u; k++) {{ states[base + k] = s[k]; }}\n");
    text += &format!("    if (s[{}] > 0.5 || grind.knobs.z == 0u) {{\n", arrows.ended);
    text += "        shown[p] = pack4x8unorm(vec4<f32>(clamp(finish(s), vec3<f32>(0.0), vec3<f32>(1.0)), 1.0));\n    }\n}\n";
    text
}

/// The shader that shows what each pixel has.
const SHOWN: &str = "struct Grind { eye: array<vec4<f32>, 4>, size: vec4<f32>, zero: vec4<u32>, knobs: vec4<u32> }
@group(0) @binding(0) var<uniform> grind: Grind;
@group(0) @binding(1) var<storage, read> shown: array<u32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let w = u32(grind.size.x);
    return unpack4x8unorm(shown[u32(p.y) * w + u32(p.x)]);
}
";

/// The grinder's knobs and what it keeps on the card.
pub(super) struct Grinder {
    /// The turns a frame takes each pixel's walk at most; whether a pixel holds its colour while its ray is on its
    /// way; and whether a ray on its way when the eye moves starts again at once, or runs on to its end first
    /// (streaming).
    pub turns: u32,
    pub hold: bool,
    pub restart: bool,
    /// Whether the turns a frame follow the frame's time (`paced`), and how many frames are left before they may
    /// grow again.
    pub auto: bool,
    calm: u32,
    epoch: u32,
    /// The eye, the moment and the walk the pixels' walks were started from, and the picture's size and a walk's width the
    /// buffers were made for.
    from: Option<(Vec<u32>, (usize, usize))>,
    made: (u32, u32, usize),
    uniform: wgpu::Buffer,
    buffers: Option<[wgpu::Buffer; 3]>,
    compute_layout: wgpu::BindGroupLayout,
    show_layout: wgpu::BindGroupLayout,
    computes: std::collections::HashMap<(usize, usize), wgpu::ComputePipeline>,
    show: Option<wgpu::RenderPipeline>,
}

impl Grinder {
    pub(super) fn new(device: &wgpu::Device) -> Grinder {
        let entry = |binding, ty, visibility| wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None };
        let uniform = wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None };
        let storage = |read_only| wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let compute = wgpu::ShaderStages::COMPUTE;
        let compute_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("grind"),
            entries: &[
                entry(0, uniform, compute),
                entry(1, storage(false), compute),
                entry(2, storage(false), compute),
                entry(3, storage(false), compute),
            ],
        });
        let fragment = wgpu::ShaderStages::FRAGMENT;
        let show_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shown"),
            entries: &[entry(0, uniform, fragment), entry(1, storage(true), fragment)],
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("grind"),
            size: UNIFORM,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Grinder {
            turns: 8,
            hold: true,
            restart: false,
            auto: true,
            calm: 0,
            epoch: 1,
            from: None,
            made: (0, 0, 0),
            uniform,
            buffers: None,
            compute_layout,
            show_layout,
            computes: std::collections::HashMap::new(),
            show: None,
        }
    }

    /// The turns a frame paced by the frame's time, where they follow it: a frame later than a sixtieth of a second
    /// by a quarter halves them and lets them rest a while; otherwise, every so many frames, they grow by a quarter,
    /// never past the walk's own bound, where grinding is drawing whole. Steps up gently, down at once: what the
    /// card can grind in a frame, found without asking it.
    pub(super) fn paced(&mut self, seconds: f32, bound: usize) {
        if !self.auto {
            return;
        }
        let bound = bound.max(1) as u32;
        if seconds > 1.25 / 60.0 {
            self.turns = (self.turns / 2).max(1);
            self.calm = 30;
        } else if self.calm > 0 {
            self.calm -= 1;
        } else {
            self.turns = (self.turns + self.turns / 4 + 1).min(bound);
            self.calm = 10;
        }
        self.turns = self.turns.min(bound);
    }

    /// The compute pipeline for a walk, made if it has not been.
    fn compute(&mut self, device: &wgpu::Device, walk: (usize, usize), arrows: &Arrows) -> Result<(), String> {
        if self.computes.contains_key(&walk) {
            return Ok(());
        }
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("grind"),
            source: wgpu::ShaderSource::Wgsl(shader(arrows).into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("grind"),
            bind_group_layouts: &[Some(&self.compute_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("grind"),
            layout: Some(&layout),
            module: &module,
            entry_point: Some("grinds"),
            compilation_options: Default::default(),
            cache: None,
        });
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(format!("the card refused the grinder: {error}"));
        }
        self.computes.insert(walk, pipeline);
        Ok(())
    }

    /// The pipeline that shows the pixels, made once for a format.
    fn show(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        if self.show.is_some() {
            return;
        }
        let module = device
            .create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("shown"), source: wgpu::ShaderSource::Wgsl(SHOWN.into()) });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shown"),
            bind_group_layouts: &[Some(&self.show_layout)],
            immediate_size: 0,
        });
        self.show = Some(device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shown"),
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        }));
    }

    /// The buffers for a picture of a size and a walk of a width, made again where either changed; every pixel
    /// starts again then.
    fn buffers(&mut self, device: &wgpu::Device, width: u32, height: u32, carried: usize) {
        if self.buffers.is_some() && self.made == (width, height, carried) {
            return;
        }
        let pixels = (width as u64) * (height as u64);
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        self.buffers = Some([buffer("states", pixels * 4 * carried as u64), buffer("epochs", pixels * 4), buffer("shown", pixels * 4)]);
        self.made = (width, height, carried);
        self.epoch = self.epoch.wrapping_add(1).max(1);
    }

    /// A frame ground and shown: where the eye or the walk changed, every pixel starts again; each pixel's walk taken
    /// at most `turns` further; what each has drawn into the view.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn frame(
        &mut self, device: &wgpu::Device, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView,
        format: wgpu::TextureFormat, walk: (usize, usize), arrows: &Arrows, eye: &Eye<f32>, frame: &[f32], width: u32, height: u32,
    ) -> Result<(), String> {
        self.compute(device, walk, arrows)?;
        self.show(device, format);
        self.buffers(device, width, height, arrows.start.outputs().len());
        let numbers: Vec<u32> = eye.numbers().iter().chain(frame).map(|n| n.to_bits()).collect();
        if self.from.as_ref().is_none_or(|(from, walked)| *from != numbers || *walked != walk) {
            self.from = Some((numbers.clone(), walk));
            self.epoch = self.epoch.wrapping_add(1).max(1);
        }
        let mut words = [0u32; 28];
        words[..numbers.len()].copy_from_slice(&numbers);
        (words[16], words[17]) = ((width as f32).to_bits(), (height as f32).to_bits());
        (words[24], words[25], words[26], words[27]) = (self.turns, self.epoch, self.hold as u32, self.restart as u32);
        queue.write_buffer(&self.uniform, 0, bytemuck::cast_slice(&words));
        let [states, epochs, shown] = self.buffers.as_ref().expect("made above");
        let ground = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("grind"),
            layout: &self.compute_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: states.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 2, resource: epochs.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 3, resource: shown.as_entire_binding() },
            ],
        });
        let seen = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shown"),
            layout: &self.show_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: shown.as_entire_binding() },
            ],
        });
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&self.computes[&walk]);
            pass.set_bind_group(0, &ground, &[]);
            pass.dispatch_workgroups(width.div_ceil(8), height.div_ceil(8), 1);
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shown"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(self.show.as_ref().expect("made above"));
        pass.set_bind_group(0, &seen, &[]);
        pass.draw(0..3, 0..1);
        Ok(())
    }

    /// The colours shown, read back from the card: four bytes a pixel, red, green, blue and a fourth.
    pub(super) fn shown(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<Vec<u8>, String> {
        let [_, _, shown] = self.buffers.as_ref().ok_or("nothing ground yet")?;
        let back = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("shown back"),
            size: shown.size(),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(shown, 0, &back, 0, shown.size());
        queue.submit([encoder.finish()]);
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
        let bytes = back.slice(..).get_mapped_range().map_err(|e| e.to_string())?.to_vec();
        Ok(bytes)
    }
}

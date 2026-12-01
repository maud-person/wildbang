//! The drawer: a walk's one arrow as a fragment shader, its step a loop, and the pipeline and frame that draw it.

use crate::walk::Arrows;

/// The fragment shader of a walk: its one arrow, the step a repeat, as `Narrowed` leaves it for a chip that loops
/// (`Arrows::looped_for_a_chip`), said in WGSL with its loop (`wgsl::said`); the point and the eye its inputs.
pub(super) fn shader(arrows: &Arrows) -> Result<String, String> {
    let walk = arrows.looped_for_a_chip()?;
    let zero = "frame.zero.x";
    let mut text = String::new();
    text += "struct Frame { eye: array<vec4<f32>, 4>, size: vec4<f32>, zero: vec4<u32> }\n";
    text += "@group(0) @binding(0) var<uniform> frame: Frame;\n\n";
    text += "@vertex\nfn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {\n";
    text += "    let x = f32(i32(i & 1u) * 4 - 1);\n    let y = f32(i32(i >> 1u) * 4 - 1);\n";
    text += "    return vec4<f32>(x, y, 0.0, 1.0);\n}\n\n";
    // The walk's inputs: a point of the picture, and the eye's numbers from the frame.
    let said = crate::wgsl::said(
        &walk,
        |k| match k {
            0 => "x".into(),
            1 => "y".into(),
            k => format!("frame.eye[{}][{}]", (k - 2) / 4, (k - 2) % 4),
        },
        zero,
    );
    text += "@fragment\nfn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {\n";
    text += "    let x = p.x / frame.size.x;\n    let y = p.y / frame.size.y;\n";
    text += &said.lines;
    text += &format!("    return vec4<f32>({}, 1.0);\n}}\n", said.outputs.join(", "));
    Ok(text)
}

/// What a walk's picture is drawn with: a buffer of the frame's numbers (the eye's and the moment, sixteen at most,
/// then the picture's width and height, then the zero the card reads), a bind group of it, and the layout of a pipeline that reads it. One for the
/// window and for its check alike.
pub(super) struct Drawer {
    layout: wgpu::PipelineLayout,
    frame: wgpu::Buffer,
    group: wgpu::BindGroup,
}

impl Drawer {
    pub(super) fn new(device: &wgpu::Device) -> Drawer {
        let entries = [wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        }];
        let bind = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("frame"), entries: &entries });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("walk"),
            bind_group_layouts: &[Some(&bind)],
            immediate_size: 0,
        });
        let frame = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame"),
            size: 96,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame"),
            layout: &bind,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: frame.as_entire_binding() }],
        });
        Drawer { layout, frame, group }
    }

    /// The pipeline that draws a walk's arrows into a picture of this format. `Err` where the card refuses it.
    pub(super) fn pipeline(
        &self, device: &wgpu::Device, format: wgpu::TextureFormat, arrows: &Arrows,
    ) -> Result<wgpu::RenderPipeline, String> {
        let text = shader(arrows)?;
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("walk"),
            source: wgpu::ShaderSource::Wgsl(text.as_str().into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("walk"),
            layout: Some(&self.layout),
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
        });
        match pollster::block_on(scope.pop()) {
            Some(error) => Err(format!("the card refused the walk's shader: {error}")),
            None => Ok(pipeline),
        }
    }

    /// The frame's numbers written: the eye a walk's start takes, what the frame says after it (`walk::frame`: the
    /// moment, where the space says t), which lies in the eye's last four, and the picture's width and height.
    pub(super) fn frame(&self, queue: &wgpu::Queue, eye: &crate::walk::Eye<f32>, frame: &[f32], width: f32, height: f32) {
        let numbers = eye.numbers();
        let mut words = [0u32; 24];
        for (k, n) in numbers.iter().chain(frame).enumerate() {
            words[k] = n.to_bits();
        }
        (words[16], words[17]) = (width.to_bits(), height.to_bits());
        queue.write_buffer(&self.frame, 0, bytemuck::cast_slice(&words));
    }

    /// One triangle that covers the picture, drawn by a pipeline into a view.
    pub(super) fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, pipeline: &wgpu::RenderPipeline) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("walk"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

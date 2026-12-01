//! A page over the walk: the walk's picture dimmed by a veil, and over it a page of `read`, its quads drawn from
//! the atlas of its glyphs, each blended over what is beneath by its coverage, as `read::page::composite` blends
//! them, so that at the zoom the page was set for the window draws the reference's picture. A quad's corner is put
//! on the nearest whole point, a half upward, on both sides alike (WGSL's `round` takes a half to the even).
//!
//! The pipelines are made once; a page is taken (its atlas and its quads) whenever what is shown changes.

use super::sight::Sight;
use crate::read::Reading;

/// How dark the veil over the walk is.
const VEIL: f32 = 0.55;

/// The overlay's shader: a veil over the whole window, and quads of the page.
const SHADER: &str = "
struct View { pan: vec2<f32>, zoom: f32, veil: f32, screen: vec2<f32>, unused: vec2<f32> }
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var filtered: sampler;

@vertex
fn veil_vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let x = f32(i32(i & 1u) * 4 - 1);
    let y = f32(i32(i >> 1u) * 4 - 1);
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn veil_fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, view.veil);
}

struct Out { @builtin(position) p: vec4<f32>, @location(0) uv: vec2<f32>, @location(1) colour: vec3<f32> }

@vertex
fn quad_vs(@builtin(vertex_index) i: u32, @location(0) place: vec4<f32>, @location(1) cut: vec4<f32>, @location(2) colour: vec4<f32>) -> Out {
    // Two triangles: corners 0 1 2, 2 1 3, as (x, y) of 0 or 1.
    let k = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u)[i];
    let corner = vec2<f32>(f32(k & 1u), f32(k >> 1u));
    let origin = floor((place.xy - view.pan) * view.zoom + view.screen * 0.5 + 0.5);
    let point = origin + corner * place.zw * view.zoom;
    var out: Out;
    out.p = vec4<f32>(point.x / view.screen.x * 2.0 - 1.0, 1.0 - point.y / view.screen.y * 2.0, 0.0, 1.0);
    out.uv = cut.xy + corner * cut.zw;
    out.colour = colour.rgb;
    return out;
}

@fragment
fn quad_fs(in: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(in.colour, textureSample(atlas, filtered, in.uv).r);
}
";

/// What the card holds to draw a page: the pipelines, the view's numbers, and the page taken, if one is.
pub(super) struct Overlay {
    veil: wgpu::RenderPipeline,
    quads: wgpu::RenderPipeline,
    bind: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    view: wgpu::Buffer,
    taken: Option<Taken>,
}

/// A page on the card: its atlas bound with the view, its quads, and what it was taken for.
struct Taken {
    group: wgpu::BindGroup,
    instances: wgpu::Buffer,
    count: u32,
    of: (super::reader::Mode, u64),
}

impl Overlay {
    /// The overlay's pipelines, made for a picture of a format.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Overlay {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("atlas"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let view = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("view"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty, count: None };
        let bind = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("page"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                ),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(2, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("page"),
            bind_group_layouts: &[Some(&bind)],
            immediate_size: 0,
        });
        let module = device
            .create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("page"), source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        let pipeline = |vs: &str, fs: &str, buffers: &[Option<wgpu::VertexBufferLayout>]| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("page"),
                layout: Some(&layout),
                vertex: wgpu::VertexState { module: &module, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let veil = pipeline("veil_vs", "veil_fs", &[]);
        let quads = pipeline(
            "quad_vs",
            "quad_fs",
            &[Some(wgpu::VertexBufferLayout { array_stride: 48, step_mode: wgpu::VertexStepMode::Instance, attributes: &attributes })],
        );
        Overlay { veil, quads, bind, sampler, view, taken: None }
    }

    /// Whether the page taken is the one shown in a mode at a count of changes.
    pub fn holds(&self, of: (super::reader::Mode, u64)) -> bool {
        self.taken.as_ref().is_some_and(|t| t.of == of)
    }

    /// A page taken onto the card: its atlas, and its quads; for what it is shown in.
    pub fn take(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, reading: &Reading, of: (super::reader::Mode, u64)) {
        let atlas = &reading.atlas;
        let size = wgpu::Extent3d { width: atlas.width, height: atlas.height, depth_or_array_layers: 1 };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("atlas"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            texture.as_image_copy(),
            &atlas.bytes,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(atlas.width), rows_per_image: Some(atlas.height) },
            size,
        );
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("page"),
            layout: &self.bind,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.view.as_entire_binding() },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&texture.create_view(&Default::default())),
                },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        let (w, h) = (atlas.width as f32, atlas.height as f32);
        let words: Vec<f32> = reading
            .quads
            .iter()
            .flat_map(|q| {
                let [x, y, fw, fh] = q.from.map(|v| v as f32);
                let [r, g, b] = q.colour;
                q.at.into_iter().chain([x / w, y / h, fw / w, fh / h]).chain([r, g, b, 1.0])
            })
            .collect();
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("quads"),
            size: (words.len() * 4).max(48) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        queue.write_buffer(&instances, 0, bytemuck::cast_slice(&words));
        self.taken = Some(Taken { group, instances, count: reading.quads.len() as u32, of });
    }

    /// The view's numbers written: how the page is seen, in a window of a size.
    pub fn frame(&self, queue: &wgpu::Queue, sight: Sight, screen: [f32; 2]) {
        let words = [sight.pan[0], sight.pan[1], sight.zoom, VEIL, screen[0], screen[1], 0.0, 0.0];
        queue.write_buffer(&self.view, 0, bytemuck::cast_slice(&words));
    }

    /// The veil and the page taken, drawn over what a view holds.
    pub fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let Some(taken) = &self.taken else { return };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("page"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            ..Default::default()
        });
        pass.set_bind_group(0, &taken.group, &[]);
        pass.set_pipeline(&self.veil);
        pass.draw(0..3, 0..1);
        pass.set_pipeline(&self.quads);
        pass.set_vertex_buffer(0, taken.instances.slice(..));
        pass.draw(0..6, 0..taken.count);
    }
}

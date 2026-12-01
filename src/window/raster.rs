//! An experiment (2026-11-26): the eye's first leap in its own room, asked of the card's rasterizer and its depth
//! buffer, and held to the walk's own answer.
//!
//! A walk is drawn on one triangle that covers the picture: its shader asks every atom of the room at every point,
//! and the rasterizer does nothing but cover the picture. The card's own way to which surface a point sees is the
//! other way about: each surface is drawn where it may be seen, and a depth buffer keeps the nearest. The relation is
//! one, a ray and the surface it meets, told by rays or by surfaces. Here both tell the first leap:
//!
//! - by the walk: one triangle over the picture, and at each point the leap's own arrow (`BAG/walk.bang`,
//!   `leap-from-eye`): how far, and which surface;
//! - by the rasterizer: each atom of the room, in the order its sentence says them, as a shape that covers every point
//!   whose ray may meet it in the room (a plane's atom, the plane within the room's own box, widened; any other,
//!   that box), and at each point of the shape that atom's own rise (`rise-from-eye`), written as the point's depth:
//!   the length over far, which is a power of two, so the depth is the length to the bit. The depth test keeps a
//!   fragment where its depth is less than what is kept, which is the leap's own fold (`BAG/steppers.bang`, `nearer`),
//!   the first said kept where two are as near, since shapes are drawn in order.
//!
//! Held: at every point the two give the same length and the same surface, to the bit; and each held to the
//! reference's own f32, at every 16th point. Timed: each way's pass, by the card's own times, the card woken first
//! (`gems::timed` says why).
//!
//! What it found (2026-11-26, 2048 by 2048 points). The two are one: in every room tried of the gallery, and a cube
//! with twelve small balls in it, the same length and surface at every point, to the bit. In a cube with 64 small
//! balls they differ at one point in a hundred, by as much as one part in ten thousand of the length, near a ball's
//! edge, where a root is quick to move: the card's division and root are not correctly rounded, two shaders are
//! compiled apart, and each way is as far from the reference as the other (at half the points, by the same most).
//! And the rasterizer is the slower, by three or four times, wherever a room is a few atoms, each seen over much of
//! the picture: a fragment that writes its own depth is not rejected before it is shaded, and each finds its ray
//! from the eye again, which the walk finds once a point. It is the faster only where most atoms miss most points:
//! the cube with 64 balls, twice as fast. So it is kept as this check, for a maze of many small bodies, and the walk
//! is not drawn so.

use crate::mazes::{self, Pose};
use crate::poly::Monomial;
use crate::space::Space;
use crate::walk::Walk;

const NUMBER: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The plane n·x + c = 0 within a box: its corners there, in order round it; none, where it misses the box.
fn plane_within(n: [f64; 3], c: f64, low: [f64; 3], high: [f64; 3]) -> Vec<[f64; 3]> {
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let unit = |v: [f64; 3]| v.map(|x| x / dot(v, v).sqrt());
    // A square of the plane about the box's middle, far wider than the box; then what of it each side of the box keeps.
    let middle = [0, 1, 2].map(|j| (low[j] + high[j]) / 2.0);
    let foot = [0, 1, 2].map(|j| middle[j] - n[j] * (dot(n, middle) + c) / dot(n, n));
    let least = (0..3).min_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).expect("three axes");
    let mut axis = [0.0; 3];
    axis[least] = 1.0;
    let u = unit(cross(n, axis));
    let v = unit(cross(n, u));
    let wide = 8.0 * (0..3).map(|j| high[j] - low[j]).fold(0.0, f64::max);
    let mut corners: Vec<[f64; 3]> = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .iter()
        .map(|&(a, b)| [0, 1, 2].map(|j| foot[j] + wide * (a * u[j] + b * v[j])))
        .collect();
    for j in 0..3 {
        for (sign, bound) in [(1.0, low[j]), (-1.0, high[j])] {
            let inside = |p: &[f64; 3]| sign * (p[j] - bound) >= 0.0;
            let mut kept = Vec::new();
            for i in 0..corners.len() {
                let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                if inside(&a) {
                    kept.push(a);
                }
                if inside(&a) != inside(&b) {
                    let t = (bound - a[j]) / (b[j] - a[j]);
                    kept.push([0, 1, 2].map(|k| a[k] + t * (b[k] - a[k])));
                }
            }
            corners = kept;
            if corners.is_empty() {
                return corners;
            }
        }
    }
    corners
}

/// A box's twelve triangles.
fn box_triangles(low: [f64; 3], high: [f64; 3]) -> Vec<[f64; 3]> {
    let corner = |k: usize| [0, 1, 2].map(|j| if k >> j & 1 == 1 { high[j] } else { low[j] });
    let sides = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
    sides.iter().flat_map(|s| [s[0], s[1], s[2], s[0], s[2], s[3]]).map(corner).collect()
}

/// A sphere's middle and radius, of a polynomial that is one: a (x² + y² + z²) and terms of degree one and none.
fn sphere(g: &crate::poly::Poly) -> Option<([f64; 3], f64)> {
    let of = |exponents: [u8; 4]| g.coefficient(Monomial(exponents)).about();
    let a = of([2, 0, 0, 0]);
    let round = a != 0.0 && of([0, 2, 0, 0]) == a && of([0, 0, 2, 0]) == a;
    let plain = [[1, 1, 0, 0], [1, 0, 1, 0], [0, 1, 1, 0]].iter().all(|&cross| of(cross) == 0.0);
    if !(round && plain && g.degree() == Some(2) && !g.mentions(crate::poly::SPACE)) {
        return None;
    }
    let centre = [[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0]].map(|axis| -of(axis) / (2.0 * a));
    let squared = centre.iter().map(|c| c * c).sum::<f64>() - of([0; 4]) / a;
    (squared > 0.0).then(|| (centre, squared.sqrt()))
}

/// What the experiment found of one maze's eye's room.
pub struct Rastered {
    pub said: String,
    /// Whether the rasterizer gave the walk's own length and surface at every point.
    pub held: bool,
}

/// The eye's first leap in its own room, both ways, in a picture so many points a side.
pub fn rastered(name: &str, side: u32) -> Result<Rastered, String> {
    let maze = mazes::named(name)?;
    let space = Space::of(&maze);
    let room = maze.eye().room();
    let region = &space.rooms()[room];
    if space.curved() || space.moves() || region.pieces().len() != 1 || region.atoms().is_empty() {
        return Err(format!("{}: the experiment is of a still, flat room that says some atoms together", maze.name()));
    }
    let Some([low, high]) = crate::walk::own_box(&space, room)? else {
        return Err(format!("{}: the eye's room has no end on some side, and so no box to draw its atoms in", maze.name()));
    };
    let (low, high) = (low.map(|v| v.about()), high.map(|v| v.about()));
    let margin = (0..3).map(|j| high[j] - low[j]).fold(0.0, f64::max) / 8.0;
    let (low, high) = (low.map(|v| v - margin), high.map(|v| v + margin));
    let walk = Walk::new(&space, &mazes::weaving("leap")?)?;
    let (met, rises) = walk.first_leap(room)?;
    let met = crate::narrow::folded(&met);
    let rises: Vec<(usize, crate::arrow::Arrow)> = rises.into_iter().map(|(place, rise)| (place, crate::narrow::folded(&rise))).collect();

    // Each atom's shape: its triangles' corners, one after another.
    let axis = |k: usize| {
        let mut exponents = [0u8; 4];
        exponents[k] = 1;
        Monomial(exponents)
    };
    let mut corners: Vec<f32> = Vec::new();
    let mut shapes: Vec<std::ops::Range<u32>> = Vec::new();
    for (_, atom) in space.atoms_of(room) {
        let g = atom.g();
        let plane = g.degree() == Some(1) && !g.mentions(crate::poly::SPACE);
        let triangles: Vec<[f64; 3]> = match plane {
            true => {
                let n = [0, 1, 2].map(|k| g.coefficient(axis(k)).about());
                let c = g.coefficient(Monomial([0; 4])).about();
                let round = plane_within(n, c, low, high);
                (1..round.len().saturating_sub(1)).flat_map(|i| [round[0], round[i], round[i + 1]]).collect()
            }
            // A sphere's atom, in the box about its own sphere, widened, where that is within the room's; any other
            // atom, in the room's.
            false => match sphere(g) {
                Some((centre, radius)) => {
                    let reach = radius * 1.125;
                    let (least, most) =
                        ([0, 1, 2].map(|j| (centre[j] - reach).max(low[j])), [0, 1, 2].map(|j| (centre[j] + reach).min(high[j])));
                    if (0..3).all(|j| least[j] < most[j]) { box_triangles(least, most) } else { Vec::new() }
                }
                None => box_triangles(low, high),
            },
        };
        let first = (corners.len() / 3) as u32;
        corners.extend(triangles.iter().flatten().map(|&v| v as f32));
        shapes.push(first..(corners.len() / 3) as u32);
    }

    let card = crate::device::rtx_3080::card()?;
    let (device, queue) = (&card.device, &card.queue);
    let period = card.timestamps.ok_or("the card does not say when a pass begins and ends")? as f64;

    // The shader: the frame as the window's drawer has it; a vertex for the one triangle over the picture and one for
    // a corner of a shape, by the eye's own frame; the leap's arrow; and each atom's rise.
    let zero = "frame.zero.x";
    let input = |k: usize| match k {
        0 => "x".to_string(),
        1 => "y".to_string(),
        k => format!("frame.eye[{}][{}]", (k - 2) / 4, (k - 2) % 4),
    };
    let point = "    let x = p.x / frame.size.x;\n    let y = p.y / frame.size.y;\n";
    let mut text = String::new();
    text += "struct Frame { eye: array<vec4<f32>, 4>, size: vec4<f32>, zero: vec4<u32> }\n";
    text += "@group(0) @binding(0) var<uniform> frame: Frame;\n\n";
    text += "@vertex\nfn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {\n";
    text += "    let x = f32(i32(i & 1u) * 4 - 1);\n    let y = f32(i32(i >> 1u) * 4 - 1);\n";
    text += "    return vec4<f32>(x, y, 0.0, 1.0);\n}\n\n";
    // A point of the picture's ray is forward + across right - down up (`BAG/walk.bang`, `started`), so a place q from
    // the eye is seen at across = (q . right / right . right) / (q . forward / forward . forward), and so down.
    text += "@vertex\nfn placed(@location(0) at: vec3<f32>) -> @builtin(position) vec4<f32> {\n";
    text += "    let right = frame.eye[1].xyz;\n";
    text += "    let up = vec3<f32>(frame.eye[1].w, frame.eye[2].x, frame.eye[2].y);\n";
    text += "    let forward = vec3<f32>(frame.eye[2].z, frame.eye[2].w, frame.eye[3].x);\n";
    text += "    let q = at - frame.eye[0].xyz;\n";
    text += "    let w = dot(q, forward) / dot(forward, forward);\n";
    text += "    return vec4<f32>(dot(q, right) / dot(right, right), dot(q, up) / dot(up, up), 0.5 * w, w);\n}\n\n";
    let said = crate::wgsl::said(&met, input, zero);
    text += "struct Met { @location(0) length: f32, @location(1) surface: f32 }\n";
    text += "@fragment\nfn met(@builtin(position) p: vec4<f32>) -> Met {\n";
    text += point;
    text += &said.lines;
    text += &format!("    return Met({}, {});\n}}\n\n", said.outputs[0], said.outputs[1]);
    text += "struct Risen { @builtin(frag_depth) depth: f32, @location(0) surface: f32 }\n";
    for (place, rise) in &rises {
        let said = crate::wgsl::said(rise, input, zero);
        text += &format!("@fragment\nfn rise_{place}(@builtin(position) p: vec4<f32>) -> Risen {{\n");
        text += point;
        text += &said.lines;
        // Far is 2 to the 20th: the length over it is the length's own bits, its exponent less 20.
        text += &format!("    return Risen({} * 0.00000095367431640625, {place}.0);\n}}\n\n", said.outputs[0]);
    }

    let entries = [wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
        count: None,
    }];
    let bind = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("frame"), entries: &entries });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("leap"),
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
    let eye = Pose::of(maze.eye()).seen(1.0);
    let mut words = [0u32; 24];
    for (k, n) in eye.numbers().iter().enumerate() {
        words[k] = n.to_bits();
    }
    (words[16], words[17]) = ((side as f32).to_bits(), (side as f32).to_bits());
    queue.write_buffer(&frame, 0, bytemuck::cast_slice(&words));
    let places = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("corners"),
        size: (4 * corners.len().max(3)) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&places, 0, bytemuck::cast_slice(&corners));

    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device
        .create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("leap"), source: wgpu::ShaderSource::Wgsl(text.as_str().into()) });
    let by_walk = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("by the walk"),
        layout: Some(&layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("whole"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("met"),
            compilation_options: Default::default(),
            targets: &[Some(NUMBER.into()), Some(NUMBER.into())],
        }),
        multiview_mask: None,
        cache: None,
    });
    let corner = [wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 }];
    let by_shape: Vec<wgpu::RenderPipeline> = rises
        .iter()
        .map(|(place, _)| {
            let entry = format!("rise_{place}");
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("by the rasterizer"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("placed"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &corner,
                    })],
                },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry.as_str()),
                    compilation_options: Default::default(),
                    targets: &[Some(NUMBER.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
        .collect();
    if let Some(error) = pollster::block_on(scope.pop()) {
        return Err(format!("the card refused the experiment's shader: {error}"));
    }

    let extent = wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 };
    let picture = |label: &str, format: wgpu::TextureFormat| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    };
    let (length_walk, surface_walk) = (picture("length", NUMBER), picture("surface", NUMBER));
    let (depth, surface_shape) = (picture("depth", DEPTH), picture("surface", NUMBER));
    let view = |texture: &wgpu::Texture| texture.create_view(&Default::default());
    let (length_walk_view, surface_walk_view, depth_view, surface_shape_view) =
        (view(&length_walk), view(&surface_walk), view(&depth), view(&surface_shape));
    let times = device.create_query_set(&wgpu::QuerySetDescriptor { label: Some("leap"), ty: wgpu::QueryType::Timestamp, count: 2 });
    let buffer =
        |size: u64, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("leap"), size, usage, mapped_at_creation: false });
    let resolved = buffer(16, wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC);
    let timed = buffer(16, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let row = (side * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let backs: Vec<wgpu::Buffer> =
        (0..4).map(|_| buffer((row * side) as u64, wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST)).collect();
    let cleared = |view, value: f64| {
        Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color { r: value, g: 0.0, b: 0.0, a: 0.0 }),
                store: wgpu::StoreOp::Store,
            },
        })
    };
    let stamps = || {
        Some(wgpu::RenderPassTimestampWrites {
            query_set: &times,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        })
    };

    // One pass, by the walk or by the rasterizer: how long the card says it took, in ns. The last of each is read back.
    let pass = |by_rasterizer: bool, read: bool| -> Result<f64, String> {
        let mut encoder = device.create_command_encoder(&Default::default());
        match by_rasterizer {
            false => {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("by the walk"),
                    color_attachments: &[cleared(&length_walk_view, 0.0), cleared(&surface_walk_view, 0.0)],
                    timestamp_writes: stamps(),
                    ..Default::default()
                });
                pass.set_pipeline(&by_walk);
                pass.set_bind_group(0, &group, &[]);
                pass.draw(0..3, 0..1);
            }
            true => {
                // Nothing met is far, and no surface: a depth of one, and the surface the leap says of none, -1.
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("by the rasterizer"),
                    color_attachments: &[cleared(&surface_shape_view, -1.0)],
                    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                        view: &depth_view,
                        depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                        stencil_ops: None,
                    }),
                    timestamp_writes: stamps(),
                    ..Default::default()
                });
                pass.set_bind_group(0, &group, &[]);
                pass.set_vertex_buffer(0, places.slice(..));
                for (pipeline, shape) in by_shape.iter().zip(&shapes) {
                    pass.set_pipeline(pipeline);
                    pass.draw(shape.clone(), 0..1);
                }
            }
        }
        encoder.resolve_query_set(&times, 0..2, &resolved, 0);
        encoder.copy_buffer_to_buffer(&resolved, 0, &timed, 0, 16);
        if read {
            let pictures: [(&wgpu::Texture, wgpu::TextureAspect, usize); 2] = match by_rasterizer {
                false => [(&length_walk, wgpu::TextureAspect::All, 0), (&surface_walk, wgpu::TextureAspect::All, 1)],
                true => [(&depth, wgpu::TextureAspect::DepthOnly, 2), (&surface_shape, wgpu::TextureAspect::All, 3)],
            };
            for (texture, aspect, back) in pictures {
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect },
                    wgpu::TexelCopyBufferInfo {
                        buffer: &backs[back],
                        layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
                    },
                    extent,
                );
            }
        }
        queue.submit([encoder.finish()]);
        timed.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("waiting on the card: {e}"))?;
        let ticks: [u64; 2] = {
            let view = timed.slice(..).get_mapped_range().map_err(|e| format!("reading the card's times: {e}"))?;
            bytemuck::cast_slice::<u8, u64>(&view).try_into().expect("two times")
        };
        timed.unmap();
        Ok(ticks[1].saturating_sub(ticks[0]) as f64 * period)
    };

    // The card woken, both ways turn about; then each timed, turn about, the least of many.
    let woken = std::time::Instant::now();
    while woken.elapsed() < std::time::Duration::from_millis(1500) {
        pass(false, false)?;
        pass(true, false)?;
    }
    let (mut walked, mut drawn) = (f64::MAX, f64::MAX);
    for _ in 0..40 {
        walked = walked.min(pass(false, false)?);
        drawn = drawn.min(pass(true, false)?);
    }
    pass(false, true)?;
    pass(true, true)?;
    for back in &backs {
        back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    }
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| format!("waiting on the card: {e}"))?;
    let read = |back: &wgpu::Buffer| -> Result<Vec<f32>, String> {
        let view = back.slice(..).get_mapped_range().map_err(|e| format!("reading the card's picture: {e}"))?;
        let all: &[f32] = bytemuck::cast_slice(&view);
        Ok((0..side as usize).flat_map(|y| all[y * (row as usize / 4)..][..side as usize].to_vec()).collect())
    };
    let [length, surface, depths, shaped] = [read(&backs[0])?, read(&backs[1])?, read(&backs[2])?, read(&backs[3])?];
    let far = crate::walk::FAR.to_f32();
    let (mut same, mut first) = (0usize, None);
    for k in 0..length.len() {
        let agrees = (depths[k] * far).to_bits() == length[k].to_bits() && shaped[k].to_bits() == surface[k].to_bits();
        same += usize::from(agrees);
        if !agrees && first.is_none() {
            first = Some(format!(
                "at ({}, {}) the walk meets surface {} at {}, the rasterizer {} at {}",
                k % side as usize,
                k / side as usize,
                surface[k],
                length[k],
                shaped[k],
                depths[k] * far
            ));
        }
    }
    // Where they disagree: whether on the surface or only on the length, how far apart, and which of the two the
    // reference's own f32 (the leap's arrow run on the CPU, `represent::Float32`, bit for bit what the 5800 gives)
    // takes, at up to a thousand of those points.
    let (mut lengths_only, mut surfaces, mut widest) = (0usize, 0usize, 0.0f64);
    let (mut asked, mut by_walk, mut by_raster, mut by_neither) = (0usize, 0usize, 0usize, 0usize);
    let numbers = eye.numbers();
    for k in 0..length.len() {
        let rasterized = depths[k] * far;
        if rasterized.to_bits() == length[k].to_bits() && shaped[k].to_bits() == surface[k].to_bits() {
            continue;
        }
        match shaped[k] == surface[k] {
            true => {
                lengths_only += 1;
                widest = widest.max(((rasterized - length[k]) / length[k]).abs() as f64);
            }
            false => surfaces += 1,
        }
        if asked < 1000 {
            asked += 1;
            let (i, j) = (k % side as usize, k / side as usize);
            let point = [(i as f32 + 0.5) / side as f32, (j as f32 + 0.5) / side as f32];
            let given: Vec<f32> = point.into_iter().chain(numbers.iter().copied()).collect();
            let reference = met.run(&mut crate::represent::Float32, &given);
            let is = |l: f32, s: f32| l.to_bits() == reference[0].to_bits() && s.to_bits() == reference[1].to_bits();
            match (is(length[k], surface[k]), is(rasterized, shaped[k])) {
                (true, _) => by_walk += 1,
                (_, true) => by_raster += 1,
                _ => by_neither += 1,
            }
        }
    }
    // Each way held to the reference at every 16th point: how many points each gives other than the reference's
    // f32, and how far, of the length, at most.
    let sampled: Vec<usize> = (0..length.len()).step_by(16).collect();
    let given: Vec<Vec<f32>> = sampled
        .iter()
        .map(|&k| {
            let point = [((k % side as usize) as f32 + 0.5) / side as f32, ((k / side as usize) as f32 + 0.5) / side as f32];
            point.into_iter().chain(numbers.iter().copied()).collect()
        })
        .collect();
    let reference = crate::represent::by_reference(&met, &given);
    let (mut walk_off, mut raster_off, mut walk_far, mut raster_far) = (0usize, 0usize, 0.0f64, 0.0f64);
    for (n, &k) in sampled.iter().enumerate() {
        let (l, s) = (reference[n][0], reference[n][1]);
        let off = |length: f32, surface: f32| -> Option<f64> {
            (length.to_bits() != l.to_bits() || surface.to_bits() != s.to_bits()).then(|| match surface == s {
                true => ((length - l) / l).abs() as f64,
                false => f64::INFINITY,
            })
        };
        if let Some(d) = off(length[k], surface[k]) {
            walk_off += 1;
            walk_far = walk_far.max(d);
        }
        if let Some(d) = off(depths[k] * far, shaped[k]) {
            raster_off += 1;
            raster_far = raster_far.max(d);
        }
    }
    let points = length.len();
    let triangles = corners.len() / 9;
    let mut said = format!("room       the eye's, of {}: {} atoms, drawn as {triangles} triangles\n", maze.name(), rises.len());
    said += &format!(
        "held       {same} of {points} points: the rasterizer's depth and surface are the leap's own length and surface, to the bit{}\n",
        first.as_ref().map_or(String::new(), |first| format!("; first, {first}"))
    );
    if same < points {
        said += &format!(
            "apart      {lengths_only} on the length alone (at most {widest:.1e} of it), {surfaces} on the surface; of {asked} asked of the reference, it takes the walk's at {by_walk}, the rasterizer's at {by_raster}, neither at {by_neither}\n"
        );
    }
    said += &format!(
        "reference  of {} points, every 16th, the walk on the card gives other than the reference's f32 at {walk_off} (at most {walk_far:.1e} of the length), the rasterizer at {raster_off} (at most {raster_far:.1e})\n",
        sampled.len()
    );
    said += &format!(
        "timed      {side} by {side}: by the walk, every atom asked at every point, {:.3} ms; by the rasterizer and its depth buffer, {:.3} ms: {:.2} times as fast\n",
        walked / 1e6,
        drawn / 1e6,
        walked / drawn
    );
    Ok(Rastered { said, held: same == points })
}

//! Depth and motion vectors for a made frame, from the real frame's depth: what NVIDIA DLSS
//! Frame Generation needs for each present of the experimental hybrid (`gfx/dlss_g.rs`), where
//! Horizon's made frames are presents of their own, each with DLSS-G's frame ahead of it.
//!
//! A made frame shows the scene from a camera between the frame before and the real one, so the
//! real frame's depth and motion don't fit it: the things in it sit elsewhere on screen, by up to
//! the whole motion at an edge. Here, for each made frame:
//!
//! 1. `scatter`: every pixel of the real frame's depth goes where the made frame's camera sees
//!    it; where two land on one pixel the nearer stays (reversed depth: the larger), as the
//!    nearer hides the other. Without the TAA or DLSS jitter the real frame was drawn with.
//! 2. `resolve`: a pixel nothing landed on is either a gap between two pixels that spread apart
//!    (both sides of it landed: the surface around it) or what the real frame hid and this
//!    camera sees, beside an edge (the background: the farthest that landed up to 16 pixels
//!    around). Then its motion to the present before: where the point at that depth was on the
//!    camera of that present (`reproject`), in pixels, as `dlss_g.rs`'s real frame's.
//!
//! Exact for the world, which doesn't move; mobs and players moving on their own keep the
//! camera's motion here (as the real frame's vectors do): DLSS-G's optical flow follows them.

use glam::Mat4;

/// Bindings: the real frame's depth, the present's `Synth`, the nearest depth per pixel (as
/// bits, +1: 0 is a pixel nothing landed on), and the motion and depth out.
const WGSL: &str = "
struct Synth {
    // The real frame's clip space to this present's.
    to_present: mat4x4<f32>,
    // This present's clip space to the present before's.
    reproject: mat4x4<f32>,
    // xy: the real frame's jitter in clip space; z: 1 for a shader pack's depth.
    jitter: vec4<f32>,
}
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> synth: Synth;
@group(0) @binding(2) var<storage, read_write> nearest: array<atomic<u32>>;
@group(0) @binding(3) var motion_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(4) var depth_out: texture_storage_2d<r32float, write>;

// The real frame's depth at `at` (a shader pack's is upside down and not reversed).
fn real_depth(at: vec2<i32>, last: vec2<i32>) -> f32 {
    var p = at;
    let pack = synth.jitter.z > 0.5;
    if pack {
        p.y = last.y - p.y;
    }
    let d = textureLoad(depth, clamp(p, vec2<i32>(0), last), 0);
    return select(d, 1.0 - d, pack);
}

// A shader pack's first-person hand: its depth is scaled by `MC_HAND_DEPTH` (GL's window depth
// 0.4375 to 0.5625, the same reversed). It stays where it is on screen in every present.
fn is_pack_hand(d: f32) -> bool {
    return synth.jitter.z > 0.5 && d >= 0.4375 && d <= 0.5625;
}

@compute @workgroup_size(8, 8)
fn scatter(@builtin(global_invocation_id) id: vec3<u32>) {
    let dims = textureDimensions(depth);
    if id.x >= dims.x || id.y >= dims.y {
        return;
    }
    let size = vec2<f32>(dims);
    let d = real_depth(vec2<i32>(id.xy), vec2<i32>(dims) - 1);
    if is_pack_hand(d) {
        atomicMax(&nearest[id.y * dims.x + id.x], bitcast<u32>(d) + 1u);
        return;
    }
    // The point this pixel shows, without the jitter that moved it.
    let uv = (vec2<f32>(id.xy) + 0.5) / size - synth.jitter.xy * vec2(0.5, -0.5);
    let ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let there = synth.to_present * vec4(ndc, d, 1.0);
    // Behind this present's camera.
    if there.w <= 0.0 {
        return;
    }
    let p = there.xyz / there.w;
    let at = vec2<i32>(floor((vec2(0.5, -0.5) * p.xy + 0.5) * size));
    if any(at < vec2<i32>(0)) || any(at >= vec2<i32>(dims)) {
        return;
    }
    atomicMax(&nearest[u32(at.y) * dims.x + u32(at.x)], bitcast<u32>(clamp(p.z, 0.0, 1.0)) + 1u);
}

fn landed(at: vec2<i32>, dims: vec2<i32>) -> u32 {
    let p = clamp(at, vec2<i32>(0), dims - 1);
    return atomicLoad(&nearest[u32(p.y) * u32(dims.x) + u32(p.x)]);
}

@compute @workgroup_size(8, 8)
fn resolve(@builtin(global_invocation_id) id: vec3<u32>) {
    let dims = vec2<i32>(textureDimensions(depth));
    let at = vec2<i32>(id.xy);
    if at.x >= dims.x || at.y >= dims.y {
        return;
    }
    var v = landed(at, dims);
    if v == 0u {
        let left = landed(at - vec2(1, 0), dims);
        let right = landed(at + vec2(1, 0), dims);
        let up = landed(at - vec2(0, 1), dims);
        let down = landed(at + vec2(0, 1), dims);
        if left != 0u && right != 0u {
            // A gap in a surface that spread apart: the surface.
            v = min(left, right);
        } else if up != 0u && down != 0u {
            v = min(up, down);
        } else {
            // What the real frame hid, beside an edge: the farthest that landed around it, in
            // rings 1, 2, 4, 8 and 16 pixels out; as far as can be with nothing.
            var ring = array<vec2<i32>, 8>(
                vec2(1, 0), vec2(-1, 0), vec2(0, 1), vec2(0, -1),
                vec2(1, 1), vec2(-1, 1), vec2(1, -1), vec2(-1, -1),
            );
            var farthest = 0xffffffffu;
            for (var r = 1; r <= 16; r = r * 2) {
                for (var i = 0; i < 8; i++) {
                    let s = landed(at + ring[i] * r, dims);
                    if s != 0u {
                        farthest = min(farthest, s);
                    }
                }
            }
            v = select(1u, farthest, farthest != 0xffffffffu);
        }
    }
    let d = bitcast<f32>(v - 1u);
    let size = vec2<f32>(dims);
    let uv = (vec2<f32>(at) + 0.5) / size;
    let ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let previous = synth.reproject * vec4(ndc, d, 1.0);
    let before = vec2(0.5, -0.5) * previous.xy / previous.w + 0.5;
    let motion = select((before - uv) * size, vec2(0.0), is_pack_hand(d));
    textureStore(motion_out, at, vec4(motion, 0.0, 0.0));
    textureStore(depth_out, at, vec4(d, 0.0, 0.0, 0.0));
}
";

/// `WGSL`'s `Synth`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Synth {
    to_present: [[f32; 4]; 4],
    reproject: [[f32; 4]; 4],
    jitter: [f32; 4],
}

/// The motion vectors' format (pixels to the present before, as `dlss_g.rs`'s) and the depth's.
pub const MOTION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
/// What the textures a present's inputs go into must allow.
pub const USAGE: wgpu::TextureUsages =
    wgpu::TextureUsages::STORAGE_BINDING.union(wgpu::TextureUsages::TEXTURE_BINDING);

/// One made frame's: its camera from the real frame's (`to_present`, clip space to clip space)
/// and to the present before's (`reproject`), and the textures its inputs go into (`USAGE`, the
/// real frame's depth's size).
pub struct Present<'a> {
    pub to_present: Mat4,
    pub reproject: Mat4,
    pub motion: &'a wgpu::TextureView,
    pub depth: &'a wgpu::TextureView,
}

pub struct PresentInputs {
    layout: wgpu::BindGroupLayout,
    scatter: wgpu::ComputePipeline,
    resolve: wgpu::ComputePipeline,
    /// One per present (the writes land before the frame's commands run).
    uniforms: Vec<wgpu::Buffer>,
    nearest: Option<wgpu::Buffer>,
}

impl PresentInputs {
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Made frames' depth and motion"),
            source: wgpu::ShaderSource::Wgsl(WGSL.into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty,
            count: None,
        };
        let storage = |format| wgpu::BindingType::StorageTexture {
            access: wgpu::StorageTextureAccess::WriteOnly,
            format,
            view_dimension: wgpu::TextureViewDimension::D2,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Made frames' depth and motion"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    2,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(3, storage(MOTION_FORMAT)),
                entry(4, storage(DEPTH_FORMAT)),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Made frames' depth and motion"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = |entry_point| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("Made frames' depth and motion"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some(entry_point),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        Self {
            scatter: pipeline("scatter"),
            resolve: pipeline("resolve"),
            layout,
            uniforms: Vec::new(),
            nearest: None,
        }
    }

    /// Each of `presents`' depth and motion from the real frame's `depth` (a shader pack's
    /// when `pack`), drawn with `jitter` (clip space).
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        pack: bool,
        jitter: [f32; 2],
        presents: &[Present],
    ) {
        let extent = depth.texture().size();
        let pixels = u64::from(extent.width) * u64::from(extent.height);
        if self.nearest.as_ref().is_none_or(|b| b.size() != pixels * 4) {
            self.nearest = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Made frames' nearest depth"),
                size: pixels * 4,
                usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        while self.uniforms.len() < presents.len() {
            self.uniforms
                .push(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("Made frame's cameras"),
                    size: std::mem::size_of::<Synth>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
        }
        let nearest = self.nearest.as_ref().expect("made above");
        let groups = [extent.width.div_ceil(8), extent.height.div_ceil(8)];
        for (present, uniform) in presents.iter().zip(&self.uniforms) {
            queue.write_buffer(
                uniform,
                0,
                bytemuck::bytes_of(&Synth {
                    to_present: present.to_present.to_cols_array_2d(),
                    reproject: present.reproject.to_cols_array_2d(),
                    jitter: [jitter[0], jitter[1], if pack { 1.0 } else { 0.0 }, 0.0],
                }),
            );
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Made frames' depth and motion"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(depth),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: nearest.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(present.motion),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::TextureView(present.depth),
                    },
                ],
            });
            encoder.clear_buffer(nearest, 0, None);
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Made frame's depth and motion"),
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &group, &[]);
            pass.set_pipeline(&self.scatter);
            pass.dispatch_workgroups(groups[0], groups[1], 1);
            pass.set_pipeline(&self.resolve);
            pass.dispatch_workgroups(groups[0], groups[1], 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{DMat4, DVec3};

    #[test]
    fn shader_validates() {
        let module = naga::front::wgsl::parse_str(WGSL).unwrap();
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .unwrap();
    }

    const SIZE: [u32; 2] = [128, 64];
    const NEAR: f32 = 0.05;
    const FOV_Y: f32 = 1.2;

    /// The world as seen from `x`: a box 2 blocks away on the left half of the screen (as the
    /// real frame shows it), a wall 5 blocks away behind it.
    fn real_depth(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::Texture {
        // Reversed infinite depth: near / distance.
        let fragment = format!(
            "select({wall}, {block}, p.x < {half})",
            wall = NEAR / 5.0,
            block = NEAR / 2.0,
            half = SIZE[0] as f32 / 2.0,
        );
        depth_texture(device, queue, &fragment)
    }

    /// A depth texture whose texel at `p` (`@builtin(position)`) is the WGSL `fragment`.
    fn depth_texture(device: &wgpu::Device, queue: &wgpu::Queue, fragment: &str) -> wgpu::Texture {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: SIZE[0],
                height: SIZE[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                format!(
                    "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
                        let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
                        return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
                    }}
                    @fragment fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {{
                        return {fragment};
                    }}"
                )
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[],
            }),
            multiview_mask: None,
            cache: None,
        });
        let view = texture.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
        texture
    }

    fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
        let bytes = texture.format().block_copy_size(None).unwrap();
        let row = (SIZE[0] * bytes).next_multiple_of(256);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * SIZE[1]),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = buffer.slice(..).get_mapped_range().unwrap().to_vec();
        (0..SIZE[1])
            .flat_map(|y| {
                let start = (y * row) as usize;
                data[start..start + (SIZE[0] * bytes) as usize].to_vec()
            })
            .collect()
    }

    fn f16(bits: u16) -> f32 {
        let (sign, exp, frac) = (bits >> 15, (bits >> 10) & 0x1f, bits & 0x3ff);
        let v = match exp {
            0 => f32::from(frac) / 1024.0 * 2f32.powi(-14),
            31 => f32::INFINITY,
            e => (1.0 + f32::from(frac) / 1024.0) * 2f32.powi(i32::from(e) - 15),
        };
        if sign == 1 { -v } else { v }
    }

    /// The hybrid's made frame halfway between two real ones, the camera moving 0.6 blocks to the
    /// left: in it the box and the wall sit apart from where the real frame shows them, and the
    /// wall shows between the two edges where the real frame had the box. Its depth is each
    /// thing's, the wall's in that gap, and its motion to the frame before is each thing's own
    /// (the nearer, the more), worked out from the distances alone.
    #[test]
    fn a_made_frame_gets_its_own_depth_and_motion() {
        let Some((device, queue)) = crate::gfx::test_gpu::adapter()
            .filter(|a| {
                crate::gfx::test_gpu::supports_texture_usage(a, MOTION_FORMAT, USAGE)
                    && crate::gfx::test_gpu::supports_texture_usage(a, DEPTH_FORMAT, USAGE)
            })
            .map(|a| crate::gfx::test_gpu::device(&a))
        else {
            return;
        };
        let aspect = SIZE[0] as f32 / SIZE[1] as f32;
        let projection = Mat4::perspective_infinite_reverse_rh(FOV_Y, aspect, NEAR);
        let view_proj = projection.as_dmat4();
        let (before, present, now) = (
            DVec3::ZERO,
            DVec3::new(-0.3, 0.0, 0.0),
            DVec3::new(-0.6, 0.0, 0.0),
        );
        let reprojection = |from: DVec3, to: DVec3| -> Mat4 {
            let r: DMat4 = crate::gfx::world_post::reprojection(view_proj, from, view_proj, to);
            r.as_mat4()
        };
        let depth = real_depth(&device, &queue);
        let made = |label, format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: depth.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: USAGE | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let (motion, made_depth) = (made("motion", MOTION_FORMAT), made("depth", DEPTH_FORMAT));
        let mut inputs = PresentInputs::new(&device);
        let mut encoder = device.create_command_encoder(&Default::default());
        inputs.run(
            &device,
            &queue,
            &mut encoder,
            &depth.create_view(&Default::default()),
            false,
            [0.0; 2],
            &[Present {
                to_present: reprojection(present, now),
                reproject: reprojection(before, present),
                motion: &motion.create_view(&Default::default()),
                depth: &made_depth.create_view(&Default::default()),
            }],
        );
        queue.submit([encoder.finish()]);
        let depths: Vec<f32> = read(&device, &queue, &made_depth)
            .chunks(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let motions: Vec<[f32; 2]> = read(&device, &queue, &motion)
            .chunks(8)
            .map(|b| {
                [
                    f16(u16::from_le_bytes([b[0], b[1]])),
                    f16(u16::from_le_bytes([b[2], b[3]])),
                ]
            })
            .collect();
        // Pixels a thing at `distance` moves for 0.3 blocks of the camera, sideways.
        let focal = SIZE[0] as f32 / 2.0 / aspect / (FOV_Y / 2.0).tan();
        let shift = |distance: f32| focal * 0.3 / distance;
        let (wall, block) = (NEAR / 5.0, NEAR / 2.0);
        // The real frame's edge at 64: halfway, the box's 7 px further left, the wall's 2.8.
        let half = SIZE[0] as f32 / 2.0;
        let edge = (half - shift(2.0), half - shift(5.0));
        let y = SIZE[1] as usize / 2;
        let at = |x: f32| y * SIZE[0] as usize + x as usize;
        // Every pixel of the gap the box left is the wall's, the ones by the box's edge too.
        let gap = (edge.0.ceil() as i32..edge.1.floor() as i32).map(|x| (x as f32, 5.0, wall));
        assert!(gap.len() >= 3);
        for (x, distance, expected) in [
            (20.0, 2.0, block),
            (edge.0 - 3.0, 2.0, block),
            (edge.1 + 3.0, 5.0, wall),
            (110.0, 5.0, wall),
            // Where the real frame showed nothing yet, at the right edge.
            (127.0, 5.0, wall),
        ]
        .into_iter()
        .chain(gap)
        {
            let i = at(x);
            assert!(
                (depths[i] - expected).abs() < 1e-6,
                "depth at {x}: {} against {expected}",
                depths[i]
            );
            // To the frame before, from 0.3 blocks further left: everything moves left.
            let moved = -shift(distance);
            let [mx, my] = motions[i];
            assert!(
                (mx - moved).abs() < 0.05 && my.abs() < 0.05,
                "motion at {x}: {:?} against {moved}",
                motions[i]
            );
        }
    }

    /// A shader pack's picture: its first-person hand in the bottom right corner (drawn by
    /// `gbuffers_hand` at `MC_HAND_DEPTH`'s depths, GL's window depth 0.5 here) over a wall 5
    /// blocks away, its depth in GL's rows and not reversed. In a made frame of the camera
    /// moving sideways the wall moves and the hand stays where it is on screen, its motion none.
    #[test]
    fn a_shader_pack_s_hand_stays_on_screen_in_a_made_frame() {
        let Some((device, queue)) = crate::gfx::test_gpu::adapter()
            .filter(|a| {
                crate::gfx::test_gpu::supports_texture_usage(a, MOTION_FORMAT, USAGE)
                    && crate::gfx::test_gpu::supports_texture_usage(a, DEPTH_FORMAT, USAGE)
            })
            .map(|a| crate::gfx::test_gpu::device(&a))
        else {
            return;
        };
        let aspect = SIZE[0] as f32 / SIZE[1] as f32;
        let projection = Mat4::perspective_infinite_reverse_rh(FOV_Y, aspect, NEAR);
        let view_proj = projection.as_dmat4();
        let reprojection = |from: DVec3, to: DVec3| -> Mat4 {
            let r: DMat4 = crate::gfx::world_post::reprojection(view_proj, from, view_proj, to);
            r.as_mat4()
        };
        // GL's rows: the texture's first rows are the screen's bottom.
        let wall = NEAR / 5.0;
        let depth = depth_texture(
            &device,
            &queue,
            &format!("select({}, 0.5, p.x >= 96.0 && p.y < 32.0)", 1.0 - wall),
        );
        let made = |format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: depth.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: USAGE | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let (motion, made_depth) = (made(MOTION_FORMAT), made(DEPTH_FORMAT));
        let (before, present, now) = (
            DVec3::ZERO,
            DVec3::new(-0.3, 0.0, 0.0),
            DVec3::new(-0.6, 0.0, 0.0),
        );
        let mut inputs = PresentInputs::new(&device);
        let mut encoder = device.create_command_encoder(&Default::default());
        inputs.run(
            &device,
            &queue,
            &mut encoder,
            &depth.create_view(&Default::default()),
            true,
            [0.0; 2],
            &[Present {
                to_present: reprojection(present, now),
                reproject: reprojection(before, present),
                motion: &motion.create_view(&Default::default()),
                depth: &made_depth.create_view(&Default::default()),
            }],
        );
        queue.submit([encoder.finish()]);
        let depths: Vec<f32> = read(&device, &queue, &made_depth)
            .chunks(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
            .collect();
        let motions: Vec<[f32; 2]> = read(&device, &queue, &motion)
            .chunks(8)
            .map(|b| {
                [
                    f16(u16::from_le_bytes([b[0], b[1]])),
                    f16(u16::from_le_bytes([b[2], b[3]])),
                ]
            })
            .collect();
        let focal = SIZE[0] as f32 / 2.0 / aspect / (FOV_Y / 2.0).tan();
        let wall_moved = -focal * 0.3 / 5.0;
        let at = |x: usize, y: usize| y * SIZE[0] as usize + x;
        // The hand, on the screen's bottom rows: where it was, still.
        for (x, y) in [(100, 40), (110, 50), (127, 63), (96, 32)] {
            let i = at(x, y);
            assert!(
                (depths[i] - 0.5).abs() < 1e-6,
                "hand depth at {x},{y}: {}",
                depths[i]
            );
            assert_eq!(motions[i], [0.0, 0.0], "hand motion at {x},{y}");
        }
        // The wall around it moves with the camera.
        for (x, y) in [(20, 40), (60, 50), (110, 10), (127, 20)] {
            let i = at(x, y);
            assert!(
                (depths[i] - wall).abs() < 1e-6,
                "wall depth at {x},{y}: {}",
                depths[i]
            );
            let [mx, my] = motions[i];
            assert!(
                (mx - wall_moved).abs() < 0.05 && my.abs() < 0.05,
                "wall motion at {x},{y}: {:?} against {wall_moved}",
                motions[i]
            );
        }
    }
}

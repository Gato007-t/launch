//! Frame generation (a Horizon setting, off by default): FSR 3.1's frame interpolation
//! makes a frame halfway between each two real ones. The world, without the hand and
//! HUD, is kept at the screen's size each frame; optical flow and the interpolation run
//! on it, the hand and HUD are drawn over the made frame as over the real one, and a
//! present thread shows the made frame, then the real one half a real frame later.
//!
//! The renderer draws into frames of its own while this is on; the present thread
//! copies each to the swapchain, which it alone acquires and presents.
//!
//! With HDR output (the float frame with the HUD's layer) the world kept is light, as the
//! frame holds it before the tone curve; the made frame's light goes through the frame's
//! own passes, the tone curve, the HUD's layer and `Hdr::present`, as the real frame's
//! does (`Renderer::draw_generated`).

#[cfg(test)]
mod hdr_tests;
mod interpolation;
pub(in crate::gfx) mod motion;
mod optical_flow;

use super::external;
use glam::{DMat4, DVec3, Mat4};

use super::world_warp::{WarpedMotion, WorldWarp};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

/// Groups of frames to draw into (each a real frame and its made ones): one being drawn, one
/// waiting and one being shown.
const GROUPS: usize = 3;

/// `HORIZON_FRAMEGEN_DEBUG=generated`: show only made frames (AMD's debug view), so a
/// screenshot or an offscreen frame is the made one; `motion`: the same, each made frame
/// showing what moved on its own in blue (its motion vectors in red and green).
pub(super) fn generated_only() -> bool {
    debug().is_some()
}

fn debug() -> Option<&'static str> {
    static DEBUG: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    DEBUG
        .get_or_init(|| {
            std::env::var("HORIZON_FRAMEGEN_DEBUG")
                .ok()
                .filter(|v| v == "generated" || v == "motion")
        })
        .as_deref()
}

/// Frame generation with a native shader pack, unless `HORIZON_FRAMEGEN_NATIVE_PACK=0`.
/// Read once: the frame's gate asks every frame.
pub(super) fn native_pack_allowed() -> bool {
    static ALLOWED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ALLOWED
        .get_or_init(|| std::env::var("HORIZON_FRAMEGEN_NATIVE_PACK").map_or(true, |v| v != "0"))
}

pub struct FrameGen {
    pub on: bool,
    pub supported: bool,
    /// The refusal reason last logged, so a standing one logs once, not per frame.
    pub logged_refusal: Option<String>,
    /// The present thread failed to show a frame (or died): until the renderer has
    /// acquired a frame itself, the normal path runs and handles the surface.
    pub paused: bool,
    /// The surface refused its last configuration (HDR's colour space, once the window is on
    /// a display without it) and kept its old swapchain, while wgpu describes its frames by
    /// the new size: the present thread's copy would overrun, a validation error that is
    /// fatal there. Frame generation stays off until the next attempt (`stop_to_configure`).
    pub refused: bool,
    /// Its frames or targets had no room (#13624): off until the surface is configured again
    /// (`stop_to_configure`).
    pub no_room: bool,
    gpu: Option<Gpu>,
    presenter: Option<Presenter>,
    /// When the last real frame was handed over, and the time between real frames.
    last: Option<Instant>,
    interval: Duration,
    /// The last frame's unjittered `view_proj` and camera.
    previous: Option<(DMat4, DVec3, Option<WorldWarp>)>,
    /// The last frame's hand vertices and the bob and view they were drawn with.
    hand: Vec<crate::mesher::Vertex>,
    hand_view: Mat4,
    /// Offscreen, the frame the made frame is drawn into.
    offscreen_generated: Option<wgpu::Texture>,
    /// Motion vectors for what moves on its own, made on the first frame.
    motion: Option<motion::ObjectMotion>,
    /// Real frames and made ones handed to the screen since `shown_since`, and the share
    /// of real frames that had a made frame over the last half second (the F3 screen's),
    /// `None` while off.
    real: u32,
    made: u32,
    shown_since: Instant,
    pub made_share: Option<f32>,
    /// With a shader pack: its `depthtex0` as the world's depth (`pack_depth`).
    pack_depth: Option<PackDepth>,
    /// Frames shown per real one: 2 (one made frame halfway, FSR 3.1's), up to 5 (Horizon's
    /// experimental multi-frame generation: made frames at 1/n, 2/n... of the way).
    multiplier: u32,
    /// This frame's made frames after the first (`frames`), for a multiplier above 2.
    extra: Vec<wgpu::Texture>,
}

/// A shader pack's depth turned into the world's (`FrameGen::pack_depth`).
struct PackDepth {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    target: Option<([u32; 2], wgpu::TextureView)>,
}

/// One triangle over the target; each texel is the pack's at the same place in GL's rows,
/// reversed (GL's window depth is 0 at the near plane, Horizon's 1).
const PACK_DEPTH_WGSL: &str = "
@group(0) @binding(0) var pack_depth: texture_depth_2d;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    let size = vec2<i32>(textureDimensions(pack_depth));
    let at = clamp(vec2<i32>(i32(p.x), size.y - 1 - i32(p.y)), vec2<i32>(0), size - 1);
    return 1.0 - textureLoad(pack_depth, at, 0);
}
";

impl PackDepth {
    fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Frame generation shader pack depth"),
            source: wgpu::ShaderSource::Wgsl(PACK_DEPTH_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Frame generation shader pack depth"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Frame generation shader pack depth"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Frame generation shader pack depth"),
            layout: Some(&pipeline_layout),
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
        Self {
            pipeline,
            layout,
            target: None,
        }
    }
}

/// What runs on the GPU for one screen size.
struct Gpu {
    /// The interpolated world goes onto HDR's float frame before tone mapping.
    /// In SDR it goes straight to the surface, even for a pack with a float world.
    present: super::world_post::Post,
    present_world: wgpu::BindGroup,
    present_output: wgpu::BindGroup,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    present_format: wgpu::TextureFormat,
    flow: optical_flow::OpticalFlow,
    interpolation: interpolation::Interpolation,
    /// This frame's world at the screen's size, and bindings that copy it or the
    /// interpolation's output (`Post::finish_with`).
    world: wgpu::TextureView,
    /// The next interpolation has no previous frame.
    reset: bool,
    /// Each made frame's world, copied from the interpolation's output in turn, and its
    /// binding (a multiplier above 2).
    made: Vec<(wgpu::Texture, wgpu::BindGroup)>,
}

/// This frame's camera, for the interpolation.
pub struct Camera {
    /// The world's projection this frame (with TAA's jitter) and without the jitter.
    pub jittered: Mat4,
    pub view_proj: Mat4,
    pub depth: wgpu::TextureView,
    pub render_size: [u32; 2],
    pub jitter: [f32; 2],
    /// This frame's unjittered clip space to the previous frame's, `None` without one, and the
    /// same through a world warp when either frame is bent (`camera_motion`).
    pub reproject: Option<(Mat4, WarpedMotion)>,
    pub near: f32,
    pub far: f32,
    pub fov_y: f32,
    /// `depth` is a shader pack's, with its first-person hand in it (`Inputs::pack_hand`).
    pub pack_hand: bool,
    /// `WorldWarp::uniform` of the frame's warp, which moving things are drawn with.
    pub world_warp: super::world_warp::WarpUniform,
}

impl FrameGen {
    pub fn supported(adapter: &wgpu::Adapter, device: &wgpu::Device) -> bool {
        let info = adapter.get_info();
        if info.backend == wgpu::Backend::Gl {
            return false;
        }
        let flags = adapter.get_downlevel_capabilities().flags;
        if !flags.contains(wgpu::DownlevelFlags::COMPUTE_SHADERS) {
            return false;
        }
        let limits = device.limits();
        if limits.max_compute_invocations_per_workgroup < 256
            || limits.max_storage_textures_per_shader_stage < 2
        {
            return false;
        }
        let has_storage = |fmt: wgpu::TextureFormat| {
            adapter
                .get_texture_format_features(fmt)
                .allowed_usages
                .contains(wgpu::TextureUsages::STORAGE_BINDING)
        };
        has_storage(wgpu::TextureFormat::Rgba16Float) && has_storage(wgpu::TextureFormat::R32Float)
    }

    pub fn new(supported: bool) -> Self {
        Self {
            on: false,
            supported,
            logged_refusal: None,
            paused: false,
            refused: false,
            no_room: false,
            gpu: None,
            presenter: None,
            last: None,
            interval: Duration::from_millis(16),
            previous: None,
            hand: Vec::new(),
            hand_view: Mat4::IDENTITY,
            offscreen_generated: None,
            motion: None,
            real: 0,
            made: 0,
            shown_since: Instant::now(),
            made_share: None,
            pack_depth: None,
            multiplier: 2,
            extra: Vec::new(),
        }
    }

    /// Frames shown for each one drawn: the multiplier while it runs, 1 otherwise.
    pub fn shown_per_drawn(&self) -> u32 {
        if self.on && !self.paused {
            self.multiplier
        } else {
            1
        }
    }

    /// Frames shown per real one (2 to 5): above 2, several frames are made between two real
    /// ones (experimental). A change starts the present thread again with room for them.
    pub fn set_multiplier(&mut self, multiplier: u32) {
        let multiplier = multiplier.clamp(2, interpolation::MAX_MADE as u32 + 1);
        if multiplier != self.multiplier {
            self.multiplier = multiplier;
            self.stop();
        }
    }

    /// `stop`, before the surface is configured again: what it `refused` no longer counts.
    pub fn stop_to_configure(&mut self) {
        self.refused = false;
        self.no_room = false;
        self.stop();
    }

    /// There was no room for its frames or targets: stopped, nothing it made is kept, and it
    /// is off until the surface is configured again.
    pub(super) fn out_of_room(&mut self) {
        self.stop();
        self.gpu = None;
        self.offscreen_generated = None;
        self.motion = None;
        self.no_room = true;
    }

    /// Ends frame generation's frames and present thread: before the surface is
    /// reconfigured or the renderer acquires from it itself.
    pub fn stop(&mut self) {
        self.presenter = None;
        self.extra.clear();
        self.made_share = None;
        (self.real, self.made) = (0, 0);
        self.last = None;
        self.previous = None;
        self.hand.clear();
        if let Some(motion) = &mut self.motion {
            motion.reset();
        }
        if let Some(gpu) = &mut self.gpu {
            gpu.reset = true;
        }
    }

    /// The hand for the made frame, appended to `out`: each vertex halfway between where
    /// it was on screen last frame and where it is now (the hand swings and bobs on its
    /// own, so the world's interpolation can't move it), in this frame's space
    /// (`view`: this frame's bob and view). This frame's hand where the two differ in
    /// shape (another item, the first frame).
    pub fn halfway_hand(
        &mut self,
        hand: &[crate::mesher::Vertex],
        view: Mat4,
        out: &mut Vec<crate::mesher::Vertex>,
    ) {
        let same = self.hand.len() == hand.len()
            && self
                .hand
                .iter()
                .zip(hand)
                .all(|(a, b)| a.layer == b.layer && a.uv == b.uv);
        if same {
            let back = view.inverse();
            out.extend(self.hand.iter().zip(hand).map(|(before, now)| {
                let then = self.hand_view.transform_point3(before.pos.into());
                let mid = (then + view.transform_point3(now.pos.into())) * 0.5;
                crate::mesher::Vertex {
                    pos: back.transform_point3(mid).into(),
                    ..*now
                }
            }));
        } else {
            out.extend_from_slice(hand);
        }
        self.hand.clear();
        self.hand.extend_from_slice(hand);
        self.hand_view = view;
    }

    /// This frame's entity vertices (relative to `camera`) and the entity ids of their
    /// spans (`Frame::entity_motion`), for their own motion vectors; `atlas`: the
    /// entities' textures. Before `generate`, every frame.
    pub fn track_entities(
        &mut self,
        device: &wgpu::Device,
        atlas: &wgpu::TextureView,
        entities: &[crate::mesher::Vertex],
        spans: &[(u32, u64)],
        camera: DVec3,
    ) {
        self.motion
            .get_or_insert_with(|| motion::ObjectMotion::new(device, Some(atlas.clone()), false))
            .track(entities, spans, camera);
    }

    /// This frame's unjittered clip space to the last frame's, from their `view_proj`s
    /// (relative to `camera`); `None` on the first frame.
    pub fn camera_motion(
        &mut self,
        view_proj: Mat4,
        camera: DVec3,
        warp: Option<WorldWarp>,
    ) -> Option<(Mat4, WarpedMotion)> {
        let current = view_proj.as_dmat4();
        let warp = warp.filter(WorldWarp::is_valid);
        let previous = self.previous.replace((current, camera, warp));
        previous.map(|(p, pc, pw)| {
            (
                super::world_post::reprojection(p, pc, current, camera).as_mat4(),
                WarpedMotion::new((p, pc, pw), (current, camera, warp)),
            )
        })
    }

    /// With a shader pack, the world's depth for this frame: the pack's `depthtex0` (`pack`,
    /// GL's rows and window depth, 0 at the near plane) drawn in the screen's rows and reversed,
    /// as Horizon's own world keeps its depth: `Depth32Float`, 1 at the near plane. The made
    /// frame then follows the camera over the pack's picture as over Horizon's.
    pub fn pack_depth(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        pack: &wgpu::TextureView,
        size: [u32; 2],
    ) -> wgpu::TextureView {
        let state = self
            .pack_depth
            .get_or_insert_with(|| PackDepth::new(device));
        if state.target.as_ref().is_none_or(|(s, _)| *s != size) {
            let view = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Frame generation shader pack depth"),
                    size: wgpu::Extent3d {
                        width: size[0].max(1),
                        height: size[1].max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Depth32Float,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default());
            state.target = Some((size, view));
        }
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Frame generation shader pack depth"),
            layout: &state.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(pack),
            }],
        });
        let target = state.target.as_ref().expect("made above").1.clone();
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Frame generation shader pack depth"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&state.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        target
    }

    /// Frames to draw the real and the made frame into, from the present thread's
    /// (started for this `config`'s surface) or, offscreen, the offscreen target and
    /// one of its own. `None` once the present thread failed or died: it is stopped and
    /// frame generation `paused`.
    pub fn frames(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface: Option<&Arc<wgpu::Surface<'static>>>,
        offscreen: Option<&wgpu::Texture>,
        window: &Arc<winit::window::Window>,
        config: &wgpu::SurfaceConfiguration,
    ) -> Option<(wgpu::Texture, wgpu::Texture)> {
        let Some(surface) = surface else {
            let real = offscreen.cloned().unwrap_or_else(|| frame(device, config));
            if self
                .offscreen_generated
                .as_ref()
                .is_none_or(|t| t.size() != real.size() || t.format() != config.format)
            {
                self.offscreen_generated = Some(frame(device, config));
            }
            let generated = self.offscreen_generated.clone().expect("made above");
            return Some((real, generated));
        };
        let group = self.multiplier as usize;
        if self
            .presenter
            .as_ref()
            .is_some_and(|p| p.config != *config || p.group != group)
        {
            self.presenter = None;
        }
        let presenter = self.presenter.get_or_insert_with(|| {
            Presenter::start(
                device,
                queue,
                surface.clone(),
                window.clone(),
                config,
                group,
            )
        });
        // A closed channel: the thread died. A real frame, its made one and the extra ones.
        let mut frames = Vec::with_capacity(group);
        if !presenter.failed() {
            while frames.len() < group {
                match presenter.free.recv() {
                    Ok(frame) => frames.push(frame),
                    Err(_) => break,
                }
            }
        }
        if frames.len() < group {
            self.stop();
            self.paused = true;
            return None;
        }
        let real = frames.remove(0);
        let generated = frames.remove(0);
        self.extra = frames;
        Some((real, generated))
    }

    /// The world's target at the screen's size this frame, where `Post::finish` draws, in
    /// the frame's `format`. `hdr`: HDR output, whose made frames land on the frame's targets.
    pub fn world(
        &mut self,
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        format: wgpu::TextureFormat,
        hdr: bool,
    ) -> wgpu::TextureView {
        let size = [config.width, config.height];
        // Match the attachment selected by draw_generated for both the reset
        // copy and the interpolated frame. The PQ surface is a later pass.
        let present_format = if hdr {
            format
        } else {
            config.format.remove_srgb_suffix()
        };
        if self.gpu.as_ref().is_none_or(|g| {
            g.size != size || g.format != format || g.present_format != present_format
        }) {
            let world = device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("Frame generation world"),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    // COPY_SRC: the interpolation keeps it as the previous frame.
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING
                        | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                })
                .create_view(&Default::default());
            let interpolation = interpolation::Interpolation::new(device, size);
            let present = super::world_post::Post::new(device, present_format);
            let present_world = present.bind(device, &world);
            let present_output = present.bind(device, interpolation.output());
            self.gpu = Some(Gpu {
                size,
                format,
                present_format,
                flow: optical_flow::OpticalFlow::new(device, size),
                present,
                present_world,
                present_output,
                interpolation,
                world,
                reset: true,
                made: Vec::new(),
            });
        }
        self.gpu.as_ref().expect("made above").world.clone()
    }

    /// Copy this frame's world onto `screen` for the real frame, or the made frame's
    /// (`made`, after `generate`).
    pub fn show_world(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        screen: &wgpu::TextureView,
        made: bool,
    ) {
        let gpu = self.gpu.as_ref().expect("world() ran this frame");
        let group = if made {
            &gpu.present_output
        } else {
            &gpu.present_world
        };
        gpu.present.finish_with(encoder, screen, group, None);
    }

    /// Draw the made frame's world onto `generated`. `peak`: on the float frame, the
    /// display's peak in paper whites (`OpticalFlow::dispatch`). Returns false when there is
    /// no made frame (the first after a reset): `generated` then holds this frame's world.
    pub fn generate(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        generated: &wgpu::TextureView,
        camera: &Camera,
        peak: Option<f32>,
    ) -> bool {
        let gpu = self.gpu.as_mut().expect("world() ran this frame");
        let reset = gpu.reset || camera.reproject.is_none();
        let (reproject, warped) = camera
            .reproject
            .unwrap_or((Mat4::IDENTITY, bytemuck::Zeroable::zeroed()));
        let motion = self
            .motion
            .as_mut()
            .expect("track_entities() ran this frame");
        motion.prepare(
            device,
            queue,
            camera.render_size,
            camera.jittered,
            camera.view_proj,
            reproject * camera.view_proj,
            camera.world_warp,
            warped,
        );
        let object_motion = motion.draw(device, encoder, &camera.depth, None);
        gpu.flow
            .dispatch(device, queue, encoder, &gpu.world, peak, reset);
        // Above x2, every made frame's world is kept apart (`show_made`) as the next one is made.
        let times = if self.extra.is_empty() {
            vec![0.5]
        } else {
            let n = self.multiplier;
            (1..n).map(|k| k as f32 / n as f32).collect()
        };
        let several = times.len() > 1;
        if several && gpu.made.len() < times.len() {
            let size = gpu.size;
            gpu.made = (0..times.len())
                .map(|_| {
                    let texture = device.create_texture(&wgpu::TextureDescriptor {
                        label: Some("Frame generation made frame"),
                        size: wgpu::Extent3d {
                            width: size[0],
                            height: size[1],
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::Rgba16Float,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                        view_formats: &[],
                        texture_binding_view_dimension: None,
                    });
                    let group = gpu
                        .present
                        .bind(device, &texture.create_view(&Default::default()));
                    (texture, group)
                })
                .collect();
        }
        let output = gpu.interpolation.output().texture().clone();
        let made_worlds: Vec<wgpu::Texture> = gpu.made.iter().map(|(t, _)| t.clone()).collect();
        let mut keep = |encoder: &mut wgpu::CommandEncoder, k: usize| {
            if several && let Some(target) = made_worlds.get(k) {
                encoder.copy_texture_to_texture(
                    output.as_image_copy(),
                    target.as_image_copy(),
                    output.size(),
                );
            }
        };
        gpu.interpolation.dispatch_times(
            device,
            queue,
            encoder,
            &interpolation::Inputs {
                color: &gpu.world,
                depth: &camera.depth,
                render_size: camera.render_size,
                jitter: camera.jitter,
                reproject,
                motion: warped,
                object_motion: &object_motion,
                near: camera.near,
                far: camera.far,
                fov_y: camera.fov_y,
                reset,
                flow_vectors: gpu.flow.vectors(),
                scene_change: gpu.flow.scene_change(),
                pack_hand: camera.pack_hand,
            },
            &times,
            &mut keep,
        );
        gpu.reset = false;
        if debug() == Some("motion") {
            let group = gpu.present.bind(device, &object_motion);
            gpu.present.finish_with(encoder, generated, &group, None);
            return true;
        }
        if reset {
            gpu.present
                .finish_with(encoder, generated, &gpu.present_world, None);
        } else if several {
            gpu.present
                .finish_with(encoder, generated, &gpu.made[0].1, None);
        } else {
            gpu.present
                .finish_with(encoder, generated, &gpu.present_output, None);
        }
        !reset
    }

    /// The made frames after the first this frame (a multiplier above 2), to draw with
    /// `show_made` and hand over with the rest (`present`).
    pub fn extra_frames(&self) -> Vec<wgpu::Texture> {
        self.extra.clone()
    }

    /// Draw the made frame `k` (0 is the first, `generate`'s) onto `screen`.
    pub fn show_made(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        screen: &wgpu::TextureView,
        k: usize,
    ) {
        if let Some(gpu) = self.gpu.as_ref()
            && let Some((_, group)) = gpu.made.get(k)
        {
            gpu.present.finish_with(encoder, screen, group, None);
        }
    }

    /// The present thread presented a frame.
    pub fn shown(&self) -> bool {
        self.presenter
            .as_ref()
            .is_some_and(|p| p.shown.load(Ordering::Relaxed))
    }

    /// Hand this frame's pair to the present thread, after the frame's submission: the
    /// made frame (when `made`) goes first.
    pub fn present(&mut self, real: wgpu::Texture, generated: wgpu::Texture, made: bool) {
        let now = Instant::now();
        if let Some(last) = self.last {
            // A real frame's time, smoothed: the made frame shows for half of it.
            let dt = (now - last).min(Duration::from_millis(250));
            self.interval = self.interval.mul_f32(0.9) + dt.mul_f32(0.1);
        }
        self.last = Some(now);
        self.real += 1;
        let extra = std::mem::take(&mut self.extra);
        self.made += u32::from(made && !generated_only()) * (1 + extra.len() as u32);
        if now - self.shown_since >= Duration::from_millis(500) {
            self.made_share = Some(self.made as f32 / self.real as f32);
            (self.real, self.made, self.shown_since) = (0, 0, now);
        }
        let Some(send) = self.presenter.as_ref().and_then(|p| p.send.as_ref()) else {
            return;
        };
        let group = if generated_only() {
            let mut spare = extra;
            spare.push(real);
            Group {
                made: Vec::new(),
                real: generated,
                spare,
                interval: self.interval,
            }
        } else if made {
            let mut made = vec![generated];
            made.extend(extra);
            Group {
                made,
                real,
                spare: Vec::new(),
                interval: self.interval,
            }
        } else {
            let mut spare = extra;
            spare.push(generated);
            Group {
                made: Vec::new(),
                real,
                spare,
                interval: self.interval,
            }
        };
        let _ = send.send(group);
    }
}

impl super::Renderer {
    /// A native pack's post chain on the world just drawn, with and without frame generation. Under
    /// `[frame] antialiasing = "engine"` TAA, while it is on, resolves the picture the last pass
    /// drew; else that pass draws the picture as without the key.
    pub(super) fn run_native_post(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        world: (&wgpu::TextureView, &wgpu::TextureView),
        window: [u32; 2],
        camera: glam::DVec3,
        motion: Option<&wgpu::TextureView>,
    ) {
        let Some(native) = &mut self.external else {
            return;
        };
        let taa = (self.executor.is_some_and(|c| c.chain_resolve))
            .then(|| self.world_post.taa_output())
            .flatten();
        native.run_post(external::WorldPost {
            device: &self.device,
            encoder,
            world,
            size: self.world_post.size().unwrap_or([1, 1]),
            display: self.world_post.resolved_size().unwrap_or([1, 1]),
            window,
            scene: self.ray_scene.as_ref().map(|s| (s, camera)),
            motion,
            taa,
        });
        if let Some((drawn, picture)) = taa.and_then(|_| native.taa_source()) {
            self.world_post.set_taa_source(&self.device, &drawn);
            self.world_post.resolve_taa_onto(
                &self.device,
                &self.queue,
                &mut self.uploads,
                encoder,
                picture.texture(),
                self.own_timing.as_mut(),
            );
        } else if taa.is_some() {
            // No video memory for the pack's targets: the history skips this frame, so it starts again.
            self.world_post.forget_history();
        }
    }

    /// Frame generation's part of a frame once the world is drawn (`scaled`): the world at the
    /// screen's size becomes the real frame's on `view_target` (`target`'s), and the made
    /// frame is drawn onto `generated`, the hand and HUD over it (`overlay`) as over the real
    /// one. Returns whether there is a made frame.
    ///
    /// With HDR output the made frame's world is light, as the real one's: it takes the frame
    /// first and goes through the same passes, the tone curve, the HUD's layer and the last
    /// pass into `generated`, so the two match in brightness, tone curve and HUD; then this
    /// frame's world takes the frame. Under `HORIZON_FRAMEGEN_DEBUG` it is the made frame's
    /// world again, so screenshots, drawn from HDR's targets, show the made frame too.
    pub(super) fn draw_generated(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &super::Frame,
        camera: &Camera,
        overlay: &super::Overlay,
        (view_target, target, generated): (&wgpu::TextureView, &wgpu::Texture, &wgpu::Texture),
        pack_drew_world: bool,
    ) -> bool {
        let format = self.output.frame.format;
        let world = self
            .frame_gen
            .world(&self.device, &self.config, format, self.hdr.is_some());
        // A native pack composes the picture itself: its post chain ran in the
        // frame (`run_post` on the scaled world), and its output pass replaces
        // the engine's resolve wherever the picture lands — the frame's world
        // (what optical flow and the interpolation see, at the frame's format)
        // and the real frame — so no vanilla picture leaks into the made ones.
        let native_tonemap = self.executor.is_some() && self.external.is_some() && !frame.title;
        // A pack without post passes reads the engine's resolve of the world.
        let engine_resolve = self.executor.as_ref().is_some_and(|c| c.engine_resolve);
        let resolved = (native_tonemap && engine_resolve)
            .then(|| {
                (self.world_post).resolve_taa_staged(
                    &self.device,
                    &self.queue,
                    &mut self.uploads,
                    encoder,
                    self.own_timing.as_mut(),
                )
            })
            .flatten()
            .or_else(|| {
                let fxaa = (native_tonemap && engine_resolve && self.world_post.antialias)
                    .then(|| self.world_post.resolved(&self.device))
                    .flatten()?;
                self.world_post.finish(
                    &self.device,
                    &self.queue,
                    &mut self.uploads,
                    encoder,
                    &fxaa,
                    self.own_timing.as_mut(),
                );
                Some(fxaa)
            });
        if !native_tonemap {
            // A shader pack's `final` drew the world there already (`pack_post::run`); else
            // through NVIDIA DLSS when it runs (`finish_world`), Majestic's.
            if !pack_drew_world {
                self.finish_world(encoder, &world);
            }
        } else {
            let native = self.external.as_mut().expect("checked above");
            native.run_output(external::WorldOutput {
                device: &self.device,
                encoder,
                screen: &world,
                resolved: resolved.as_ref(),
            });
        }
        let peak = self
            .hdr
            .as_ref()
            .map(|h| (h.peak / h.paper_white.max(1.0)).max(1.0));
        let generated_view = generated.create_view(&wgpu::TextureViewDescriptor {
            format: Some(generated.format().remove_srgb_suffix()),
            ..Default::default()
        });
        let made_onto = match peak {
            Some(_) => (view_target, target),
            None => {
                if native_tonemap {
                    let native = self.external.as_mut().expect("checked above");
                    native.run_output(external::WorldOutput {
                        device: &self.device,
                        encoder,
                        screen: view_target,
                        resolved: resolved.as_ref(),
                    });
                } else {
                    self.frame_gen.show_world(encoder, view_target, false);
                }
                (&generated_view, generated)
            }
        };
        let (device, queue) = (&self.device, &self.queue);
        let made = self
            .frame_gen
            .generate(device, queue, encoder, made_onto.0, camera, peak);
        // With HDR output, a reset's world too under the debug view, which shows `generated`.
        if made || peak.is_some() && generated_only() {
            self.draw_overlay(encoder, frame, made_onto.0, made_onto.1, overlay);
            if let Some(hdr) = &self.hdr {
                hdr.present_staged(&mut self.uploads, encoder, generated, None);
            }
        }
        // Above x2, the made frames after the first (Majestic's DLSS x3/x4 and FSR's): each takes
        // its world, the hand and HUD over it and, with HDR output, the frame's last pass, as the
        // first does.
        if made && !generated_only() {
            for (i, extra) in self.frame_gen.extra_frames().into_iter().enumerate() {
                let extra_view = extra.create_view(&wgpu::TextureViewDescriptor {
                    format: Some(extra.format().remove_srgb_suffix()),
                    ..Default::default()
                });
                let (onto_view, onto) = match peak {
                    Some(_) => (view_target, target),
                    None => (&extra_view, &extra),
                };
                self.frame_gen.show_made(encoder, onto_view, i + 1);
                self.draw_overlay(encoder, frame, onto_view, onto, overlay);
                if let Some(hdr) = &self.hdr {
                    hdr.present_staged(&mut self.uploads, encoder, &extra, None);
                }
            }
        }
        if peak.is_some() {
            let debug = made && generated_only();
            if native_tonemap && !debug {
                let native = self.external.as_mut().expect("checked above");
                native.run_output(external::WorldOutput {
                    device: &self.device,
                    encoder,
                    screen: view_target,
                    resolved: None,
                });
            } else {
                self.frame_gen.show_world(encoder, view_target, debug);
            }
        }
        made
    }

    /// Hands this frame's pair to the present thread (`FrameGen::present`); once it has
    /// presented, HDR output has shown a frame (`hdr_start`).
    pub(super) fn present_generated(
        &mut self,
        real: wgpu::Texture,
        generated: wgpu::Texture,
        made: bool,
    ) {
        self.frame_gen.present(real, generated, made);
        if self.frame_gen.shown() {
            self.drop_hdr_marker();
        }
    }
}

/// A frame to present in the swapchain's format. With HDR this receives
/// the last pass, after the world and overlays have been drawn.
fn frame(device: &wgpu::Device, config: &wgpu::SurfaceConfiguration) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Frame generation frame"),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &config.view_formats,
        texture_binding_view_dimension: None,
    })
}

/// One real frame's frames for the present thread: the `made` ones and then the `real` one,
/// spread evenly over an `interval` (the first now); `spare` goes straight back.
struct Group {
    made: Vec<wgpu::Texture>,
    real: wgpu::Texture,
    spare: Vec<wgpu::Texture>,
    interval: Duration,
}

/// Waits until `due`: a sleep to a millisecond before, then a spin, so that the made frames
/// show evenly spaced (a sleep alone can be late by a scheduler tick).
fn wait_until(due: Instant) {
    let now = Instant::now();
    if due <= now {
        return;
    }
    if let Some(sleep) = (due - now).checked_sub(Duration::from_millis(1)) {
        thread::sleep(sleep);
    }
    while Instant::now() < due {
        std::hint::spin_loop();
    }
}

/// Whether the present thread may call `Window::pre_present_notify`.
///
/// On macOS winit implements that call as `dispatch_sync` onto the main queue,
/// and the callback it runs there is empty. This thread is not the main thread.
/// The main thread is blocked in the pair channel until `show` returns, so the
/// sync never runs and the window stops (spinning cursor). Wayland is the
/// platform that uses the notify.
fn notify_before_present(vsync: bool) -> bool {
    vsync && cfg!(not(target_os = "macos"))
}

/// The thread that copies frames to the swapchain and presents them on time.
struct Presenter {
    config: wgpu::SurfaceConfiguration,
    /// Frames per group (the multiplier): the pool holds `GROUPS` of them.
    group: usize,
    send: Option<mpsc::SyncSender<Group>>,
    free: mpsc::Receiver<wgpu::Texture>,
    /// The surface gave something other than a frame: the renderer takes it back.
    failed: Arc<AtomicBool>,
    /// A frame was presented.
    shown: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Presenter {
    fn start(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        surface: Arc<wgpu::Surface<'static>>,
        window: Arc<winit::window::Window>,
        config: &wgpu::SurfaceConfiguration,
        group: usize,
    ) -> Self {
        // One group waiting at most: the renderer then waits as for a swapchain image.
        let (send, receive) = mpsc::sync_channel::<Group>(1);
        let (give, free) = mpsc::channel();
        for _ in 0..GROUPS * group {
            let _ = give.send(frame(device, config));
        }
        let (device, queue) = (device.clone(), queue.clone());
        let vsync = config.present_mode == wgpu::PresentMode::Fifo;
        let failed = Arc::new(AtomicBool::new(false));
        let failed_here = failed.clone();
        let shown = Arc::new(AtomicBool::new(false));
        let shown_here = shown.clone();
        let thread = thread::Builder::new()
            .name("Frame generation present".into())
            .spawn(move || {
                let show = |texture: &wgpu::Texture| {
                    if failed_here.load(Ordering::Relaxed) {
                        return;
                    }
                    // Anything but a frame (outdated, lost, occluded...): the renderer
                    // stops this thread and acquires itself, handling it as it does
                    // without frame generation. A suboptimal frame still shows.
                    // This runs off the main thread. On macOS the Metal acquire must
                    // not call into AppKit here, and `nextDrawable` must be able to
                    // time out: the main thread waits on this thread for targets.
                    let target = match surface.get_current_texture() {
                        wgpu::CurrentSurfaceTexture::Success(t) => t,
                        wgpu::CurrentSurfaceTexture::Suboptimal(t) => {
                            failed_here.store(true, Ordering::Relaxed);
                            t
                        }
                        _ => {
                            failed_here.store(true, Ordering::Relaxed);
                            return;
                        }
                    };
                    let mut encoder = device.create_command_encoder(&Default::default());
                    encoder.copy_texture_to_texture(
                        texture.as_image_copy(),
                        target.texture.as_image_copy(),
                        target.texture.size(),
                    );
                    queue.submit([encoder.finish()]);
                    if notify_before_present(vsync) {
                        window.pre_present_notify();
                    }
                    queue.present(target);
                    shown_here.store(true, Ordering::Relaxed);
                };
                while let Ok(group) = receive.recv() {
                    // The made frames and the real one, a share of the interval apart each.
                    let shown = group.made.len() as u32 + 1;
                    let start = Instant::now();
                    for (k, made) in group.made.into_iter().enumerate() {
                        wait_until(start + group.interval * k as u32 / shown);
                        show(&made);
                        let _ = give.send(made);
                    }
                    if shown > 1 {
                        wait_until(start + group.interval * (shown - 1) / shown);
                    }
                    show(&group.real);
                    let _ = give.send(group.real);
                    for spare in group.spare {
                        let _ = give.send(spare);
                    }
                }
            })
            .expect("spawn the frame generation present thread");
        Self {
            config: config.clone(),
            group,
            send: Some(send),
            free,
            failed,
            shown,
            thread: Some(thread),
        }
    }

    /// The surface failed it or the thread died (a panic).
    fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed) || self.thread.as_ref().is_none_or(|t| t.is_finished())
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        self.send = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesher::Vertex;
    use glam::Vec3;

    fn vertex(pos: Vec3) -> Vertex {
        Vertex {
            pos: pos.into(),
            ..bytemuck::Zeroable::zeroed()
        }
    }

    /// macOS must not hop to the main queue from the present thread. That hop is
    /// what froze the window with upscaling and frame generation on.
    #[test]
    fn the_present_thread_does_not_wait_on_the_main_queue() {
        assert!(!notify_before_present(false));
        assert_eq!(notify_before_present(true), cfg!(not(target_os = "macos")));
    }

    /// A swing lands halfway; a hand still on screen while the camera turns stays still;
    /// another item shows as it is.
    #[test]
    fn the_made_frame_s_hand_is_halfway_on_screen() {
        let mut fg = FrameGen::new(true);
        let mut out = Vec::new();
        fg.halfway_hand(
            &[vertex(Vec3::new(0.0, 0.0, -1.0))],
            Mat4::IDENTITY,
            &mut out,
        );
        fg.halfway_hand(
            &[vertex(Vec3::new(0.4, 0.0, -1.0))],
            Mat4::IDENTITY,
            &mut out,
        );
        assert!((Vec3::from(out[1].pos) - Vec3::new(0.2, 0.0, -1.0)).length() < 1e-6);
        // The camera turned: the vertex turned with it, the same on screen.
        let turned = Mat4::from_rotation_y(0.3);
        let on_screen = Vec3::new(0.4, 0.0, -1.0);
        let pos = turned.inverse().transform_point3(on_screen);
        fg.halfway_hand(&[vertex(pos)], turned, &mut out);
        assert!((Vec3::from(out[2].pos) - pos).length() < 1e-6);
        let mut other = vertex(Vec3::ZERO);
        other.uv = [0.5, 0.5];
        fg.halfway_hand(&[other], turned, &mut out);
        assert_eq!(out[3].pos, [0.0; 3]);
    }
}

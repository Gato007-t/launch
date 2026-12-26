//! NVIDIA DLSS Frame Generation (Majestic Edition): the real one, NVIDIA's `nvngx_dlssg.dll` on
//! the GPU's optical flow and Tensor Cores, through NVIDIA Streamline 2.14.16 (`horizon-streamline`).
//! x2 on a GeForce RTX 40, up to x4 on an RTX 50: the setting asks for x2, x3 or x4 and the driver
//! says how many frames it makes (`numFramesToGenerateMax`); more than it allows runs at its most.
//!
//! Only on Vulkan, only when the setting was a DLSS mode when the game started: Vulkan's instance
//! is then made through Streamline's `sl.interposer.dll` ([`instance`]), whose device, present and
//! acquire make and show the frames between the game's. Each frame the game hands it:
//! - the camera (`sl::Constants`): projection, reprojection to the previous frame, position;
//! - the depth and the motion vectors at the world's size (the camera's, and each mob's, player's
//!   and item's own from the motion guide), from one pass here (`dlss_motion::INPUTS_WGSL`, Horizon's TAA reprojection as `dlss.rs` writes it for DLSS), from Horizon's
//!   depth or a shader pack's `depthtex0`;
//! - the world as shown before the hand and HUD (the HUD-less colour), so the HUD is not moved
//!   with the world. With HDR output the frame's light is not what the screen gets, so there it is
//!   not handed over;
//! - Reflex's sleep and the PC Latency markers around the simulation, the render submission and
//!   the present, as DLSS-G requires.
//!
//! VSync stays off while it runs (DLSS-G on Vulkan presents without it; `Renderer::set_present_mode`).

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use glam::{DMat4, DVec3, Mat4};
use horizon_streamline as sl;

use super::output::FrameGenerationReport;

/// The player chose a DLSS mode (`Graphics::frame_generation`), set before the renderer opens its
/// device: only then is Vulkan's instance made through Streamline.
static WANTED: AtomicBool = AtomicBool::new(false);
/// Vulkan's instance was made through Streamline: a device on it can run DLSS-G.
static THROUGH_STREAMLINE: AtomicBool = AtomicBool::new(false);
/// Why DLSS-G isn't running, for the settings' text.
static REPORT: Mutex<Option<FrameGenerationReport>> = Mutex::new(None);

pub fn set_wanted(wanted: bool) {
    WANTED.store(wanted, Ordering::Relaxed);
}

fn report(report: FrameGenerationReport) {
    *REPORT.lock().unwrap_or_else(|e| e.into_inner()) = Some(report);
}

/// What the settings say about DLSS-G on a renderer that has none running.
pub fn not_running() -> FrameGenerationReport {
    REPORT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .unwrap_or(FrameGenerationReport::NotStarted)
}

/// Vulkan's instance through Streamline, when a DLSS mode is wanted and `backends` is Vulkan
/// alone; `None` makes the ordinary instance (DLSS Super Resolution's, or wgpu's).
pub(super) fn instance(
    backends: wgpu::Backends,
    descriptor: &wgpu::InstanceDescriptor,
) -> Option<wgpu::Instance> {
    if !WANTED.load(Ordering::Relaxed) || backends != wgpu::Backends::VULKAN {
        return None;
    }
    let streamline = match sl::Streamline::start() {
        Ok(streamline) => streamline,
        Err(e) => {
            log::warn!("Majestic renderer: DLSS Frame Generation can't start ({e})");
            report(if e.contains("not beside the game") {
                FrameGenerationReport::Missing
            } else {
                FrameGenerationReport::Unsupported
            });
            return None;
        }
    };
    match streamline.create_instance(descriptor) {
        Ok(instance) => {
            log::info!("Majestic renderer: Vulkan instance through NVIDIA Streamline (DLSS-G)");
            THROUGH_STREAMLINE.store(true, Ordering::Relaxed);
            // DLSS Super Resolution opens its device on this instance too.
            super::dlss::instance_shared();
            Some(instance)
        }
        Err(e) => {
            log::warn!("Majestic renderer: no Vulkan instance through Streamline ({e})");
            report(FrameGenerationReport::Unsupported);
            None
        }
    }
}

/// `dlss_motion::INPUTS_WGSL`'s `Inputs`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct InputsUniform {
    reproject: [[f32; 4]; 4],
    jitter: [f32; 4],
}

const MOTION_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;

/// A texture and its view.
struct Kept {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

fn kept(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> Kept {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    Kept { texture, view }
}

/// The textures of one frame handed to DLSS-G.
#[derive(Default)]
struct Handed {
    /// Motion vectors and depth at the world's size, the HUD-less colour at the screen's.
    inputs: Option<([u32; 2], Kept, Kept)>,
    hudless: Option<Kept>,
    /// Until when DLSS-G reads them (`sl::State::inputs_read`), when it works beside the game.
    read: Option<(u64, u64)>,
}

/// Frames' textures kept apart while DLSS-G works beside the game: the ones written now were
/// handed over this many presents ago, so there is nothing left to wait for.
const HANDED: usize = 3;

/// The camera this frame, for `sl::Constants`.
pub struct Camera {
    /// The world's projection and its camera-relative view (the pose in it), without jitter.
    pub projection: Mat4,
    pub view: Mat4,
    pub position: DVec3,
    pub jitter_clip: [f32; 2],
    pub jitter_pixels: [f32; 2],
    pub near: f32,
    pub far: f32,
    pub fov_y: f32,
    pub aspect: f32,
}

/// DLSS-G on this renderer's device.
pub struct DlssG {
    session: sl::Session,
    /// The token of the frame being made, and the last marker it was given (`Marker as u32`).
    frame: Option<(sl::Frame, Option<u32>)>,
    index: u32,
    /// Made frames per real one the player chose (0: off), and what Streamline was last told.
    pub wanted: u32,
    told: Option<sl::Options>,
    /// What DLSS-G reported last, read once a second.
    pub state: sl::State,
    read_at: Option<std::time::Instant>,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    /// What `objects` reads on a frame without them.
    no_objects: wgpu::TextureView,
    /// DLSS-G makes its frames while the game's next one draws, instead of holding its queue
    /// (`HORIZON_DLSSG_PARALLEL=1`, to measure it): `handed` then takes turns.
    parallel: bool,
    handed: [Handed; HANDED],
    /// The one of this frame.
    now: usize,
    /// Textures replaced at another size, and the presents they are kept for: DLSS-G may still
    /// be reading them.
    replaced: Vec<(u32, Kept)>,
    /// The last frame's unjittered `view_proj` and camera, for the reprojection.
    previous: Option<(DMat4, DVec3)>,
    /// This frame's reprojection and whether the history starts again, once `inputs` ran.
    this_frame: Option<([[f32; 4]; 4], bool)>,
    /// The HUD-less colour is this frame's, and how its last use left it.
    hudless_this_frame: Option<sl::Layout>,
    /// Said once each.
    warned: std::collections::HashSet<&'static str>,
}

impl DlssG {
    /// DLSS-G on `device`, when its instance was made through Streamline and the GPU can run it.
    pub fn new(device: &wgpu::Device, adapter: &wgpu::Adapter) -> Option<Self> {
        if !THROUGH_STREAMLINE.load(Ordering::Relaxed)
            || adapter.get_info().backend != wgpu::Backend::Vulkan
        {
            return None;
        }
        let streamline = sl::Streamline::start().ok()?;
        if let Err(e) = streamline.supported(adapter) {
            log::warn!("Majestic renderer: DLSS Frame Generation is not supported here ({e})");
            report(FrameGenerationReport::Unsupported);
            return None;
        }
        let session = match streamline.session(adapter) {
            Ok(session) => session,
            Err(e) => {
                log::warn!("Majestic renderer: DLSS Frame Generation did not start ({e})");
                report(FrameGenerationReport::Unsupported);
                return None;
            }
        };
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("DLSS-G inputs"),
            source: wgpu::ShaderSource::Wgsl(super::dlss_motion::INPUTS_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("DLSS-G inputs"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("DLSS-G inputs"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let target = |format| {
            Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("DLSS-G inputs"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[target(MOTION_FORMAT), target(DEPTH_FORMAT)],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("DLSS-G inputs"),
            size: std::mem::size_of::<InputsUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let state = session.state().unwrap_or_default();
        log::info!(
            "Majestic renderer: DLSS Frame Generation ready (up to {} made frames per real one, x{})",
            state.max_generated,
            state.max_generated + 1
        );
        Some(Self {
            session,
            frame: None,
            index: 0,
            wanted: 0,
            told: None,
            state,
            read_at: None,
            pipeline,
            layout,
            uniform,
            no_objects: super::dlss_motion::no_objects(device),
            parallel: std::env::var_os("HORIZON_DLSSG_PARALLEL").is_some_and(|v| v == "1"),
            handed: Default::default(),
            now: 0,
            replaced: Vec::new(),
            previous: None,
            this_frame: None,
            hudless_this_frame: None,
            warned: Default::default(),
        })
    }

    /// What the settings say about it.
    pub fn report(&self) -> FrameGenerationReport {
        FrameGenerationReport::Running {
            max: self.state.max_generated,
            problem: self.state.problem(),
        }
    }

    /// Made frames per real one this frame: what the player chose, within what the GPU allows.
    pub(super) fn generated(&self) -> u32 {
        match self.state.max_generated {
            0 => self.wanted.min(1),
            max => self.wanted.min(max),
        }
    }

    fn warn(&mut self, what: &'static str, e: String) {
        if self.warned.insert(what) {
            log::warn!("Majestic renderer: DLSS Frame Generation: {what} ({e})");
        }
    }

    /// This frame's token, and Reflex's sleep and the simulation's start for a new one.
    fn token(&mut self) -> Option<&sl::Frame> {
        if self.frame.is_none() {
            self.index = self.index.wrapping_add(1);
            match self.session.new_frame(self.index) {
                Ok(frame) => {
                    if let Err(e) = self.session.sleep(&frame) {
                        self.warn("Reflex's sleep", e);
                    }
                    self.frame = Some((frame, None));
                    self.mark(sl::Marker::SimulationStart);
                }
                Err(e) => {
                    self.warn("no frame token", e);
                    return None;
                }
            }
        }
        self.frame.as_ref().map(|(frame, _)| frame)
    }

    /// `marker` on this frame's token, once and in order.
    fn mark(&mut self, marker: sl::Marker) {
        if self.token().is_none() {
            return;
        }
        let (frame, last) = self.frame.as_mut().expect("made above");
        if last.is_some_and(|last| last >= marker as u32) {
            return;
        }
        *last = Some(marker as u32);
        if let Err(e) = self.session.marker(frame, marker) {
            self.warn("a latency marker", e);
        }
    }

    /// The frame's drawing starts: the simulation before it ended.
    pub fn begin(&mut self) {
        self.mark(sl::Marker::SimulationEnd);
        self.mark(sl::Marker::RenderSubmitStart);
        self.this_frame = None;
        self.hudless_this_frame = None;
    }

    /// Depth and motion vectors from this frame's world `depth` (Horizon's, or a shader pack's
    /// `pack` one), at its size. `objects`: the motion guide's, in the screen's rows.
    #[allow(clippy::too_many_arguments)]
    pub fn inputs(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        pack: bool,
        objects: Option<&wgpu::TextureView>,
        camera: &Camera,
    ) {
        if self.generated() == 0 {
            return;
        }
        let extent = depth.texture().size();
        let size = [extent.width, extent.height];
        let handed = &mut self.handed[self.now];
        if let Some(read) = handed.read.take() {
            sl::wait_inputs_read(queue, read);
        }
        if handed.inputs.as_ref().is_none_or(|(s, _, _)| *s != size) {
            let usage =
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
            let old = handed.inputs.replace((
                size,
                kept(device, "DLSS-G motion vectors", size, MOTION_FORMAT, usage),
                kept(device, "DLSS-G depth", size, DEPTH_FORMAT, usage),
            ));
            if let Some((_, motion, depth)) = old
                && self.parallel
            {
                self.replaced
                    .extend([motion, depth].map(|kept| (2 * HANDED as u32, kept)));
            }
        }
        let view_proj = (camera.projection * camera.view).as_dmat4();
        let reprojection = self.previous.map(|(previous, previous_camera)| {
            super::world_post::reprojection(previous, previous_camera, view_proj, camera.position)
        });
        self.previous = Some((view_proj, camera.position));
        let (reproject, reset) = match reprojection {
            Some(r) => (r.as_mat4().to_cols_array_2d(), false),
            None => (Mat4::IDENTITY.to_cols_array_2d(), true),
        };
        let jitter = camera.jitter_clip;
        queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&InputsUniform {
                reproject,
                jitter: [
                    jitter[0],
                    jitter[1],
                    if pack { 1.0 } else { 0.0 },
                    if objects.is_some() { 1.0 } else { 0.0 },
                ],
            }),
        );
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("DLSS-G inputs"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(depth),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(
                        objects.unwrap_or(&self.no_objects),
                    ),
                },
            ],
        });
        let (_, motion, depth_copy) = self.handed[self.now].inputs.as_ref().expect("made above");
        let attachment = |view| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })
        };
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("DLSS-G inputs"),
                color_attachments: &[attachment(&motion.view), attachment(&depth_copy.view)],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        self.this_frame = Some((reproject, reset));
    }

    /// Where the caller puts this frame's world as the screen shows it, without the hand and the
    /// HUD: DLSS-G tells them apart by it, so everything else has to be as shown (HDR, the
    /// vignette). `size` and `format` are the swapchain's; `drawn` says that a render pass wrote
    /// it last, else a copy. `None` when it isn't wanted.
    pub fn hudless(
        &mut self,
        device: &wgpu::Device,
        size: [u32; 2],
        format: wgpu::TextureFormat,
        drawn: bool,
    ) -> Option<(wgpu::Texture, wgpu::TextureView)> {
        if self.generated() == 0 || self.this_frame.is_none() {
            return None;
        }
        let handed = &mut self.handed[self.now];
        if handed.hudless.as_ref().is_none_or(|h| {
            let had = h.texture.size();
            [had.width, had.height] != size || h.texture.format() != format
        }) {
            let old = handed.hudless.replace(kept(
                device,
                "DLSS-G HUD-less colour",
                size,
                format,
                wgpu::TextureUsages::COPY_DST
                    | wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
            ));
            if let Some(old) = old
                && self.parallel
            {
                self.replaced.push((2 * HANDED as u32, old));
            }
        }
        self.hudless_this_frame = Some(if drawn {
            sl::Layout::ColorAttachment
        } else {
            sl::Layout::TransferDst
        });
        (handed.hudless.as_ref()).map(|kept| (kept.texture.clone(), kept.view.clone()))
    }

    /// The camera, the tagged textures and the options, before the frame is submitted. Without
    /// `inputs` this frame (the title screen, a recording), the made frames are off.
    pub fn hand_over(&mut self, camera: &Camera) {
        let generated = if self.this_frame.is_some() {
            self.generated()
        } else {
            0
        };
        let options = sl::Options {
            generated,
            parallel: self.parallel,
        };
        if self.told != Some(options) {
            match self.session.set_options(options) {
                Ok(()) => {
                    log::info!(
                        "Majestic renderer: DLSS Frame Generation {}",
                        match generated {
                            0 => "off".to_string(),
                            n if self.parallel =>
                                format!("on, x{}, beside the next frame", n + 1),
                            n => format!("on, x{}", n + 1),
                        }
                    );
                    self.told = Some(options);
                }
                Err(e) => self.warn("its options", e),
            }
        }
        if !self.parallel && self.read_at.is_none_or(|t| t.elapsed().as_secs() >= 1) {
            self.read_at = Some(std::time::Instant::now());
            if let Ok(state) = self.session.state() {
                self.state = state;
            }
        }
        let Some((reproject, reset)) = self.this_frame else {
            return;
        };
        if self.token().is_none() {
            return;
        }
        let handed = &self.handed[self.now];
        let Some((size, motion, depth)) = handed.inputs.as_ref().map(|(s, m, d)| (*s, m, d))
        else {
            return;
        };
        let previous_to_current = Mat4::from_cols_array_2d(&reproject).inverse();
        let rotation = camera.view;
        let row = |i: usize| {
            let r = rotation.row(i);
            [r.x, r.y, r.z]
        };
        let back = row(2);
        let constants = sl::Constants {
            view_to_clip: camera.projection.to_cols_array_2d(),
            clip_to_view: camera.projection.inverse().to_cols_array_2d(),
            clip_to_previous_clip: reproject,
            previous_clip_to_clip: previous_to_current.to_cols_array_2d(),
            jitter: camera.jitter_pixels,
            motion_scale: [1.0 / size[0] as f32, 1.0 / size[1] as f32],
            camera_position: camera.position.as_vec3().to_array(),
            camera_up: row(1),
            camera_right: row(0),
            camera_forward: [-back[0], -back[1], -back[2]],
            near: camera.near,
            far: camera.far,
            fov: camera.fov_y,
            aspect: camera.aspect,
            depth_inverted: true,
            reset,
        };
        let Some((frame, _)) = self.frame.as_ref() else {
            return;
        };
        let mut tags = vec![
            sl::Tag {
                buffer: sl::Buffer::Depth,
                texture: &depth.texture,
                view: &depth.view,
                layout: sl::Layout::ColorAttachment,
                area: None,
            },
            sl::Tag {
                buffer: sl::Buffer::MotionVectors,
                texture: &motion.texture,
                view: &motion.view,
                layout: sl::Layout::ColorAttachment,
                area: None,
            },
        ];
        if let Some(layout) = self.hudless_this_frame
            && let Some(hudless) = &handed.hudless
        {
            tags.push(sl::Tag {
                buffer: sl::Buffer::HudlessColor,
                texture: &hudless.texture,
                view: &hudless.view,
                layout,
                area: None,
            });
        }
        let constants_set = self.session.set_constants(frame, &constants);
        let tagged = self.session.tag(frame, &tags);
        if let Err(e) = constants_set {
            self.warn("the camera's constants", e);
        }
        if let Err(e) = tagged {
            self.warn("its textures", e);
        }
    }

    /// The frame's commands were submitted.
    pub fn submitted(&mut self) {
        self.mark(sl::Marker::RenderSubmitEnd);
    }

    /// Around the present: Streamline's present shows the made frames before the real one.
    pub fn presenting(&mut self) {
        self.mark(sl::Marker::PresentStart);
    }

    /// The frame was presented: the next one gets its token, Reflex's sleep and its start.
    pub fn presented(&mut self) {
        self.mark(sl::Marker::PresentEnd);
        if self.parallel {
            self.replaced.retain_mut(|(presents, _)| {
                *presents -= 1;
                *presents > 0
            });
            // Asked after every present: until when its textures are read.
            if let Ok(state) = self.session.state() {
                self.state = state;
            }
            if self.this_frame.is_some() {
                self.handed[self.now].read = self.state.inputs_read;
                self.now = (self.now + 1) % HANDED;
            }
        }
        self.frame = None;
        self.token();
    }

    /// Whether VSync must stay off: DLSS-G on Vulkan presents without it.
    pub fn needs_vsync_off(&self) -> bool {
        self.wanted > 0
    }

    /// A frame without DLSS-G's inputs (`inputs` did not run): the next one starts its history
    /// again.
    pub fn skipped(&mut self) {
        self.previous = None;
    }
}

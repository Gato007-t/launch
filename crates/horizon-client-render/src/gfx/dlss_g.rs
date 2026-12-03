//! NVIDIA DLSS Frame Generation (Fantastic Edition): the real one, NVIDIA's `nvngx_dlssg.dll` on
//! the GPU's optical flow and Tensor Cores, through NVIDIA Streamline 2.14.16 (`horizon-streamline`).
//! x2 on a GeForce RTX 40, up to x4 on an RTX 50: the setting asks for x2, x3 or x4 and the driver
//! says how many frames it makes (`numFramesToGenerateMax`); more than it allows runs at its most.
//!
//! Only on Vulkan, only when the setting was a DLSS mode when the game started: Vulkan's instance
//! is then made through Streamline's `sl.interposer.dll` ([`instance`]), whose device, present and
//! acquire make and show the frames between the game's. Each frame the game hands it:
//! - the camera (`sl::Constants`): projection, reprojection to the previous frame, position;
//! - the depth and the camera's motion vectors at the world's size, from one pass here
//!   (`INPUTS_WGSL`, Horizon's TAA reprojection as `dlss.rs` writes it for DLSS), from Horizon's
//!   depth or a shader pack's `depthtex0`;
//! - the world as shown before the hand and HUD (the HUD-less colour), so the HUD is not moved
//!   with the world. With HDR output the frame's light is not what the screen gets, so there it is
//!   not handed over;
//! - Reflex's sleep and the PC Latency markers around the simulation, the render submission and
//!   the present, as DLSS-G requires.
//!
//! VSync stays off while it runs (DLSS-G on Vulkan presents without it; `Renderer::set_present_mode`).

use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicBool, AtomicU32, Ordering},
};
use std::time::Duration;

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
            log::warn!("Horizon renderer: DLSS Frame Generation can't start ({e})");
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
            log::info!("Horizon renderer: Vulkan instance through NVIDIA Streamline (DLSS-G)");
            THROUGH_STREAMLINE.store(true, Ordering::Relaxed);
            // DLSS Super Resolution opens its device on this instance too.
            super::dlss::instance_shared();
            Some(instance)
        }
        Err(e) => {
            log::warn!("Horizon renderer: no Vulkan instance through Streamline ({e})");
            report(FrameGenerationReport::Unsupported);
            None
        }
    }
}

/// The depth and motion vectors DLSS-G reads, at the world's size: one triangle over the target;
/// each pixel's motion is from this frame's (unjittered) position to the previous frame's, in
/// pixels, and its depth Horizon's (1 at the near plane). A shader pack's depth (`pack`) is GL's:
/// its rows upside down and 0 at the near plane.
const INPUTS_WGSL: &str = "
struct Inputs {
    reproject: mat4x4<f32>,
    // xy: this frame's jitter in clip space; z: 1 for a shader pack's depth.
    jitter: vec4<f32>,
}
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> inputs: Inputs;

struct Out {
    @location(0) motion: vec4<f32>,
    @location(1) depth: f32,
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) p: vec4<f32>) -> Out {
    let size = vec2<f32>(textureDimensions(depth));
    let last = vec2<i32>(textureDimensions(depth)) - 1;
    let pack = inputs.jitter.z > 0.5;
    var at = vec2<i32>(p.xy);
    if pack {
        at.y = last.y - at.y;
    }
    var d = textureLoad(depth, clamp(at, vec2<i32>(0), last), 0);
    if pack {
        d = 1.0 - d;
    }
    // The point this pixel shows, without the jitter that moved it.
    let uv = p.xy / size - inputs.jitter.xy * vec2(0.5, -0.5);
    let ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let previous = inputs.reproject * vec4(ndc, d, 1.0);
    let before = vec2(0.5, -0.5) * previous.xy / previous.w + 0.5;
    var out: Out;
    out.motion = vec4((before - uv) * size, 0.0, 0.0);
    // A shader pack's first-person hand (its depth scaled by `MC_HAND_DEPTH`, 0.4375 to
    // 0.5625) stays where it is on screen while the camera turns.
    if pack && d >= 0.4375 && d <= 0.5625 {
        out.motion = vec4(0.0);
    }
    out.depth = d;
    return out;
}
";

/// `INPUTS_WGSL`'s `Inputs`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct InputsUniform {
    reproject: [[f32; 4]; 4],
    jitter: [f32; 4],
}

use super::frame_gen::present_inputs::{self, DEPTH_FORMAT, MOTION_FORMAT, PresentInputs};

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
    });
    let view = texture.create_view(&Default::default());
    Kept { texture, view }
}

/// Frames in flight with frame generation's present thread (`frame_gen::GROUPS`): what a frame
/// tags must stay until its last present, while the next frames are drawn.
const SLOTS: usize = 3;

/// One frame's tagged textures: motion vectors and depth at the world's size (the real frame's,
/// and in the hybrid mode each made frame's, `present_inputs.rs`), and a HUD-less colour for each
/// of its presents (the hybrid mode's made frames, then the real one; one otherwise).
#[derive(Default)]
struct Slot {
    inputs: Option<([u32; 2], Kept, Kept)>,
    made: Vec<(Kept, Kept)>,
    hudless: Vec<Kept>,
    /// When DLSS-G is through with the textures of the slot's last present (`after_present`):
    /// with DLSS-G beside the game's queue (`DlssG::parallel`), the slot's next frame waits on it
    /// before drawing into them (`DlssG::begin`).
    fence: Arc<Mutex<Option<sl::InputsFence>>>,
}

/// What DLSS-G showed for each present (`sl::State::presented`: 2 when its frame went ahead of
/// it, 1 when it dropped it), added up between two reads of its state (`hand_over_options`).
#[derive(Default)]
struct PresentCounts {
    presents: AtomicU32,
    shown: AtomicU32,
}

impl PresentCounts {
    /// Frames shown per present since the last call; `None` without presents.
    fn take(&self) -> Option<f32> {
        let presents = self.presents.swap(0, Ordering::Relaxed);
        let shown = self.shown.swap(0, Ordering::Relaxed);
        (presents > 0).then(|| shown as f32 / presents as f32)
    }
}

/// Right after a present, on the thread that made it (NVIDIA asks for it there): what DLSS-G
/// showed for it, and when it is through with the present's tagged textures (`fence`).
fn after_present(
    session: &sl::Session,
    counts: &PresentCounts,
    fence: &Mutex<Option<sl::InputsFence>>,
) {
    let Ok(state) = session.state() else {
        return;
    };
    counts.presents.fetch_add(1, Ordering::Relaxed);
    counts.shown.fetch_add(state.presented, Ordering::Relaxed);
    if let Some(f) = state.inputs_fence {
        *fence.lock().unwrap_or_else(PoisonError::into_inner) = Some(f);
    }
}

/// The longest a frame waits for DLSS-G to be through with its slot's textures: they're three
/// frames old by then, so it is done long before; past this the frame draws anyway.
const INPUTS_WAIT: Duration = Duration::from_millis(100);

/// A tag that outlives the slot's borrow: the hybrid's, set on the present thread.
struct OwnedTag {
    buffer: sl::Buffer,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    layout: sl::Layout,
}

impl OwnedTag {
    fn new(buffer: sl::Buffer, kept: &Kept, layout: sl::Layout) -> Self {
        Self {
            buffer,
            texture: kept.texture.clone(),
            view: kept.view.clone(),
            layout,
        }
    }
}

/// A present's constants and tags.
fn set_present(
    session: &sl::Session,
    frame: &sl::Frame,
    constants: &sl::Constants,
    tags: &[OwnedTag],
) -> (Result<(), String>, Result<(), String>) {
    let tags: Vec<sl::Tag<'_>> = tags
        .iter()
        .map(|t| sl::Tag {
            buffer: t.buffer,
            texture: &t.texture,
            view: &t.view,
            layout: t.layout,
            area: None,
        })
        .collect();
    (
        session.set_constants(frame, constants),
        session.tag(frame, &tags),
    )
}

/// What frame generation's present thread runs around a present (`k`: its place in the frame's
/// group, made frames first; `before`): the hybrid mode's PC Latency markers.
pub type PresentHook = super::frame_gen::PresentHook;

/// The camera this frame, for `sl::Constants`.
#[derive(Clone, Copy)]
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
    session: Arc<sl::Session>,
    device: wgpu::Device,
    /// DLSS-G's work runs beside the game's queue (`sl::Options::parallel`): without it, each
    /// present holds the whole queue, the next frame's drawing included, until DLSS-G's frame is
    /// made, once per present. The device must let the game wait on DLSS-G's fence.
    parallel: bool,
    /// What DLSS-G showed per present, counted on the thread that presented (`after_present`),
    /// and the average over the last second (`hand_over_options`).
    counts: Arc<PresentCounts>,
    shown_measured: Option<f32>,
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
    /// The frames' tagged textures, in turn (`SLOTS`), and this frame's.
    slots: Vec<Slot>,
    slot: usize,
    /// The hybrid mode (an experimental DLSS x4 to x10): Horizon's own frame generation shows 2 to
    /// 5 frames per real one and DLSS-G makes one more ahead of each (`hand_over_hybrid`).
    pub hybrid: bool,
    /// The last frame's unjittered `view_proj` and camera, for the reprojection.
    previous: Option<(DMat4, DVec3)>,
    /// The camera at the frame before, for the hybrid mode's presents between the two.
    previous_camera: Option<Camera>,
    /// This frame's camera and the one before (none after a reset), from `inputs`.
    cameras: Option<(Camera, Option<Camera>)>,
    /// This frame's reprojection and whether the history starts again, once `inputs` ran.
    this_frame: Option<([[f32; 4]; 4], bool)>,
    /// HUD-less colours made this frame (the last is the real frame's).
    hudless_this_frame: usize,
    /// The hybrid mode's made frames' depth and motion, and how many were made this frame.
    present_inputs: PresentInputs,
    made_this_frame: usize,
    /// The hybrid mode's tokens handed over this frame, for their submission's marker.
    hybrid_frames: Vec<sl::Frame>,
    /// Said once each; the present thread's own once.
    warned: std::collections::HashSet<&'static str>,
    present_warned: Arc<AtomicBool>,
    /// The mode the player chose last (`choose`).
    chosen: Option<crate::graphics::FrameGeneration>,
    /// Whether the hybrid ran since DLSS-G's state was last read, and how many reads in a row
    /// found DLSS-G dropping its frames meanwhile (`watch_hybrid`).
    hybrid_ran: bool,
    hybrid_idle: u32,
    /// DLSS-G could not keep its frames up under the chosen hybrid: the lower mode it runs
    /// instead (a lower boost, or DLSS x2 alone), until the player chooses a mode again.
    pub hybrid_step: Option<crate::graphics::FrameGeneration>,
    /// The mode `choose` gave last.
    applied: Option<crate::graphics::FrameGeneration>,
}

/// Reads of DLSS-G's state (one a second) in a row with DLSS-G dropping its frames under the
/// hybrid before it steps down to the next lower boost.
const HYBRID_IDLE_READS: u32 = 3;

/// Frames DLSS-G shows per present, on average, below which it is dropping its frames under the
/// hybrid (2 when it shows all of them).
const HYBRID_KEPT: f32 = 1.75;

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
            log::warn!("Horizon renderer: DLSS Frame Generation is not supported here ({e})");
            report(FrameGenerationReport::Unsupported);
            return None;
        }
        let session = match streamline.session(adapter) {
            Ok(session) => session,
            Err(e) => {
                log::warn!("Horizon renderer: DLSS Frame Generation did not start ({e})");
                report(FrameGenerationReport::Unsupported);
                return None;
            }
        };
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("DLSS-G inputs"),
            source: wgpu::ShaderSource::Wgsl(INPUTS_WGSL.into()),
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
        let parallel = sl::Session::can_wait_inputs(device);
        log::info!(
            "Horizon renderer: DLSS Frame Generation ready (up to {} made frames per real one, x{}; {})",
            state.max_generated,
            state.max_generated + 1,
            if parallel {
                "beside the game's queue"
            } else {
                "holding the game's queue: no vkWaitSemaphores"
            }
        );
        Some(Self {
            session: Arc::new(session),
            device: device.clone(),
            parallel,
            counts: Arc::default(),
            shown_measured: None,
            frame: None,
            index: 0,
            wanted: 0,
            told: None,
            state,
            read_at: None,
            pipeline,
            layout,
            uniform,
            slots: (0..SLOTS).map(|_| Slot::default()).collect(),
            slot: 0,
            hybrid: false,
            previous: None,
            previous_camera: None,
            cameras: None,
            this_frame: None,
            hudless_this_frame: 0,
            present_inputs: PresentInputs::new(device),
            made_this_frame: 0,
            hybrid_frames: Vec::new(),
            warned: Default::default(),
            present_warned: Arc::default(),
            chosen: None,
            hybrid_ran: false,
            hybrid_idle: 0,
            hybrid_step: None,
            applied: None,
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
    fn generated(&self) -> u32 {
        match self.state.max_generated {
            0 => self.wanted.min(1),
            max => self.wanted.min(max),
        }
    }

    /// The player chose `mode`: the mode to run, a lower one in a hybrid's place once DLSS-G
    /// could not keep its frames up under it (`watch_hybrid`). Another choice tries again.
    pub fn choose(
        &mut self,
        mode: crate::graphics::FrameGeneration,
    ) -> crate::graphics::FrameGeneration {
        if self.chosen != Some(mode) {
            self.chosen = Some(mode);
            self.hybrid_step = None;
            self.hybrid_idle = 0;
        }
        let run = match self.hybrid_step {
            Some(step) if mode.hybrid() => step,
            _ => mode,
        };
        self.applied = Some(run);
        run
    }

    /// The mode chosen last, once the hybrid stepped down under it and the renderer doesn't run
    /// the lower mode yet: the renderer applies it again (`choose` then gives the lower one).
    pub fn dropped_now(&self) -> Option<crate::graphics::FrameGeneration> {
        self.chosen
            .filter(|_| self.hybrid_step.is_some() && self.applied != self.hybrid_step)
    }

    /// Frames DLSS-G showed per present over the last second (2 at x2 while it shows all of
    /// its frames), counted present by present; DLSS-G's last word before any present.
    pub fn shown_per_present(&self) -> f32 {
        self.shown_measured.unwrap_or(self.state.presented as f32)
    }

    /// Under the hybrid, DLSS-G shows one frame of its own ahead of each present. When it drops
    /// them (`HYBRID_KEPT`) for `HYBRID_IDLE_READS` reads in a row (its presents come too close
    /// or its pacing lags), the boost steps down one level (x10 to x8, x8 to x6, x6 to x4, x4 to
    /// DLSS x2 alone), never below DLSS x2.
    fn watch_hybrid(&mut self) {
        if !std::mem::take(&mut self.hybrid_ran) || self.shown_per_present() >= HYBRID_KEPT {
            self.hybrid_idle = 0;
            return;
        }
        self.hybrid_idle += 1;
        if self.hybrid_idle < HYBRID_IDLE_READS {
            return;
        }
        self.hybrid_idle = 0;
        let Some(running) = self.applied.filter(|m| m.hybrid()) else {
            return;
        };
        let lower = running.hybrid_lower();
        self.hybrid_step = Some(lower);
        log::warn!(
            "Horizon renderer: DLSS Frame Generation showed {:.2} frames per present under the \
             experimental {} for {HYBRID_IDLE_READS} s ({}): it runs at {} instead",
            self.shown_per_present(),
            running.label(),
            self.state
                .problem()
                .unwrap_or("its frames came too close or late"),
            lower.label(),
        );
    }

    fn warn(&mut self, what: &'static str, e: String) {
        if self.warned.insert(what) {
            log::warn!("Horizon renderer: DLSS Frame Generation: {what} ({e})");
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
        self.hudless_this_frame = 0;
        self.made_this_frame = 0;
        self.slot = (self.slot + 1) % SLOTS;
        // Beside the game's queue, DLSS-G may still read this slot's textures from its last
        // present: this frame draws into them once it is through (NVIDIA's rule for it).
        if self.parallel {
            let fence = self.slots[self.slot]
                .fence
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            if let Some(fence) = fence {
                match sl::Session::wait_inputs(&self.device, fence, INPUTS_WAIT) {
                    Ok(true) => {}
                    Ok(false) => self.warn(
                        "its inputs took long",
                        format!("over {} ms", INPUTS_WAIT.as_millis()),
                    ),
                    Err(e) => self.warn("waiting for its inputs", e),
                }
            }
        }
    }

    /// Depth and motion vectors from this frame's world `depth` (Horizon's, or a shader pack's
    /// `pack` one), at its size. In the hybrid mode, with `made` frames of Horizon's presented
    /// ahead of this one, the real frame's motion is from the last of them, and each made frame
    /// gets its own depth and motion from this depth (`present_inputs.rs`).
    #[allow(clippy::too_many_arguments)]
    pub fn inputs(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        depth: &wgpu::TextureView,
        pack: bool,
        camera: &Camera,
        made: usize,
    ) {
        if self.generated() == 0 {
            return;
        }
        let extent = depth.texture().size();
        let size = [extent.width, extent.height];
        let slot = &mut self.slots[self.slot];
        if slot.inputs.as_ref().is_none_or(|(s, _, _)| *s != size) {
            let usage =
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
            slot.inputs = Some((
                size,
                kept(device, "DLSS-G motion vectors", size, MOTION_FORMAT, usage),
                kept(device, "DLSS-G depth", size, DEPTH_FORMAT, usage),
            ));
        }
        let view_proj = (camera.projection * camera.view).as_dmat4();
        let reprojection = self.previous.map(|(previous, previous_camera)| {
            super::world_post::reprojection(previous, previous_camera, view_proj, camera.position)
        });
        self.previous = Some((view_proj, camera.position));
        let before = self
            .previous_camera
            .replace(*camera)
            .filter(|_| reprojection.is_some());
        self.cameras = Some((*camera, before));
        let (reproject, reset) = match reprojection {
            Some(r) => (r.as_mat4().to_cols_array_2d(), false),
            None => (Mat4::IDENTITY.to_cols_array_2d(), true),
        };
        // The hybrid: the presents between the frame before and this one, made frames first.
        let shown = made + 1;
        let made = before.map_or(0, |_| made);
        let real_reproject = match before {
            Some(before) if made > 0 => present_camera(&before, camera, made, shown)
                .1
                .as_mat4()
                .to_cols_array_2d(),
            _ => reproject,
        };
        let jitter = camera.jitter_clip;
        queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&InputsUniform {
                reproject: real_reproject,
                jitter: [jitter[0], jitter[1], if pack { 1.0 } else { 0.0 }, 0.0],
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
            ],
        });
        let (_, motion, depth_copy) = self.slots[self.slot].inputs.as_ref().expect("made above");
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
        if let Some(before) = before
            && made > 0
        {
            let slot = &mut self.slots[self.slot];
            if slot.made.len() < made
                || slot
                    .made
                    .first()
                    .is_some_and(|(m, _)| m.texture.size() != extent)
            {
                slot.made = (0..made.max(slot.made.len()))
                    .map(|_| {
                        let usage = present_inputs::USAGE;
                        (
                            kept(device, "DLSS-G made motion", size, MOTION_FORMAT, usage),
                            kept(device, "DLSS-G made depth", size, DEPTH_FORMAT, usage),
                        )
                    })
                    .collect();
            }
            let view_proj = |c: &Camera| (c.projection * c.view).as_dmat4();
            let presents: Vec<_> = slot.made[..made]
                .iter()
                .enumerate()
                .map(|(k, (motion, depth))| {
                    let (at, reproject) = present_camera(&before, camera, k, shown);
                    present_inputs::Present {
                        // The real frame's clip space to this made frame's.
                        to_present: super::world_post::reprojection(
                            view_proj(&at),
                            at.position,
                            view_proj(camera),
                            camera.position,
                        )
                        .as_mat4(),
                        reproject: reproject.as_mat4(),
                        motion: &motion.view,
                        depth: &depth.view,
                    }
                })
                .collect();
            self.present_inputs
                .run(device, queue, encoder, depth, pack, jitter, &presents);
            self.made_this_frame = made;
        }
    }

    /// Keep the world as shown before the hand and HUD (`frame`, a picture at the screen's size):
    /// DLSS-G tells the HUD apart by it. One per present, in their order: in the hybrid mode each
    /// made frame's first, then the real one's. Its usage must allow copying from it.
    pub fn hudless(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        frame: &wgpu::Texture,
    ) {
        if self.generated() == 0 || !frame.usage().contains(wgpu::TextureUsages::COPY_SRC) {
            return;
        }
        let size = frame.size();
        let n = self.hudless_this_frame;
        let slot = &mut self.slots[self.slot];
        let fits = |k: &Kept| k.texture.size() == size && k.texture.format() == frame.format();
        if slot.hudless.get(n).is_none_or(|k| !fits(k)) {
            let made = kept(
                device,
                "DLSS-G HUD-less colour",
                [size.width, size.height],
                frame.format(),
                wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            );
            match slot.hudless.get_mut(n) {
                Some(k) => *k = made,
                None => slot.hudless.push(made),
            }
        }
        encoder.copy_texture_to_texture(
            frame.as_image_copy(),
            slot.hudless[n].texture.as_image_copy(),
            size,
        );
        self.hudless_this_frame += 1;
    }

    /// The camera, the tagged textures and the options, before the frame is submitted. Without
    /// `inputs` this frame (the title screen, a recording), the made frames are off.
    pub fn hand_over(&mut self, camera: &Camera) {
        self.hand_over_options();
        let Some((reproject, reset)) = self.this_frame else {
            return;
        };
        if self.token().is_none() {
            return;
        }
        let Some(constants) = self.constants(camera, reproject, reset) else {
            return;
        };
        let Some((frame, _)) = self.frame.as_ref() else {
            return;
        };
        let last = self.hudless_this_frame.checked_sub(1);
        let (constants_set, tagged) = self.tag_frame(frame, &constants, last, None);
        if let Err(e) = constants_set {
            self.warn("the camera's constants", e);
        }
        if let Err(e) = tagged {
            self.warn("its textures", e);
        }
    }

    /// The hybrid mode's hand-over: a token for each of this frame's presents (`made` made frames
    /// by Horizon's frame generation, then the real one), each with its own camera (between the
    /// frame before and this one, where its made frame shows it), its own depth and motion
    /// (`inputs`, the same `made`) and its own HUD-less colour. DLSS-G then makes a frame ahead
    /// of each of these presents. Returns what the present thread runs around each present (their
    /// PC Latency markers), or `None` when DLSS-G gets nothing this frame.
    pub fn hand_over_hybrid(&mut self, made: usize) -> Option<PresentHook> {
        self.hand_over_options();
        let (reproject, reset) = self.this_frame?;
        let (now, before) = self.cameras?;
        self.token()?;
        let (first, _) = self.frame.take()?;
        let mut frames = vec![first];
        for _ in 0..made {
            self.index = self.index.wrapping_add(1);
            match self.session.new_frame(self.index) {
                Ok(frame) => {
                    for marker in [
                        sl::Marker::SimulationStart,
                        sl::Marker::SimulationEnd,
                        sl::Marker::RenderSubmitStart,
                    ] {
                        let _ = self.session.marker(&frame, marker);
                    }
                    frames.push(frame);
                }
                Err(e) => {
                    self.warn("no frame token", e);
                    return None;
                }
            }
        }
        let shown = frames.len();
        // Each present's camera and textures, handed to DLSS-G right before that present on the
        // present thread (`PresentStart`), not all at once here: under x6 to x10 the presents of
        // the frame before are still being shown while this one's tokens are made, and DLSS-G
        // keeps only so many frames' constants and tags at a time.
        let mut presents = Vec::with_capacity(shown);
        for k in 0..shown {
            // A made frame's own depth and motion (`inputs`) are drawn without jitter.
            let own = (k < self.made_this_frame).then_some(k);
            let constants = match before {
                Some(before) if shown > 1 => {
                    let (mut to, reproject) = present_camera(&before, &now, k, shown);
                    if own.is_some() {
                        to.jitter_pixels = [0.0; 2];
                    }
                    self.constants(&to, reproject.as_mat4().to_cols_array_2d(), false)
                }
                _ => self.constants(&now, reproject, reset),
            };
            let constants = constants?;
            let hudless = (k < self.hudless_this_frame).then_some(k);
            presents.push((constants, self.tags(hudless, own)));
        }
        self.hybrid_ran |= made > 0;
        self.hybrid_frames.clone_from(&frames);
        let session = Arc::clone(&self.session);
        let warned = Arc::clone(&self.present_warned);
        let counts = Arc::clone(&self.counts);
        let fence = Arc::clone(&self.slots[self.slot].fence);
        Some(Arc::new(move |k: usize, before: bool| {
            let Some(frame) = frames.get(k) else {
                return;
            };
            if before {
                if let Some((constants, tags)) = presents.get(k)
                    && !tags.is_empty()
                {
                    let (constants_set, tagged) = set_present(&session, frame, constants, tags);
                    if let Some(e) = constants_set.err().or(tagged.err())
                        && !warned.swap(true, Ordering::Relaxed)
                    {
                        log::warn!(
                            "Horizon renderer: DLSS Frame Generation: the hybrid frames' inputs ({e})"
                        );
                    }
                }
                let _ = session.marker(frame, sl::Marker::PresentStart);
            } else {
                let _ = session.marker(frame, sl::Marker::PresentEnd);
                after_present(&session, &counts, &fence);
            }
        }))
    }

    /// The hybrid mode handed this frame to the present thread: the next one gets its token,
    /// Reflex's sleep and its start, as after a present here.
    pub fn handed_over(&mut self) {
        self.frame = None;
        self.token();
    }

    /// The options (made frames on or off) and, once a second, what DLSS-G reports.
    fn hand_over_options(&mut self) {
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
                        "Horizon renderer: DLSS Frame Generation {}",
                        match generated {
                            0 => "off".to_string(),
                            n => format!("on, x{}", n + 1),
                        }
                    );
                    self.told = Some(options);
                }
                Err(e) => self.warn("its options", e),
            }
        }
        if self.read_at.is_none_or(|t| t.elapsed().as_secs() >= 1) {
            self.read_at = Some(std::time::Instant::now());
            if let Ok(state) = self.session.state() {
                self.state = state;
                self.shown_measured = self.counts.take();
                self.watch_hybrid();
            }
        }
    }

    /// The camera's constants this frame, with the slot's motion vectors' size.
    fn constants(
        &self,
        camera: &Camera,
        reproject: [[f32; 4]; 4],
        reset: bool,
    ) -> Option<sl::Constants> {
        let size = self.slots[self.slot].inputs.as_ref()?.0;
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
        Some(constants)
    }

    /// The textures a present's tags name: the slot's depth and motion vectors (the real
    /// frame's, or the made frame `made`'s), and its HUD-less colour `hudless` (its place among
    /// this frame's) when there is one. Empty without this frame's inputs.
    fn tags(&self, hudless: Option<usize>, made: Option<usize>) -> Vec<OwnedTag> {
        let slot = &self.slots[self.slot];
        // The real frame's are drawn (a render pass), a made frame's computed (storage).
        let (motion, depth, layout) = match made.and_then(|k| slot.made.get(k)) {
            Some((motion, depth)) => (motion, depth, sl::Layout::General),
            None => match slot.inputs.as_ref() {
                Some((_, motion, depth)) => (motion, depth, sl::Layout::ColorAttachment),
                None => return Vec::new(),
            },
        };
        let mut tags = vec![
            OwnedTag::new(sl::Buffer::Depth, depth, layout),
            OwnedTag::new(sl::Buffer::MotionVectors, motion, layout),
        ];
        if let Some(hudless) = hudless.and_then(|k| slot.hudless.get(k)) {
            tags.push(OwnedTag::new(
                sl::Buffer::HudlessColor,
                hudless,
                sl::Layout::TransferDst,
            ));
        }
        tags
    }

    /// `frame`'s constants and tags (`tags`).
    fn tag_frame(
        &self,
        frame: &sl::Frame,
        constants: &sl::Constants,
        hudless: Option<usize>,
        made: Option<usize>,
    ) -> (Result<(), String>, Result<(), String>) {
        let tags = self.tags(hudless, made);
        if tags.is_empty() {
            return (Ok(()), Ok(()));
        }
        set_present(&self.session, frame, constants, &tags)
    }

    /// The frame's commands were submitted.
    pub fn submitted(&mut self) {
        if self.hybrid_frames.is_empty() {
            self.mark(sl::Marker::RenderSubmitEnd);
        }
        for frame in std::mem::take(&mut self.hybrid_frames) {
            if let Err(e) = self.session.marker(&frame, sl::Marker::RenderSubmitEnd) {
                self.warn("a latency marker", e);
            }
        }
    }

    /// Around the present: Streamline's present shows the made frames before the real one.
    pub fn presenting(&mut self) {
        self.mark(sl::Marker::PresentStart);
    }

    /// The frame was presented: the next one gets its token, Reflex's sleep and its start.
    pub fn presented(&mut self) {
        self.mark(sl::Marker::PresentEnd);
        if self.told.is_some_and(|o| o.generated > 0) {
            after_present(&self.session, &self.counts, &self.slots[self.slot].fence);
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

/// The camera `t` of the way from `before` to `now` (0: `before`, 1: `now`): its position and the
/// pose's translation along a line, its turn along the shortest arc, the projection `now`'s.
fn camera_between(before: &Camera, now: &Camera, t: f32) -> Camera {
    let (s0, r0, p0) = before.view.to_scale_rotation_translation();
    let (s1, r1, p1) = now.view.to_scale_rotation_translation();
    Camera {
        view: Mat4::from_scale_rotation_translation(
            s0.lerp(s1, t),
            r0.slerp(r1, t),
            p0.lerp(p1, t),
        ),
        position: before.position.lerp(now.position, f64::from(t)),
        ..*now
    }
}

/// The hybrid's present `k` of `shown` between the frame `before` and this one (`now`): the
/// camera it shows the scene with, (k + 1) / `shown` of the way, and its clip space to the
/// present before's (`world_post::reprojection`). One after another they make the real frame's.
fn present_camera(before: &Camera, now: &Camera, k: usize, shown: usize) -> (Camera, DMat4) {
    let at = |i: usize| camera_between(before, now, i as f32 / shown as f32);
    let (from, to) = (at(k), at(k + 1));
    let reproject = super::world_post::reprojection(
        (from.projection * from.view).as_dmat4(),
        from.position,
        (to.projection * to.view).as_dmat4(),
        to.position,
    );
    (to, reproject)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::{Quat, Vec3};

    fn camera(yaw: f32, pitch: f32, position: DVec3) -> Camera {
        Camera {
            projection: Mat4::perspective_infinite_reverse_rh(1.2, 16.0 / 9.0, 0.05),
            view: Mat4::from_quat(Quat::from_rotation_x(pitch) * Quat::from_rotation_y(yaw)),
            position,
            jitter_clip: [0.0; 2],
            jitter_pixels: [0.0; 2],
            near: 0.05,
            far: 512.0,
            fov_y: 1.2,
            aspect: 16.0 / 9.0,
        }
    }

    /// DLSS-G's frames in the hybrid each go from one present to the next: the presents' steps,
    /// one after another, are the real frame's whole turn and move, and each is part of it.
    #[test]
    fn the_hybrid_s_presents_add_up_to_the_real_frame_s_motion() {
        let before = camera(0.0, 0.1, DVec3::new(10.0, 70.0, -4.0));
        let now = camera(0.3, -0.05, DVec3::new(10.8, 70.2, -3.1));
        let whole = super::super::world_post::reprojection(
            (before.projection * before.view).as_dmat4(),
            before.position,
            (now.projection * now.view).as_dmat4(),
            now.position,
        );
        for shown in [2, 3, 4] {
            // Clip at the last present to clip at the first: from the real frame back.
            let mut chained = DMat4::IDENTITY;
            for k in 0..shown {
                let (at, step) = present_camera(&before, &now, k, shown);
                chained *= step;
                assert!(
                    !step.abs_diff_eq(DMat4::IDENTITY, 1e-3),
                    "present {k} of {shown} moves"
                );
                assert!(
                    !step.abs_diff_eq(whole, 1e-3),
                    "present {k} of {shown} is a part"
                );
                if k + 1 == shown {
                    assert!(at.position.abs_diff_eq(now.position, 1e-9));
                }
            }
            assert!(
                chained.abs_diff_eq(whole, 1e-4),
                "x{shown}: {chained:?} against {whole:?}"
            );
        }
        // Halfway, the camera is halfway along and halfway through its turn.
        let half = camera_between(&before, &now, 0.5);
        assert!(
            half.position
                .abs_diff_eq(DVec3::new(10.4, 70.1, -3.55), 1e-9)
        );
        let forward = |c: &Camera| c.view.inverse().transform_vector3(Vec3::NEG_Z);
        let (a, b, m) = (forward(&before), forward(&now), forward(&half));
        assert!((a.angle_between(m) - m.angle_between(b)).abs() < 1e-4);
    }
}

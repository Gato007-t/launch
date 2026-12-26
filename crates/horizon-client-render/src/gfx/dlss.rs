//! NVIDIA DLSS Super Resolution (Majestic Edition): the real one, NVIDIA's NGX runtime and its
//! `nvngx_dlss.dll` on the GPU's Tensor Cores, through `dlss_wgpu` (the Bevy project's wrapper,
//! MIT/Apache-2.0). Only on Vulkan, only on an NVIDIA RTX GPU whose driver says it can, and only
//! in a build made with the `dlss` feature and NVIDIA's DLSS SDK (`.github/workflows/
//! juego-windows.yml` downloads it; it is never in the repository).
//!
//! It takes the place of Horizon's TAA resolve: the world renders at the Upscaling ratio's
//! share of the screen with TAA's sub-pixel jitter (Halton 2,3 over 8 frames per output pixel,
//! the sequence DLSS suggests too), a pass here writes the camera's motion vectors from the
//! depth, and what moves on its own from the motion guide (`dlss_motion::MOTION_WGSL`), and DLSS rebuilds the picture at the output size. Upscaling Native is
//! DLAA: anti-aliasing at the screen's own size.
//!
//! NGX records its work in a command buffer of its own that has to be submitted right after
//! the commands before it: [`Dlss::evaluate`] hands back that pair, and the renderer submits
//! them ahead of the rest of the frame (`Renderer::dlss_pending`).

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use dlss_wgpu::super_resolution::{
    DlssSuperResolution, DlssSuperResolutionExposure, DlssSuperResolutionRenderParameters,
};
use dlss_wgpu::{DlssFeatureFlags, DlssPerfQualityMode, DlssSdk, FeatureSupport};

/// Majestic Edition's NGX project id (NVIDIA asks every engine for one; any UUID serves a
/// custom engine).
const PROJECT_ID: &str = "6a3f1c2e-8d4b-4f7a-9e21-5c0b7d93e4a1";

fn project_id() -> uuid::Uuid {
    uuid::Uuid::parse_str(PROJECT_ID).expect("a valid UUID")
}

/// The player chose DLSS (`Graphics::upscaler`), set before the renderer opens its device: only
/// then is the Vulkan instance and device made with NGX's extensions.
static WANTED: AtomicBool = AtomicBool::new(false);
/// What the driver said when the instance and device were made with them.
static SUPPORT: Mutex<Option<FeatureSupport>> = Mutex::new(None);
/// NGX started on a device (`Dlss::new`).
type KeptSdk = Option<(wgpu::Device, Arc<Mutex<DlssSdk>>)>;
static SDK: Mutex<KeptSdk> = Mutex::new(None);

pub fn set_wanted(wanted: bool) {
    WANTED.store(wanted, Ordering::Relaxed);
}

fn wanted() -> bool {
    WANTED.load(Ordering::Relaxed)
}

/// A Vulkan instance with NGX's instance extensions, when DLSS is wanted and `backends` is
/// Vulkan alone; `None` makes the ordinary instance (and DLSS is then not offered).
pub(super) fn instance(
    backends: wgpu::Backends,
    descriptor: &wgpu::InstanceDescriptor,
) -> Option<wgpu::Instance> {
    if !wanted() || backends != wgpu::Backends::VULKAN {
        return None;
    }
    let mut support = FeatureSupport::default();
    match dlss_wgpu::create_instance(project_id(), descriptor, &mut support) {
        Ok(instance) => {
            log::info!(
                "Majestic renderer: Vulkan instance for DLSS (Super Resolution {})",
                if support.super_resolution_supported {
                    "supported"
                } else {
                    "not supported"
                }
            );
            *SUPPORT.lock().unwrap_or_else(|e| e.into_inner()) = Some(support);
            Some(instance)
        }
        Err(e) => {
            log::warn!("Majestic renderer: no Vulkan instance for DLSS ({e}); without it");
            None
        }
    }
}

/// Vulkan's instance was made through NVIDIA Streamline for DLSS Frame Generation
/// (`dlss_g::instance`), with the instance extensions NGX asks for: with DLSS chosen too, its device
/// is opened on that instance with NGX's device extensions ([`request_device`]).
pub(super) fn instance_shared() {
    if wanted() {
        *SUPPORT.lock().unwrap_or_else(|e| e.into_inner()) = Some(FeatureSupport {
            super_resolution_supported: true,
            ray_reconstruction_supported: false,
        });
    }
}

/// The device with NGX's device extensions, on an instance made by [`instance`]; `None` leaves
/// opening to the usual path.
pub(super) fn request_device(
    adapter: &wgpu::Adapter,
    desc: &wgpu::DeviceDescriptor<'_>,
) -> Option<Result<(wgpu::Device, wgpu::Queue), wgpu::RequestDeviceError>> {
    if adapter.get_info().backend != wgpu::Backend::Vulkan {
        return None;
    }
    let mut guard = SUPPORT.lock().unwrap_or_else(|e| e.into_inner());
    let support = guard.as_mut()?;
    if !support.super_resolution_supported {
        return None;
    }
    match dlss_wgpu::request_device(
        project_id(),
        adapter,
        desc,
        support,
        Some(desc.required_limits.clone()),
    ) {
        Ok(opened) => Some(Ok(opened)),
        Err(e) => {
            log::warn!("Majestic renderer: no device with DLSS ({e}); without it");
            support.super_resolution_supported = false;
            None
        }
    }
}

/// Whether the device was opened with DLSS and the driver can run it: [`Dlss::new`] then
/// makes it.
pub fn device_ready() -> bool {
    SUPPORT
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .is_some_and(|s| s.super_resolution_supported)
}

/// `dlss_motion::MOTION_WGSL`'s `Motion`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MotionUniform {
    reproject: [[f32; 4]; 4],
    jitter: [f32; 4],
}

/// A size's textures: the motion vectors at the rendered size, DLSS's output at the shown one.
struct Targets {
    render: [u32; 2],
    output: [u32; 2],
    motion: wgpu::TextureView,
    out: wgpu::TextureView,
}

/// DLSS on this renderer's device.
pub struct Dlss {
    sdk: Arc<Mutex<DlssSdk>>,
    adapter: wgpu::Adapter,
    /// The context for an output size, quality and whether the colour is HDR.
    context: Option<(([u32; 2], u8, bool), DlssSuperResolution)>,
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    /// What `objects` reads on a frame without them.
    no_objects: wgpu::TextureView,
    targets: Option<Targets>,
    /// Why it stopped, said once: DLSS is then off until the renderer is made again.
    pub failed: Option<String>,
    /// Under a shader pack: the last frame's unjittered `view_proj` and camera, for the
    /// camera's motion (`pack_reprojection`).
    previous: Option<(glam::DMat4, glam::DVec3)>,
    /// Under a shader pack: frames jittered so far (the Halton index) and this frame's jitter in
    /// clip space (`pack_jitter`).
    pack_frame: u32,
    pack_jitter: [f32; 2],
}

/// The DLSS mode of an Upscaling choice (its ratio): Native is DLAA.
fn mode(upscale: f32) -> (DlssPerfQualityMode, u8) {
    if upscale <= 1.01 {
        (DlssPerfQualityMode::Dlaa, 0)
    } else if upscale <= 1.55 {
        (DlssPerfQualityMode::Quality, 1)
    } else if upscale <= 1.8 {
        (DlssPerfQualityMode::Balanced, 2)
    } else if upscale <= 2.5 {
        (DlssPerfQualityMode::Performance, 3)
    } else {
        (DlssPerfQualityMode::UltraPerformance, 4)
    }
}

impl Dlss {
    /// DLSS on `device`, when it was opened with it ([`device_ready`]).
    pub fn new(device: &wgpu::Device, adapter: &wgpu::Adapter) -> Option<Self> {
        if !device_ready() {
            return None;
        }
        // One SDK per device: a renderer made again for new resources keeps the device, and
        // NGX is started once on it.
        let sdk = {
            let mut kept = SDK.lock().unwrap_or_else(|e| e.into_inner());
            match kept.as_ref().filter(|(d, _)| d == device) {
                Some((_, sdk)) => Arc::clone(sdk),
                None => match DlssSdk::new(project_id(), device.clone()) {
                    Ok(sdk) => {
                        *kept = Some((device.clone(), Arc::clone(&sdk)));
                        sdk
                    }
                    Err(e) => {
                        log::warn!("Majestic renderer: DLSS did not start ({e})");
                        return None;
                    }
                },
            }
        };
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("DLSS motion vectors"),
            source: wgpu::ShaderSource::Wgsl(super::dlss_motion::MOTION_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("DLSS motion vectors"),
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
            label: Some("DLSS motion vectors"),
            bind_group_layouts: &[Some(&layout)],
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("DLSS motion vectors"),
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
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rg16Float,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("DLSS motion vectors"),
            size: std::mem::size_of::<MotionUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        log::info!("Majestic renderer: DLSS Super Resolution ready");
        Some(Self {
            sdk,
            adapter: adapter.clone(),
            context: None,
            pipeline,
            layout,
            uniform,
            no_objects: super::dlss_motion::no_objects(device),
            targets: None,
            failed: None,
            previous: None,
            pack_frame: 0,
            pack_jitter: [0.0; 2],
        })
    }

    /// Runs DLSS on this frame's jittered world (`frame`), at the Upscaling ratio `upscale`.
    /// Returns NGX's command buffer, which has to be submitted right after what `encoder` holds
    /// now, and DLSS's output at the frame's output size; `None` when it can't run (said once).
    /// `pack`: the picture is a shader pack's, with the first-person hand in it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn evaluate(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &super::world_post::UpscaleFrame<'_>,
        objects: Option<&wgpu::TextureView>,
        pack: bool,
        upscale: f32,
        hdr: bool,
    ) -> Option<(wgpu::CommandBuffer, wgpu::TextureView)> {
        if self.failed.is_some() {
            return None;
        }
        let (perf, perf_key) = mode(upscale);
        let key = (frame.output_size, perf_key, hdr);
        if self.context.as_ref().is_none_or(|(k, _)| *k != key) {
            // The old context goes first: NGX holds its memory until released.
            self.context = None;
            let mut flags = DlssFeatureFlags::LowResolutionMotionVectors
                | DlssFeatureFlags::InvertedDepth
                | DlssFeatureFlags::AutoExposure;
            if hdr {
                flags |= DlssFeatureFlags::HighDynamicRange;
            }
            match DlssSuperResolution::new(
                frame.output_size,
                perf,
                flags,
                Arc::clone(&self.sdk),
                device,
                queue,
            ) {
                Ok(context) => {
                    log::info!(
                        "Majestic renderer: DLSS {perf:?} to {}x{} (renders {}x{})",
                        frame.output_size[0],
                        frame.output_size[1],
                        context.render_resolution()[0],
                        context.render_resolution()[1]
                    );
                    self.context = Some((key, context));
                }
                Err(e) => {
                    let why = format!("DLSS could not start at this size ({e})");
                    log::warn!("Majestic renderer: {why}");
                    self.failed = Some(why);
                    return None;
                }
            }
        }
        if self
            .targets
            .as_ref()
            .is_none_or(|t| t.render != frame.render_size || t.output != frame.output_size)
        {
            let texture = |label, size: [u32; 2], format, usage| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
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
                    })
                    .create_view(&Default::default())
            };
            self.targets = Some(Targets {
                render: frame.render_size,
                output: frame.output_size,
                motion: texture(
                    "DLSS motion vectors",
                    frame.render_size,
                    wgpu::TextureFormat::Rg16Float,
                    wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                ),
                out: texture(
                    "DLSS output",
                    frame.output_size,
                    wgpu::TextureFormat::Rgba16Float,
                    wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
                ),
            });
        }
        let targets = self.targets.as_ref().expect("made above");
        queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&MotionUniform {
                reproject: frame.reproject,
                jitter: [
                    frame.jitter_clip[0],
                    frame.jitter_clip[1],
                    if pack { 1.0 } else { 0.0 },
                    if objects.is_some() { 1.0 } else { 0.0 },
                ],
            }),
        );
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("DLSS motion vectors"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(frame.depth),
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
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("DLSS motion vectors"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.motion,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        let (_, context) = self.context.as_mut().expect("made above");
        let jitter = jitter_offset(frame.jitter_pixels);
        let parameters = DlssSuperResolutionRenderParameters {
            color: frame.color,
            depth: frame.depth,
            motion_vectors: &targets.motion,
            exposure: DlssSuperResolutionExposure::Automatic,
            bias: None,
            dlss_output: &targets.out,
            reset: frame.reset,
            jitter_offset: jitter,
            partial_texture_size: Some(frame.render_size),
            motion_vector_scale: None,
        };
        match context.render(parameters, encoder, &self.adapter) {
            Ok(commands) => Some((commands, targets.out.clone())),
            Err(e) => {
                let why = format!("DLSS stopped ({e})");
                log::warn!("Majestic renderer: {why}");
                self.failed = Some(why);
                None
            }
        }
    }
}

impl Dlss {
    /// Under a shader pack, whose world TAA's jitter never reaches: this frame's unjittered clip
    /// space to the previous frame's, and whether there was none (a reset).
    pub(super) fn pack_reprojection(
        &mut self,
        view_proj: glam::Mat4,
        camera: glam::DVec3,
    ) -> ([[f32; 4]; 4], bool) {
        let current = view_proj.as_dmat4();
        let reprojection = self.previous.map(|(previous, previous_camera)| {
            super::world_post::reprojection(previous, previous_camera, current, camera)
        });
        self.previous = Some((current, camera));
        match reprojection {
            Some(r) => (r.as_mat4().to_cols_array_2d(), false),
            None => (glam::Mat4::IDENTITY.to_cols_array_2d(), true),
        }
    }

    /// A frame without DLSS: the next one starts its history again.
    pub(super) fn skipped(&mut self) {
        self.previous = None;
        self.pack_jitter = [0.0; 2];
    }

    /// Under a shader pack, this frame's sub-pixel jitter in clip space for the pack's projection
    /// (`PackPost::set_jitter`): without it DLSS can only stretch the smaller picture, with it it
    /// rebuilds the detail between pixels. Halton (2, 3) over 8 frames per output pixel, as TAA's
    /// (`WorldPost::jitter`), at the pack's rendered `size` and `upscale` ratio.
    pub(super) fn pack_jitter(&mut self, size: [u32; 2], upscale: f32) -> [f32; 2] {
        self.pack_frame = self.pack_frame.wrapping_add(1);
        let phases = (8.0 * upscale * upscale).ceil().max(1.0) as u32;
        let i = self.pack_frame % phases + 1;
        let offset = [halton(i, 2) - 0.5, halton(i, 3) - 0.5];
        self.pack_jitter = [
            offset[0] * 2.0 / size[0].max(1) as f32,
            offset[1] * 2.0 / size[1].max(1) as f32,
        ];
        self.pack_jitter
    }

    /// Under a shader pack that jitters its own projection: no jitter of DLSS's (`pack_jitter`).
    pub(super) fn no_pack_jitter(&mut self) -> [f32; 2] {
        self.pack_jitter = [0.0; 2];
        self.pack_jitter
    }

    /// The shader pack's jitter this frame (`pack_jitter`), zero without one.
    pub(super) fn last_pack_jitter(&self) -> [f32; 2] {
        self.pack_jitter
    }
}

/// The radical inverse of `i` in `base`: a low-discrepancy sequence in 0..1.
fn halton(mut i: u32, base: u32) -> f32 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f32;
        r += f * (i % base) as f32;
        i /= base;
    }
    r
}

/// The mip bias NVIDIA's DLSS guide asks for at an Upscaling `ratio` (output pixels per rendered
/// pixel): `log2(render width / output width) - 1`, so textures keep the output's detail.
pub(super) fn mip_bias(ratio: f32) -> f32 {
    (1.0 / ratio.max(1.0)).log2() - 1.0
}

impl Dlss {
    /// The pixels `jitter` (clip space) moves a `size` picture by, y down (`jitter_pixels`).
    pub(super) fn jitter_pixels(jitter: [f32; 2], size: [u32; 2]) -> [f32; 2] {
        [
            jitter[0] * size[0] as f32 * 0.5,
            -jitter[1] * size[1] as f32 * 0.5,
        ]
    }
}

/// The jitter DLSS is told, in rendered pixels: TAA's (FSR's convention, y down), flipped per
/// axis by `HORIZON_DLSS_JITTER=x`, `y` or `xy` should a driver read it the other way (the
/// picture then shimmers instead of settling).
fn jitter_offset(pixels: [f32; 2]) -> [f32; 2] {
    let flip = std::env::var("HORIZON_DLSS_JITTER").unwrap_or_default();
    [
        if flip.contains('x') {
            -pixels[0]
        } else {
            pixels[0]
        },
        if flip.contains('y') {
            -pixels[1]
        } else {
            pixels[1]
        },
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn upscaling_choices_pick_the_dlss_mode_of_the_same_ratio() {
        use dlss_wgpu::DlssPerfQualityMode as M;
        assert_eq!(super::mode(1.0).0, M::Dlaa);
        assert_eq!(super::mode(1.5).0, M::Quality);
        assert_eq!(super::mode(1.7).0, M::Balanced);
        assert_eq!(super::mode(2.0).0, M::Performance);
        assert_eq!(super::mode(3.0).0, M::UltraPerformance);
    }

    #[test]
    fn the_mip_bias_is_the_one_nvidia_s_guide_gives_for_the_ratio() {
        // log2(render width / output width) - 1: DLAA -1, Quality (1.5x) about -1.585,
        // Performance (2x) -2.
        assert!((super::mip_bias(1.0) + 1.0).abs() < 1e-6);
        assert!((super::mip_bias(1.5) + 1.584_963).abs() < 1e-5);
        assert!((super::mip_bias(2.0) + 2.0).abs() < 1e-6);
    }
}

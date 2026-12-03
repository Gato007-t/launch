//! NVIDIA Streamline 2.14.16 (MIT) for Fantastic Edition: DLSS Frame Generation (one, two or
//! three made frames per real one, as the GPU allows: x2 on an RTX 40, up to x4 on an RTX 50), with
//! the Reflex low-latency mode and the PC Latency markers it needs, on Vulkan. NVIDIA's own signed
//! DLLs do the work (`sl.interposer.dll` and the plugins beside it, [`DLLS`], which the Windows
//! build takes from NVIDIA's release; never in the repository). This crate loads them, mirrors the
//! C ABI of Streamline's headers (`abi.rs`, its sizes checked at compile time) and makes the calls
//! the crates that forbid unsafe code can't make.
//!
//! The order NVIDIA's guides (ProgrammingGuide.md, ProgrammingGuideDLSS_G.md) ask for:
//! - [`Streamline::start`] runs `slInit` before any Vulkan object exists;
//! - [`Streamline::create_instance`] makes wgpu's Vulkan instance through `sl.interposer.dll`, which
//!   stands in for `vulkan-1.dll`: its `vkCreateInstance` and `vkCreateDevice` add the extensions,
//!   features and queues (optical flow's) DLSS-G needs, and its `vkQueuePresentKHR` and
//!   `vkAcquireNextImageKHR` show the made frames between the game's;
//! - [`Streamline::session`] takes the DLSS-G, Reflex and PCL functions once the device exists and
//!   turns Reflex on;
//! - each frame, [`Session::new_frame`], Reflex's sleep, the markers around simulation, render
//!   submission and present, the camera's [`Constants`], the tagged depth, motion vectors and
//!   HUD-less colour ([`Tag`]), and the [`Options`] that switch the made frames on or off.
#![cfg(not(target_os = "macos"))]

mod abi;

use std::ffi::{CStr, c_char, c_void};
use std::path::Path;
use std::ptr;
use std::sync::{Arc, OnceLock};

use ash::vk::{self, Handle};
use wgpu::hal::api::Vulkan;

pub use abi::result_name;

/// NVIDIA's DLLs that go beside the game, from `bin/x64` of Streamline's release.
pub const DLLS: [&str; 7] = [
    "sl.interposer.dll",
    "sl.common.dll",
    "sl.dlss_g.dll",
    "nvngx_dlssg.dll",
    "sl.reflex.dll",
    "sl.pcl.dll",
    "NvLowLatencyVk.dll",
];

/// Fantastic Edition's project id (NVIDIA asks a custom engine for one; NGX's DLSS uses the same).
const PROJECT_ID: &CStr = c"6a3f1c2e-8d4b-4f7a-9e21-5c0b7d93e4a1";
const ENGINE_VERSION: &CStr = c"Fantastic Edition";

/// Streamline, loaded and started once per process. Vulkan objects made through it keep calling
/// into it, so it is never unloaded or shut down.
pub struct Streamline {
    _library: libloading::Library,
    entry: ash::Entry,
    is_feature_supported: abi::SlIsFeatureSupported,
    get_feature_function: abi::SlGetFeatureFunction,
    get_new_frame_token: abi::SlGetNewFrameToken,
    set_constants: abi::SlSetConstants,
    set_tag_for_frame: abi::SlSetTagForFrame,
}

// Safety: function pointers into Streamline, whose calls used here are thread safe
// (sl_core_api.h); the library handle is only kept.
unsafe impl Send for Streamline {}
unsafe impl Sync for Streamline {}

static STARTED: OnceLock<Result<Arc<Streamline>, String>> = OnceLock::new();

fn check(result: i32, what: &str) -> Result<(), String> {
    match result {
        0 => Ok(()),
        _ => Err(format!("{what}: {}", result_name(result))),
    }
}

/// Streamline's log, in the game's (`sl::PFun_LogMessageCallback`).
unsafe extern "C" fn log_message(kind: u32, message: *const c_char) {
    if message.is_null() {
        return;
    }
    // Safety: Streamline hands a NUL-terminated message, valid during the call.
    let text = unsafe { CStr::from_ptr(message) }.to_string_lossy();
    let text = text.trim_end();
    match kind {
        0 => log::debug!(target: "streamline", "{text}"),
        1 => log::warn!(target: "streamline", "{text}"),
        _ => log::error!(target: "streamline", "{text}"),
    }
}

impl Streamline {
    /// Streamline from the game's own folder, started (`slInit`) on the first call; later calls
    /// answer the same. Before any Vulkan object is made, as NVIDIA asks.
    pub fn start() -> Result<Arc<Self>, String> {
        STARTED
            .get_or_init(|| {
                let exe = std::env::current_exe().map_err(|e| format!("no game folder ({e})"))?;
                let dir = exe.parent().ok_or("no game folder")?;
                // Safety: NVIDIA's signed interposer, loaded from the game's folder.
                unsafe { Self::load(dir) }.map(Arc::new)
            })
            .clone()
    }

    /// # Safety
    /// `dir` holds NVIDIA's DLLs ([`DLLS`]).
    unsafe fn load(dir: &Path) -> Result<Self, String> {
        if !cfg!(windows) {
            return Err("NVIDIA ships Streamline's DLLs for Windows".into());
        }
        let path = dir.join(DLLS[0]);
        if !path.is_file() {
            return Err(format!("{} is not beside the game", DLLS[0]));
        }
        // Safety: the caller's promise; its initialisers only set Streamline up.
        let library = unsafe { libloading::Library::new(&path) }
            .map_err(|e| format!("{} did not load ({e})", DLLS[0]))?;
        macro_rules! symbol {
            ($name:literal, $ty:ty) => {
                // Safety: the export's C signature, as Streamline's headers declare it.
                *unsafe { library.get::<$ty>(concat!($name, "\0").as_bytes()) }
                    .map_err(|e| format!("{} has no {} ({e})", DLLS[0], $name))?
            };
        }
        let init = symbol!("slInit", abi::SlInit);
        let is_feature_supported = symbol!("slIsFeatureSupported", abi::SlIsFeatureSupported);
        let get_feature_function = symbol!("slGetFeatureFunction", abi::SlGetFeatureFunction);
        let get_new_frame_token = symbol!("slGetNewFrameToken", abi::SlGetNewFrameToken);
        let set_constants = symbol!("slSetConstants", abi::SlSetConstants);
        let set_tag_for_frame = symbol!("slSetTagForFrame", abi::SlSetTagForFrame);
        let get_instance_proc_addr =
            symbol!("vkGetInstanceProcAddr", vk::PFN_vkGetInstanceProcAddr);

        // The plugins are beside the interposer, in the game's folder (a wide string on Windows).
        let plugins: Vec<u16> = dir
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain([0])
            .collect();
        let paths = [plugins.as_ptr()];
        let features = [abi::FEATURE_DLSS_G, abi::FEATURE_REFLEX, abi::FEATURE_PCL];
        let preferences = abi::Preferences {
            base: abi::Base::new(abi::PREFERENCES, 1),
            show_console: false,
            log_level: abi::LOG_DEFAULT,
            paths_to_plugins: paths.as_ptr(),
            num_paths_to_plugins: paths.len() as u32,
            path_to_logs_and_data: ptr::null(),
            allocate_callback: ptr::null(),
            release_callback: ptr::null(),
            log_message_callback: Some(log_message),
            flags: abi::PREFERENCE_FLAGS,
            features_to_load: features.as_ptr(),
            num_features_to_load: features.len() as u32,
            application_id: 0,
            engine: abi::ENGINE_CUSTOM,
            engine_version: ENGINE_VERSION.as_ptr(),
            project_id: PROJECT_ID.as_ptr(),
            render_api: abi::RENDER_API_VULKAN,
        };
        // Safety: every pointer in `preferences` outlives the call.
        check(unsafe { init(&preferences, abi::SDK_VERSION) }, "slInit")?;
        // Safety: the interposer's vkGetInstanceProcAddr, Vulkan's loader entry point.
        let entry = unsafe {
            ash::Entry::from_static_fn(ash::StaticFn {
                get_instance_proc_addr,
            })
        };
        log::info!("Streamline started (DLSS Frame Generation, Reflex, PC Latency)");
        Ok(Self {
            _library: library,
            entry,
            is_feature_supported,
            get_feature_function,
            get_new_frame_token,
            set_constants,
            set_tag_for_frame,
        })
    }

    /// wgpu's Vulkan instance, made through Streamline's interposer as wgpu-hal makes its own
    /// (`Instance::init_with_callback`): the extensions wgpu wants, the instance extensions NGX
    /// usually asks for (DLSS Super Resolution runs on the same device), Vulkan 1.3.
    pub fn create_instance(
        &self,
        descriptor: &wgpu::InstanceDescriptor,
    ) -> Result<wgpu::Instance, String> {
        let entry = self.entry.clone();
        let flags = descriptor.flags;
        // Safety: the interposer's entry points, used as wgpu-hal uses Vulkan's loader.
        unsafe {
            let version = entry
                .try_enumerate_instance_version()
                .map_err(|e| format!("Vulkan's version: {e}"))?
                .unwrap_or(vk::API_VERSION_1_0);
            if version < vk::API_VERSION_1_1 {
                return Err("DLSS Frame Generation needs Vulkan 1.1".into());
            }
            let mut extensions =
                wgpu::hal::vulkan::Instance::desired_extensions(&entry, version, flags)
                    .map_err(|e| format!("Vulkan's extensions: {e}"))?;
            let offered = entry
                .enumerate_instance_extension_properties(None)
                .map_err(|e| format!("Vulkan's extensions: {e}"))?;
            for name in [
                c"VK_KHR_get_physical_device_properties2",
                c"VK_KHR_external_memory_capabilities",
                c"VK_KHR_external_semaphore_capabilities",
                c"VK_KHR_external_fence_capabilities",
            ] {
                let available = offered
                    .iter()
                    .any(|e| e.extension_name_as_c_str() == Ok(name));
                if available && !extensions.contains(&name) {
                    extensions.push(name);
                }
            }
            let app = vk::ApplicationInfo::default()
                .application_name(ENGINE_VERSION)
                .application_version(1)
                .engine_name(c"wgpu-hal")
                .engine_version(2)
                .api_version(vk::API_VERSION_1_3);
            let names: Vec<*const c_char> = extensions.iter().map(|e| e.as_ptr()).collect();
            let info = vk::InstanceCreateInfo::default()
                .application_info(&app)
                .enabled_extension_names(&names);
            let raw = entry
                .create_instance(&info, None)
                .map_err(|e| format!("Vulkan's instance through Streamline: {e}"))?;
            let has_nv_optimus = entry
                .enumerate_instance_layer_properties()
                .map(|layers| {
                    layers
                        .iter()
                        .any(|l| l.layer_name_as_c_str() == Ok(c"VK_LAYER_NV_optimus"))
                })
                .unwrap_or(false);
            let hal = wgpu::hal::vulkan::Instance::from_raw(
                entry,
                raw,
                version,
                0,
                None,
                extensions,
                flags,
                descriptor.memory_budget_thresholds,
                has_nv_optimus,
                None,
            )
            .map_err(|e| format!("wgpu on Streamline's instance: {e}"))?;
            Ok(wgpu::Instance::from_hal::<Vulkan>(hal))
        }
    }

    /// Whether DLSS-G runs on `adapter` (an NVIDIA GPU, its driver, the OS and hardware-accelerated
    /// GPU scheduling), or why not.
    pub fn supported(&self, adapter: &wgpu::Adapter) -> Result<(), String> {
        // Safety: only the physical device's handle is read.
        let physical = unsafe { adapter.as_hal::<Vulkan>() }
            .ok_or("not a Vulkan adapter")?
            .raw_physical_device();
        let info = abi::AdapterInfo {
            base: abi::Base::new(abi::ADAPTER_INFO, 1),
            device_luid: ptr::null_mut(),
            device_luid_size_in_bytes: 0,
            vk_physical_device: physical.as_raw() as *mut c_void,
        };
        // Safety: `info` outlives the call.
        check(
            unsafe { (self.is_feature_supported)(abi::FEATURE_DLSS_G, &info) },
            "DLSS Frame Generation",
        )
    }

    /// The features' functions, once Streamline's `vkCreateDevice` made the device, with Reflex's
    /// low-latency mode on: DLSS-G needs it.
    pub fn session(self: &Arc<Self>, adapter: &wgpu::Adapter) -> Result<Session, String> {
        let function = |feature: u32, name: &CStr| -> Result<*mut c_void, String> {
            let mut found = ptr::null_mut();
            // Safety: a NUL-terminated name and a place for the address.
            check(
                unsafe { (self.get_feature_function)(feature, name.as_ptr(), &mut found) },
                &name.to_string_lossy(),
            )?;
            match found.is_null() {
                true => Err(format!("{} is missing", name.to_string_lossy())),
                false => Ok(found),
            }
        };
        // Safety: each address has the signature Streamline's headers give its name.
        let session =
            unsafe {
                Session {
                    streamline: Arc::clone(self),
                    adapter: adapter.clone(),
                    set_options: std::mem::transmute::<*mut c_void, abi::SlDlssgSetOptions>(
                        function(abi::FEATURE_DLSS_G, c"slDLSSGSetOptions")?,
                    ),
                    get_state: std::mem::transmute::<*mut c_void, abi::SlDlssgGetState>(function(
                        abi::FEATURE_DLSS_G,
                        c"slDLSSGGetState",
                    )?),
                    reflex_set_options: std::mem::transmute::<*mut c_void, abi::SlReflexSetOptions>(
                        function(abi::FEATURE_REFLEX, c"slReflexSetOptions")?,
                    ),
                    reflex_sleep: std::mem::transmute::<*mut c_void, abi::SlReflexSleep>(function(
                        abi::FEATURE_REFLEX,
                        c"slReflexSleep",
                    )?),
                    pcl_set_marker: std::mem::transmute::<*mut c_void, abi::SlPclSetMarker>(
                        function(abi::FEATURE_PCL, c"slPCLSetMarker")?,
                    ),
                }
            };
        let reflex = abi::ReflexOptions {
            base: abi::Base::new(abi::REFLEX_OPTIONS, 1),
            mode: abi::REFLEX_LOW_LATENCY,
            frame_limit_us: 0,
            use_markers_to_optimize: false,
            virtual_key: 0,
            id_thread: 0,
        };
        // Safety: `reflex` outlives the call.
        check(
            unsafe { (session.reflex_set_options)(&reflex) },
            "Reflex low latency",
        )?;
        Ok(session)
    }
}

/// Where a frame is in its life, for Reflex and PC Latency (`sl::PCLMarker`).
#[derive(Clone, Copy, Debug)]
pub enum Marker {
    SimulationStart = 0,
    SimulationEnd = 1,
    RenderSubmitStart = 2,
    RenderSubmitEnd = 3,
    PresentStart = 4,
    PresentEnd = 5,
}

/// A frame's token: what its constants, tags and markers belong to.
#[derive(Clone)]
pub struct Frame {
    token: *mut abi::FrameToken,
    pub index: u32,
}

// Safety: an opaque token Streamline owns; its calls with it are thread safe.
unsafe impl Send for Frame {}
unsafe impl Sync for Frame {}

/// The camera this frame, as DLSS-G reads it (`sl::Constants`). Matrices are glam's
/// `to_cols_array_2d()`: Streamline's row-major, row-vector matrices as they stand.
#[derive(Clone, Copy, Debug)]
pub struct Constants {
    pub view_to_clip: [[f32; 4]; 4],
    pub clip_to_view: [[f32; 4]; 4],
    pub clip_to_previous_clip: [[f32; 4]; 4],
    pub previous_clip_to_clip: [[f32; 4]; 4],
    /// The projection's sub-pixel jitter this frame, in rendered pixels.
    pub jitter: [f32; 2],
    /// What turns a motion vector into a share of the frame (1 / its size for pixels).
    pub motion_scale: [f32; 2],
    pub camera_position: [f32; 3],
    pub camera_up: [f32; 3],
    pub camera_right: [f32; 3],
    pub camera_forward: [f32; 3],
    pub near: f32,
    pub far: f32,
    /// Vertical, in radians.
    pub fov: f32,
    pub aspect: f32,
    /// Near is 1 and far 0 (Horizon's reversed depth).
    pub depth_inverted: bool,
    /// The cut: the frame shares nothing with the one before.
    pub reset: bool,
}

/// What a tagged texture is to DLSS-G.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buffer {
    Depth,
    MotionVectors,
    /// The world as shown, without the hand and HUD: they are not moved with it.
    HudlessColor,
}

/// The `VkImageLayout` a tagged texture has when the frame is presented: what wgpu left it in
/// after its last use (a render pass, a copy into it, a sampled read).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    ColorAttachment,
    TransferDst,
    ShaderReadOnly,
    General,
}

impl Layout {
    fn raw(self) -> vk::ImageLayout {
        match self {
            Layout::ColorAttachment => vk::ImageLayout::COLOR_ATTACHMENT_OPTIMAL,
            Layout::TransferDst => vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            Layout::ShaderReadOnly => vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            Layout::General => vk::ImageLayout::GENERAL,
        }
    }
}

/// A texture DLSS-G reads at present: it must not change or go before then.
pub struct Tag<'a> {
    pub buffer: Buffer,
    pub texture: &'a wgpu::Texture,
    pub view: &'a wgpu::TextureView,
    pub layout: Layout,
    /// The part of it that holds the picture (`[left, top, width, height]`); `None` for all of it.
    pub area: Option<[u32; 4]>,
}

/// The made frames: `generated` per real frame (0 off, 1 for x2, 2 for x3, 3 for x4).
/// `parallel`: DLSS-G's work runs beside the game's queue instead of holding it until it ends
/// (`sl::DLSSGQueueParallelismMode::eBlockNoClientQueues`, Vulkan only); the game then waits on
/// `State::inputs_fence` before it changes a frame's tagged textures again
/// (`Session::wait_inputs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Options {
    pub generated: u32,
    pub parallel: bool,
}

/// DLSS-G's timeline semaphore and the value it reaches once it has read the inputs of the
/// last present (`sl::DLSSGState::inputsProcessingCompletionFence`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputsFence {
    semaphore: u64,
    pub value: u64,
}

/// What DLSS-G reports (`sl::DLSSGState`).
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// Made frames per real one this GPU and driver allow (1: x2 only; 3: up to x4).
    pub max_generated: u32,
    /// Frames shown for the last real one (1 + the made ones while it runs).
    pub presented: u32,
    /// `sl::DLSSGStatus` bits: 0 is fine.
    pub status: u32,
    /// The smallest side it runs at.
    pub min_size: u32,
    pub vram_bytes: u64,
    /// Read on the thread that presented, right after a present: when DLSS-G is through with
    /// that present's inputs.
    pub inputs_fence: Option<InputsFence>,
}

impl State {
    /// What `status` says, in words; `None` while fine.
    pub fn problem(&self) -> Option<&'static str> {
        let status = self.status;
        (status != 0).then_some(if status & 1 != 0 {
            "the window is too small"
        } else if status & 2 != 0 {
            "Reflex was not detected"
        } else if status & 4 != 0 {
            "the HDR format is not supported"
        } else if status & 8 != 0 {
            "the camera's constants are invalid"
        } else {
            "the driver turned it off"
        })
    }
}

/// DLSS-G on the device Streamline's interposer made.
pub struct Session {
    streamline: Arc<Streamline>,
    adapter: wgpu::Adapter,
    set_options: abi::SlDlssgSetOptions,
    get_state: abi::SlDlssgGetState,
    reflex_set_options: abi::SlReflexSetOptions,
    reflex_sleep: abi::SlReflexSleep,
    pcl_set_marker: abi::SlPclSetMarker,
}

// Safety: function pointers into Streamline's plugins, whose calls are thread safe.
unsafe impl Send for Session {}
unsafe impl Sync for Session {}

fn viewport() -> abi::ViewportHandle {
    abi::ViewportHandle {
        base: abi::Base::new(abi::VIEWPORT_HANDLE, 1),
        value: 0,
    }
}

fn boolean(value: bool) -> u8 {
    if value { abi::TRUE } else { abi::FALSE }
}

impl Session {
    /// A token for the frame numbered `index`: the one its constants, tags and markers name.
    pub fn new_frame(&self, index: u32) -> Result<Frame, String> {
        let mut token = ptr::null_mut();
        // Safety: a place for the token and the index, both outliving the call.
        check(
            unsafe { (self.streamline.get_new_frame_token)(&mut token, &index) },
            "slGetNewFrameToken",
        )?;
        Ok(Frame { token, index })
    }

    /// Reflex's wait before the frame starts: the CPU starts no sooner than the GPU can take it.
    pub fn sleep(&self, frame: &Frame) -> Result<(), String> {
        // Safety: Streamline's own token.
        check(unsafe { (self.reflex_sleep)(frame.token) }, "slReflexSleep")
    }

    pub fn marker(&self, frame: &Frame, marker: Marker) -> Result<(), String> {
        // Safety: Streamline's own token.
        check(
            unsafe { (self.pcl_set_marker)(marker as u32, frame.token) },
            "slPCLSetMarker",
        )
    }

    pub fn set_constants(&self, frame: &Frame, c: &Constants) -> Result<(), String> {
        let identity = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ];
        let constants = abi::Constants {
            base: abi::Base::new(abi::CONSTANTS, 2),
            camera_view_to_clip: c.view_to_clip,
            clip_to_camera_view: c.clip_to_view,
            clip_to_lens_clip: identity,
            clip_to_prev_clip: c.clip_to_previous_clip,
            prev_clip_to_clip: c.previous_clip_to_clip,
            jitter_offset: c.jitter,
            mvec_scale: c.motion_scale,
            camera_pinhole_offset: [0.0, 0.0],
            camera_pos: c.camera_position,
            camera_up: c.camera_up,
            camera_right: c.camera_right,
            camera_fwd: c.camera_forward,
            camera_near: c.near,
            camera_far: c.far,
            camera_fov: c.fov,
            camera_aspect_ratio: c.aspect,
            motion_vectors_invalid_value: f32::MAX,
            depth_inverted: boolean(c.depth_inverted),
            camera_motion_included: abi::TRUE,
            motion_vectors_3d: abi::FALSE,
            reset: boolean(c.reset),
            orthographic_projection: abi::FALSE,
            motion_vectors_dilated: abi::FALSE,
            motion_vectors_jittered: abi::FALSE,
            min_relative_linear_depth_object_separation: 40.0,
        };
        // Safety: everything outlives the call; Streamline copies the constants.
        check(
            unsafe { (self.streamline.set_constants)(&constants, frame.token, &viewport()) },
            "slSetConstants",
        )
    }

    /// Hands DLSS-G this frame's textures, valid until the frame is presented.
    pub fn tag(&self, frame: &Frame, tags: &[Tag<'_>]) -> Result<(), String> {
        let mut resources = Vec::with_capacity(tags.len());
        for tag in tags {
            // Safety: only the handles are read; the textures outlive the present (the caller's).
            let (image, view) = unsafe {
                let image = tag
                    .texture
                    .as_hal::<Vulkan>()
                    .ok_or("not a Vulkan texture")?
                    .raw_handle();
                let view = tag
                    .view
                    .as_hal::<Vulkan>()
                    .ok_or("not a Vulkan view")?
                    .raw_handle();
                (image, view)
            };
            // Safety: only the format table is read.
            let format = unsafe { self.adapter.as_hal::<Vulkan>() }
                .ok_or("not a Vulkan adapter")?
                .texture_format_as_raw(tag.texture.format());
            let size = tag.texture.size();
            resources.push(abi::Resource {
                base: abi::Base::new(abi::RESOURCE, 1),
                ty: abi::RESOURCE_TEX2D,
                native: image.as_raw() as *mut c_void,
                memory: ptr::null_mut(),
                view: view.as_raw() as *mut c_void,
                state: tag.layout.raw().as_raw() as u32,
                width: size.width,
                height: size.height,
                native_format: format.as_raw() as u32,
                mip_levels: tag.texture.mip_level_count(),
                array_layers: size.depth_or_array_layers,
                gpu_virtual_address: 0,
                flags: 0,
                usage: image_usage(tag.texture.usage(), tag.texture.format()).as_raw(),
                internal_flags: 0,
                reserved: 0,
            });
        }
        let raw: Vec<abi::ResourceTag> = tags
            .iter()
            .zip(resources.iter_mut())
            .map(|(tag, resource)| abi::ResourceTag {
                base: abi::Base::new(abi::RESOURCE_TAG, 1),
                resource,
                ty: match tag.buffer {
                    Buffer::Depth => abi::BUFFER_DEPTH,
                    Buffer::MotionVectors => abi::BUFFER_MOTION_VECTORS,
                    Buffer::HudlessColor => abi::BUFFER_HUDLESS_COLOR,
                },
                lifecycle: abi::VALID_UNTIL_PRESENT,
                extent: tag
                    .area
                    .map_or_else(Default::default, |[left, top, width, height]| abi::Extent {
                        top,
                        left,
                        width,
                        height,
                    }),
            })
            .collect();
        // Safety: the tags and their resources outlive the call; valid until present, they need
        // no command buffer (sl_core_api.h).
        check(
            unsafe {
                (self.streamline.set_tag_for_frame)(
                    frame.token,
                    &viewport(),
                    raw.as_ptr(),
                    raw.len() as u32,
                    ptr::null_mut(),
                )
            },
            "slSetTagForFrame",
        )
    }

    /// Made frames on (`generated` per real one) or off; from the next present on.
    pub fn set_options(&self, options: Options) -> Result<(), String> {
        let raw = dlssg_options(options);
        // Safety: `raw` outlives the call.
        check(
            unsafe { (self.set_options)(&viewport(), &raw) },
            "slDLSSGSetOptions",
        )
    }

    /// What DLSS-G reports now.
    pub fn state(&self) -> Result<State, String> {
        let mut raw = abi::DlssgState {
            base: abi::Base::new(abi::DLSSG_STATE, 4),
            estimated_vram_usage_in_bytes: 0,
            status: 0,
            min_width_or_height: 0,
            num_frames_actually_presented: 0,
            num_frames_to_generate_max: 0,
            b_reserved4: 0,
            b_is_vsync_support_available: 0,
            inputs_processing_completion_fence: ptr::null_mut(),
            last_present_inputs_processing_completion_fence_value: 0,
            b_is_dynamic_mfg_supported: 0,
        };
        // Safety: `raw` outlives the call; no options asked about.
        check(
            unsafe { (self.get_state)(&viewport(), &mut raw, ptr::null()) },
            "slDLSSGGetState",
        )?;
        Ok(State {
            max_generated: raw.num_frames_to_generate_max,
            presented: raw.num_frames_actually_presented,
            status: raw.status,
            min_size: raw.min_width_or_height,
            vram_bytes: raw.estimated_vram_usage_in_bytes,
            inputs_fence: (!raw.inputs_processing_completion_fence.is_null()).then_some(
                InputsFence {
                    semaphore: raw.inputs_processing_completion_fence as u64,
                    value: raw.last_present_inputs_processing_completion_fence_value,
                },
            ),
        })
    }

    /// `vkWaitSemaphores` on `device` (Vulkan 1.2's, or `VK_KHR_timeline_semaphore`'s), when it
    /// has one: `parallel` needs it (`wait_inputs`).
    fn wait_semaphores(device: &wgpu::Device) -> Option<vk::PFN_vkWaitSemaphores> {
        // Safety: only the device's handles are read while the guard lives.
        let hal = unsafe { device.as_hal::<Vulkan>() }?;
        let instance = hal.shared_instance().raw_instance();
        let handle = hal.raw_device().handle();
        [c"vkWaitSemaphores", c"vkWaitSemaphoresKHR"]
            .iter()
            // Safety: a live device of this instance and a function's name.
            .find_map(|name| unsafe { instance.get_device_proc_addr(handle, name.as_ptr()) })
            // Safety: the loader's pointer for that name has its signature.
            .map(|f| unsafe {
                std::mem::transmute::<unsafe extern "system" fn(), vk::PFN_vkWaitSemaphores>(f)
            })
    }

    /// Whether the game can wait on DLSS-G's inputs on `device` (`Options::parallel`).
    pub fn can_wait_inputs(device: &wgpu::Device) -> bool {
        Self::wait_semaphores(device).is_some()
    }

    /// Waits, at most `timeout`, until DLSS-G is through with the inputs `fence` names. `Ok(false)`
    /// when the time ran out.
    pub fn wait_inputs(
        device: &wgpu::Device,
        fence: InputsFence,
        timeout: std::time::Duration,
    ) -> Result<bool, String> {
        let wait = Self::wait_semaphores(device).ok_or("no vkWaitSemaphores")?;
        // Safety: the device's handle, read while the guard lives.
        let handle = unsafe { device.as_hal::<Vulkan>() }
            .ok_or("not a Vulkan device")?
            .raw_device()
            .handle();
        let semaphores = [vk::Semaphore::from_raw(fence.semaphore)];
        let values = [fence.value];
        let info = vk::SemaphoreWaitInfo::default()
            .semaphores(&semaphores)
            .values(&values);
        let nanos = u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX);
        // Safety: DLSS-G's timeline semaphore on this device; `info` outlives the call.
        match unsafe { wait(handle, &info, nanos) } {
            vk::Result::SUCCESS => Ok(true),
            vk::Result::TIMEOUT => Ok(false),
            e => Err(format!("vkWaitSemaphores: {e:?}")),
        }
    }
}

fn dlssg_options(options: Options) -> abi::DlssgOptions {
    abi::DlssgOptions {
        base: abi::Base::new(abi::DLSSG_OPTIONS, 5),
        mode: if options.generated > 0 {
            abi::DLSSG_ON
        } else {
            abi::DLSSG_OFF
        },
        num_frames_to_generate: options.generated.max(1),
        flags: 0,
        dynamic_res_width: 0,
        dynamic_res_height: 0,
        num_back_buffers: 0,
        mvec_depth_width: 0,
        mvec_depth_height: 0,
        color_width: 0,
        color_height: 0,
        color_buffer_format: 0,
        mvec_buffer_format: 0,
        depth_buffer_format: 0,
        hud_less_buffer_format: 0,
        ui_buffer_format: 0,
        on_error_callback: ptr::null(),
        b_reserved15: 2,
        queue_parallelism_mode: u32::from(options.parallel),
        enable_user_interface_recomposition: abi::FALSE,
        dynamic_target_frame_rate: 0.0,
    }
}

/// The `VkImageUsageFlags` wgpu-hal gave a texture of `usage` and `format`.
fn image_usage(usage: wgpu::TextureUsages, format: wgpu::TextureFormat) -> vk::ImageUsageFlags {
    let mut flags = vk::ImageUsageFlags::empty();
    if usage.contains(wgpu::TextureUsages::COPY_SRC) {
        flags |= vk::ImageUsageFlags::TRANSFER_SRC;
    }
    if usage.contains(wgpu::TextureUsages::COPY_DST) {
        flags |= vk::ImageUsageFlags::TRANSFER_DST;
    }
    if usage.contains(wgpu::TextureUsages::TEXTURE_BINDING) {
        flags |= vk::ImageUsageFlags::SAMPLED;
    }
    if usage.contains(wgpu::TextureUsages::STORAGE_BINDING) {
        flags |= vk::ImageUsageFlags::STORAGE;
    }
    if usage.contains(wgpu::TextureUsages::RENDER_ATTACHMENT) {
        flags |= if format.is_depth_stencil_format() {
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT
        } else {
            vk::ImageUsageFlags::COLOR_ATTACHMENT
        };
    }
    flags
}

#[cfg(test)]
mod tests {
    #[test]
    fn options_ask_for_the_made_frames_or_turn_them_off() {
        let x4 = super::dlssg_options(super::Options {
            generated: 3,
            parallel: false,
        });
        assert_eq!((x4.mode, x4.num_frames_to_generate), (1, 3));
        assert_eq!(x4.queue_parallelism_mode, 0);
        let off = super::dlssg_options(super::Options {
            generated: 0,
            parallel: true,
        });
        assert_eq!((off.mode, off.num_frames_to_generate), (0, 1));
        // `eBlockNoClientQueues`.
        assert_eq!(off.queue_parallelism_mode, 1);
    }

    #[test]
    fn the_sdk_version_is_streamline_2_14_16() {
        assert_eq!(super::abi::SDK_VERSION, 0x0002_000e_0010_fedc);
    }

    #[test]
    fn a_result_is_named_as_nvidia_s_headers_spell_it() {
        assert_eq!(super::result_name(0), "eOk");
        assert_eq!(super::result_name(32), "eErrorFeatureNotSupported");
        assert_eq!(super::result_name(-1), "result -1");
    }
}

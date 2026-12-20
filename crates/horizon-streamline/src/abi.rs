//! Streamline 2.14.16's C ABI (`include/sl*.h` of NVIDIA-RTX/Streamline, MIT), mirrored field by
//! field. Every struct starts with `sl::BaseStructure` (next, the struct's GUID, its version); the
//! sizes and offsets below were measured with clang on the headers and are checked at compile time,
//! so a field out of place fails the build instead of handing NVIDIA's DLLs a wrong struct.

use std::ffi::{c_char, c_void};
use std::ptr;

/// `sl::StructType`: a GUID.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructType {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

/// `sl::BaseStructure`.
#[repr(C)]
pub struct Base {
    pub next: *mut c_void,
    pub ty: StructType,
    pub version: usize,
}

impl Base {
    pub const fn new(ty: StructType, version: usize) -> Self {
        Self {
            next: ptr::null_mut(),
            ty,
            version,
        }
    }
}

const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> StructType {
    StructType {
        data1,
        data2,
        data3,
        data4,
    }
}

pub const PREFERENCES: StructType = guid(
    0x1ca1_0965,
    0xbf8e,
    0x432b,
    [0x8d, 0xa1, 0x67, 0x16, 0xd8, 0x79, 0xfb, 0x14],
);
pub const RESOURCE: StructType = guid(
    0x3a9d_70cf,
    0x2418,
    0x4b72,
    [0x83, 0x91, 0x13, 0xf8, 0x72, 0x1c, 0x72, 0x61],
);
pub const RESOURCE_TAG: StructType = guid(
    0x4c6a_5aad,
    0xb445,
    0x496c,
    [0x87, 0xff, 0x1a, 0xf3, 0x84, 0x5b, 0xe6, 0x53],
);
pub const VIEWPORT_HANDLE: StructType = guid(
    0x171b_6435,
    0x9b3c,
    0x4fc8,
    [0x99, 0x94, 0xfb, 0xe5, 0x25, 0x69, 0xaa, 0xa4],
);
pub const CONSTANTS: StructType = guid(
    0xdcd3_5ad7,
    0x4e4a,
    0x4bad,
    [0xa9, 0x0c, 0xe0, 0xc4, 0x9e, 0xb2, 0x3a, 0xfe],
);
pub const DLSSG_OPTIONS: StructType = guid(
    0xfac5_f1cb,
    0x2dfd,
    0x4f36,
    [0xa1, 0xe6, 0x3a, 0x9e, 0x86, 0x52, 0x56, 0xc5],
);
pub const DLSSG_STATE: StructType = guid(
    0xcc8a_c8e1,
    0xa179,
    0x44f5,
    [0x97, 0xfa, 0xe7, 0x41, 0x12, 0xf9, 0xbc, 0x61],
);
pub const REFLEX_OPTIONS: StructType = guid(
    0xf03a_f81a,
    0x6d0b,
    0x4902,
    [0xa6, 0x51, 0xc4, 0x96, 0x5e, 0x21, 0x54, 0x34],
);
pub const ADAPTER_INFO: StructType = guid(
    0x0677_315f,
    0xa746,
    0x4492,
    [0x9f, 0x42, 0xcb, 0x61, 0x42, 0xc9, 0xc3, 0xd4],
);

/// `sl::kSDKVersion` of 2.14.16: major << 48 | minor << 32 | patch << 16 | the magic 0xfedc.
pub const SDK_VERSION: u64 = (2 << 48) | (14 << 32) | (16 << 16) | 0xfedc;

/// `sl::Feature`s.
pub const FEATURE_REFLEX: u32 = 3;
pub const FEATURE_PCL: u32 = 4;
pub const FEATURE_DLSS_G: u32 = 1000;

/// `sl::PreferenceFlags`: Streamline's defaults (`eDisableCLStateTracking | eAllowOTA |
/// eLoadDownloadedPlugins`) and the frame-token tagging `slSetTagForFrame` needs.
pub const PREFERENCE_FLAGS: u64 = (1 << 0) | (1 << 3) | (1 << 6) | (1 << 7);
/// `sl::LogLevel::eDefault`, `sl::EngineType::eCustom`, `sl::RenderAPI::eVulkan`.
pub const LOG_DEFAULT: u32 = 1;
pub const ENGINE_CUSTOM: u32 = 0;
pub const RENDER_API_VULKAN: u32 = 2;

/// `sl::PFun_LogMessageCallback`.
pub type LogCallback = unsafe extern "C" fn(kind: u32, message: *const c_char);

/// `sl::Preferences` (version 1).
#[repr(C)]
pub struct Preferences {
    pub base: Base,
    pub show_console: bool,
    pub log_level: u32,
    /// `const wchar_t**`: UTF-16 on Windows.
    pub paths_to_plugins: *const *const u16,
    pub num_paths_to_plugins: u32,
    pub path_to_logs_and_data: *const u16,
    pub allocate_callback: *const c_void,
    pub release_callback: *const c_void,
    pub log_message_callback: Option<LogCallback>,
    pub flags: u64,
    pub features_to_load: *const u32,
    pub num_features_to_load: u32,
    pub application_id: u32,
    pub engine: u32,
    pub engine_version: *const c_char,
    pub project_id: *const c_char,
    pub render_api: u32,
}

/// `sl::ResourceType::eTex2d`.
pub const RESOURCE_TEX2D: i8 = 0;

/// `sl::Resource` (version 1). On Vulkan `native` is the `VkImage`, `view` its `VkImageView`,
/// `state` the `VkImageLayout` it has when Streamline reads it, `native_format` its `VkFormat`,
/// `flags` its `VkImageCreateFlags` and `usage` its `VkImageUsageFlags`.
#[repr(C)]
pub struct Resource {
    pub base: Base,
    pub ty: i8,
    pub native: *mut c_void,
    pub memory: *mut c_void,
    pub view: *mut c_void,
    pub state: u32,
    pub width: u32,
    pub height: u32,
    pub native_format: u32,
    pub mip_levels: u32,
    pub array_layers: u32,
    pub gpu_virtual_address: u64,
    pub flags: u32,
    pub usage: u32,
    pub internal_flags: u16,
    pub reserved: u16,
}

/// `sl::Extent`: a sub-rectangle, all zero for the whole resource.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Extent {
    pub top: u32,
    pub left: u32,
    pub width: u32,
    pub height: u32,
}

/// `sl::BufferType`s.
pub const BUFFER_DEPTH: u32 = 0;
pub const BUFFER_MOTION_VECTORS: u32 = 1;
pub const BUFFER_HUDLESS_COLOR: u32 = 2;

/// `sl::ResourceLifecycle::eValidUntilPresent`.
pub const VALID_UNTIL_PRESENT: u32 = 1;

/// `sl::ResourceTag` (version 1).
#[repr(C)]
pub struct ResourceTag {
    pub base: Base,
    pub resource: *mut Resource,
    pub ty: u32,
    pub lifecycle: u32,
    pub extent: Extent,
}

/// `sl::ViewportHandle` (version 1).
#[repr(C)]
pub struct ViewportHandle {
    pub base: Base,
    pub value: u32,
}

/// `sl::Boolean`.
pub const FALSE: u8 = 0;
pub const TRUE: u8 = 1;

/// `sl::Constants` (version 2). Matrices are row-major with row vectors (DirectX's
/// convention): glam's column-major `to_cols_array_2d()` is such a matrix as it stands.
#[repr(C)]
pub struct Constants {
    pub base: Base,
    pub camera_view_to_clip: [[f32; 4]; 4],
    pub clip_to_camera_view: [[f32; 4]; 4],
    pub clip_to_lens_clip: [[f32; 4]; 4],
    pub clip_to_prev_clip: [[f32; 4]; 4],
    pub prev_clip_to_clip: [[f32; 4]; 4],
    pub jitter_offset: [f32; 2],
    pub mvec_scale: [f32; 2],
    pub camera_pinhole_offset: [f32; 2],
    pub camera_pos: [f32; 3],
    pub camera_up: [f32; 3],
    pub camera_right: [f32; 3],
    pub camera_fwd: [f32; 3],
    pub camera_near: f32,
    pub camera_far: f32,
    pub camera_fov: f32,
    pub camera_aspect_ratio: f32,
    pub motion_vectors_invalid_value: f32,
    pub depth_inverted: u8,
    pub camera_motion_included: u8,
    pub motion_vectors_3d: u8,
    pub reset: u8,
    pub orthographic_projection: u8,
    pub motion_vectors_dilated: u8,
    pub motion_vectors_jittered: u8,
    pub min_relative_linear_depth_object_separation: f32,
}

/// `sl::DLSSGMode`.
pub const DLSSG_OFF: u32 = 0;
pub const DLSSG_ON: u32 = 1;

/// `sl::DLSSGOptions` (version 5).
#[repr(C)]
pub struct DlssgOptions {
    pub base: Base,
    pub mode: u32,
    pub num_frames_to_generate: u32,
    pub flags: u32,
    pub dynamic_res_width: u32,
    pub dynamic_res_height: u32,
    pub num_back_buffers: u32,
    pub mvec_depth_width: u32,
    pub mvec_depth_height: u32,
    pub color_width: u32,
    pub color_height: u32,
    pub color_buffer_format: u32,
    pub mvec_buffer_format: u32,
    pub depth_buffer_format: u32,
    pub hud_less_buffer_format: u32,
    pub ui_buffer_format: u32,
    pub on_error_callback: *const c_void,
    pub b_reserved15: u8,
    pub queue_parallelism_mode: u32,
    pub enable_user_interface_recomposition: u8,
    pub dynamic_target_frame_rate: f32,
}

/// `sl::DLSSGState` (version 4).
#[repr(C)]
pub struct DlssgState {
    pub base: Base,
    pub estimated_vram_usage_in_bytes: u64,
    pub status: u32,
    pub min_width_or_height: u32,
    pub num_frames_actually_presented: u32,
    pub num_frames_to_generate_max: u32,
    pub b_reserved4: u8,
    pub b_is_vsync_support_available: u8,
    pub inputs_processing_completion_fence: *mut c_void,
    pub last_present_inputs_processing_completion_fence_value: u64,
    pub b_is_dynamic_mfg_supported: u8,
}

/// `sl::ReflexMode::eLowLatency`.
pub const REFLEX_LOW_LATENCY: u32 = 1;

/// `sl::ReflexOptions` (version 1).
#[repr(C)]
pub struct ReflexOptions {
    pub base: Base,
    pub mode: u32,
    pub frame_limit_us: u32,
    pub use_markers_to_optimize: bool,
    pub virtual_key: u16,
    pub id_thread: u32,
}

/// `sl::AdapterInfo` (version 1).
#[repr(C)]
pub struct AdapterInfo {
    pub base: Base,
    pub device_luid: *mut u8,
    pub device_luid_size_in_bytes: u32,
    pub vk_physical_device: *mut c_void,
}

/// `sl::FrameToken`: opaque, Streamline's own.
pub type FrameToken = c_void;

/// The exported core functions (`sl_core_api.h`); C++ references are pointers.
pub type SlInit = unsafe extern "C" fn(*const Preferences, u64) -> i32;
pub type SlIsFeatureSupported = unsafe extern "C" fn(u32, *const AdapterInfo) -> i32;
pub type SlGetFeatureFunction = unsafe extern "C" fn(u32, *const c_char, *mut *mut c_void) -> i32;
pub type SlGetNewFrameToken = unsafe extern "C" fn(*mut *mut FrameToken, *const u32) -> i32;
pub type SlSetConstants =
    unsafe extern "C" fn(*const Constants, *const FrameToken, *const ViewportHandle) -> i32;
pub type SlSetTagForFrame = unsafe extern "C" fn(
    *const FrameToken,
    *const ViewportHandle,
    *const ResourceTag,
    u32,
    *mut c_void,
) -> i32;

/// The features' functions, from `slGetFeatureFunction`.
pub type SlDlssgSetOptions =
    unsafe extern "C" fn(*const ViewportHandle, *const DlssgOptions) -> i32;
pub type SlDlssgGetState =
    unsafe extern "C" fn(*const ViewportHandle, *mut DlssgState, *const DlssgOptions) -> i32;
pub type SlReflexSetOptions = unsafe extern "C" fn(*const ReflexOptions) -> i32;
pub type SlReflexSleep = unsafe extern "C" fn(*const FrameToken) -> i32;
pub type SlPclSetMarker = unsafe extern "C" fn(u32, *const FrameToken) -> i32;

/// `sl::Result`'s names, by value.
const RESULTS: &[&str] = &[
    "eOk",
    "eErrorIO",
    "eErrorDriverOutOfDate",
    "eErrorOSOutOfDate",
    "eErrorOSDisabledHWS",
    "eErrorDeviceNotCreated",
    "eErrorNoSupportedAdapterFound",
    "eErrorAdapterNotSupported",
    "eErrorNoPlugins",
    "eErrorVulkanAPI",
    "eErrorDXGIAPI",
    "eErrorD3DAPI",
    "eErrorNRDAPI",
    "eErrorNVAPI",
    "eErrorReflexAPI",
    "eErrorNGXFailed",
    "eErrorJSONParsing",
    "eErrorMissingProxy",
    "eErrorMissingResourceState",
    "eErrorInvalidIntegration",
    "eErrorMissingInputParameter",
    "eErrorNotInitialized",
    "eErrorComputeFailed",
    "eErrorInitNotCalled",
    "eErrorExceptionHandler",
    "eErrorInvalidParameter",
    "eErrorMissingConstants",
    "eErrorDuplicatedConstants",
    "eErrorMissingOrInvalidAPI",
    "eErrorCommonConstantsMissing",
    "eErrorUnsupportedInterface",
    "eErrorFeatureMissing",
    "eErrorFeatureNotSupported",
    "eErrorFeatureMissingHooks",
    "eErrorFeatureFailedToLoad",
    "eErrorFeatureWrongPriority",
    "eErrorFeatureMissingDependency",
    "eErrorFeatureManagerInvalidState",
    "eErrorInvalidState",
    "eWarnOutOfVRAM",
];

/// A result's name, as NVIDIA's headers spell it.
pub fn result_name(result: i32) -> String {
    usize::try_from(result)
        .ok()
        .and_then(|i| RESULTS.get(i))
        .map_or_else(|| format!("result {result}"), |name| (*name).to_string())
}

#[cfg(target_pointer_width = "64")]
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<Base>() == 32);
    assert!(size_of::<Preferences>() == 144);
    assert!(offset_of!(Preferences, log_level) == 36);
    assert!(offset_of!(Preferences, paths_to_plugins) == 40);
    assert!(offset_of!(Preferences, flags) == 88);
    assert!(offset_of!(Preferences, features_to_load) == 96);
    assert!(offset_of!(Preferences, application_id) == 108);
    assert!(offset_of!(Preferences, engine) == 112);
    assert!(offset_of!(Preferences, engine_version) == 120);
    assert!(offset_of!(Preferences, project_id) == 128);
    assert!(offset_of!(Preferences, render_api) == 136);
    assert!(size_of::<Resource>() == 112);
    assert!(offset_of!(Resource, native) == 40);
    assert!(offset_of!(Resource, view) == 56);
    assert!(offset_of!(Resource, state) == 64);
    assert!(offset_of!(Resource, native_format) == 76);
    assert!(offset_of!(Resource, gpu_virtual_address) == 88);
    assert!(offset_of!(Resource, usage) == 100);
    assert!(offset_of!(Resource, internal_flags) == 104);
    assert!(size_of::<ResourceTag>() == 64);
    assert!(offset_of!(ResourceTag, ty) == 40);
    assert!(offset_of!(ResourceTag, lifecycle) == 44);
    assert!(offset_of!(ResourceTag, extent) == 48);
    assert!(size_of::<ViewportHandle>() == 40);
    assert!(size_of::<Constants>() == 456);
    assert!(offset_of!(Constants, jitter_offset) == 352);
    assert!(offset_of!(Constants, camera_pos) == 376);
    assert!(offset_of!(Constants, camera_near) == 424);
    assert!(offset_of!(Constants, motion_vectors_invalid_value) == 440);
    assert!(offset_of!(Constants, depth_inverted) == 444);
    assert!(offset_of!(Constants, motion_vectors_jittered) == 450);
    assert!(offset_of!(Constants, min_relative_linear_depth_object_separation) == 452);
    assert!(size_of::<DlssgOptions>() == 120);
    assert!(offset_of!(DlssgOptions, ui_buffer_format) == 88);
    assert!(offset_of!(DlssgOptions, on_error_callback) == 96);
    assert!(offset_of!(DlssgOptions, b_reserved15) == 104);
    assert!(offset_of!(DlssgOptions, queue_parallelism_mode) == 108);
    assert!(offset_of!(DlssgOptions, enable_user_interface_recomposition) == 112);
    assert!(offset_of!(DlssgOptions, dynamic_target_frame_rate) == 116);
    assert!(size_of::<DlssgState>() == 88);
    assert!(offset_of!(DlssgState, status) == 40);
    assert!(offset_of!(DlssgState, num_frames_actually_presented) == 48);
    assert!(offset_of!(DlssgState, num_frames_to_generate_max) == 52);
    assert!(offset_of!(DlssgState, inputs_processing_completion_fence) == 64);
    assert!(offset_of!(DlssgState, b_is_dynamic_mfg_supported) == 80);
    assert!(size_of::<ReflexOptions>() == 48);
    assert!(offset_of!(ReflexOptions, use_markers_to_optimize) == 40);
    assert!(offset_of!(ReflexOptions, virtual_key) == 42);
    assert!(offset_of!(ReflexOptions, id_thread) == 44);
    assert!(size_of::<AdapterInfo>() == 56);
    assert!(offset_of!(AdapterInfo, vk_physical_device) == 48);
};

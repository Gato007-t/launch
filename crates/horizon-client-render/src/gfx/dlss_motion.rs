//! The motion vectors NVIDIA DLSS (`dlss.rs`) and DLSS Frame Generation (`dlss_g.rs`) read, apart
//! from both so they are tested in every build: the camera's, from the depth, and each mob's,
//! player's and item's own, from the motion guide (`motion_guide.rs`). With the camera's alone,
//! what moves on its own left a trail behind it, and the made frames showed it where the world
//! went instead of where it went.

/// The camera's motion vectors, in rendered pixels from this frame's (unjittered) position of a
/// pixel to the previous frame's, as DLSS reads them (`LowResolutionMotionVectors`, not
/// jittered): Horizon's TAA reprojection (`world_post.wgsl`'s `fs_taa`), written out; where a mob,
/// a player or an item shows, its own motion (`objects`, `motion_guide.rs`).
pub(super) const MOTION_WGSL: &str = "
struct Motion {
    reproject: mat4x4<f32>,
    // xy: this frame's jitter in clip space; z: 1 for a shader pack's picture; w: 1 when
    // `objects` is this frame's.
    jitter: vec4<f32>,
}
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> motion: Motion;
@group(0) @binding(2) var objects: texture_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec2<f32> {
    let size = vec2<f32>(textureDimensions(depth));
    if motion.jitter.w > 0.5 {
        // z 1: the UV what moves on its own had last frame less the one it has now.
        let own = textureLoad(objects, vec2<i32>(p.xy), 0);
        if own.z > 0.5 {
            return own.xy * size;
        }
    }
    // The point this pixel shows, without the jitter that moved it.
    let uv = p.xy / size - motion.jitter.xy * vec2(0.5, -0.5);
    let d = textureLoad(depth, vec2<i32>(p.xy), 0);
    // A shader pack's first-person hand (its depth scaled by `MC_HAND_DEPTH`, 0.4375 to
    // 0.5625) stays where it is on screen while the camera turns: moved with the world, it
    // smeared.
    if motion.jitter.z > 0.5 && d >= 0.4375 && d <= 0.5625 {
        return vec2(0.0);
    }
    let ndc = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let previous = motion.reproject * vec4(ndc, d, 1.0);
    let before = vec2(0.5, -0.5) * previous.xy / previous.w + 0.5;
    return (before - uv) * size;
}
";

/// The depth and motion vectors DLSS-G reads, at the world's size: one triangle over the target;
/// each pixel's motion is from this frame's (unjittered) position to the previous frame's, in
/// pixels (what moves on its own, from `objects`, `motion_guide.rs`), and its depth Horizon's (1 at the near plane). A shader pack's depth (`pack`) is GL's:
/// its rows upside down and 0 at the near plane.
pub(super) const INPUTS_WGSL: &str = "
struct Inputs {
    reproject: mat4x4<f32>,
    // xy: this frame's jitter in clip space; z: 1 for a shader pack's depth; w: 1 when
    // `objects` is this frame's.
    jitter: vec4<f32>,
}
@group(0) @binding(0) var depth: texture_depth_2d;
@group(0) @binding(1) var<uniform> inputs: Inputs;
@group(0) @binding(2) var objects: texture_2d<f32>;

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
    if inputs.jitter.w > 0.5 {
        // z 1: the UV what moves on its own had last frame less the one it has now. The
        // guide's rows are the screen's, a shader pack's depth or not.
        let own = textureLoad(objects, vec2<i32>(p.xy), 0);
        if own.z > 0.5 {
            out.motion = vec4(own.xy * size, 0.0, 0.0);
        }
    }
    out.depth = d;
    return out;
}
";

/// The blank texel `objects` binds on a frame without the motion guide.
pub(super) fn no_objects(device: &wgpu::Device) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("DLSS without objects"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: super::frame_gen::motion::FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}

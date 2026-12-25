// Frame generation's motion vectors for what moves on its own (mobs, dropped items): each
// vertex drawn where the world pass drew it, with where it was last frame; only the pixels
// the world shows it at keep its vector: where the depth is its own, or, for translucent
// items (which don't write depth), where its texture shows and nothing is in front.

struct Params {
    // The world's projection this frame (TAA's jitter in it), the same without the jitter,
    // and last frame's projection from this frame's camera.
    jittered: mat4x4<f32>,
    current: mat4x4<f32>,
    previous: mat4x4<f32>,
    // The world warp (`Globals.world_warp`): moving things are drawn bent this frame.
    world_warp: array<vec4<f32>, 2>,
    // Where they were drawn last frame through a warp (gfx/world_warp.rs `WarpedMotion`): the
    // previous position moved to the previous camera, bent and projected as that frame did.
    unproject: mat4x4<f32>,
    previous_view_proj: mat4x4<f32>,
    offset: vec4<f32>,
    warp: array<vec4<f32>, 2>,
    previous_warp: array<vec4<f32>, 2>,
};

@group(0) @binding(0) var<uniform> params: Params;
// A depth view bound as unfilterable float: naga's GLSL backend cannot
// `textureLoad` a depth texture, and the texel is the same value.
@group(0) @binding(1) var depth: texture_2d<f32>;
@group(0) @binding(2) var atlas: texture_2d<f32>;
@group(0) @binding(3) var atlas_sampler: sampler;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) current: vec4<f32>,
    @location(1) previous: vec4<f32>,
    @location(2) uv: vec2<f32>,
    // TRANSLUCENT, NEW.
    @location(3) @interpolate(flat) flags: u32,
};

// A translucent item, whose texture says where it shows.
const TRANSLUCENT: u32 = 1u;
// Nothing to match last frame: drawn as w = 1 only.
const NEW: u32 = 2u;

// An entity posed on the GPU (`entity_skin.rs`): its vertices this frame in `posed` and last
// frame's in `posed_before`, both `VERTEX_WORDS` words each (`mesher::Vertex`) and relative to their
// own frame's camera, which `shift` moves to this frame's.
struct PosedRun {
    shift: vec3<f32>,
    now: u32,
    then: u32,
    // Farther than this between two frames it jumped: no motion of its own.
    cut: f32,
    spare: vec2<u32>,
};
const VERTEX_WORDS: u32 = 11u;
@group(0) @binding(4) var<storage, read> posed: array<u32>;
@group(0) @binding(5) var<storage, read> posed_before: array<u32>;
@group(0) @binding(6) var<storage, read> posed_runs: array<PosedRun>;

@vertex fn vs_motion(@location(0) position: vec3<f32>, @location(1) previous: vec3<f32>,
    @location(2) uv: vec2<f32>, @location(3) flags: u32) -> Out {
    return moved(position, previous, uv, flags);
}

fn posed_position(vertex: u32) -> vec3<f32> {
    let w = vertex * VERTEX_WORDS;
    return bitcast<vec3<f32>>(vec3(posed[w], posed[w + 1u], posed[w + 2u]));
}

fn posed_position_before(vertex: u32) -> vec3<f32> {
    let w = vertex * VERTEX_WORDS;
    return bitcast<vec3<f32>>(vec3(posed_before[w], posed_before[w + 1u], posed_before[w + 2u]));
}

// Two triangles a quad, an instance a run.
@vertex fn vs_posed(@builtin(vertex_index) i: u32, @builtin(instance_index) entity: u32) -> Out {
    let run = posed_runs[entity];
    let k = i % 6u;
    let corner = select(select(k - 2u, 0u, k == 3u), k, k < 3u);
    let quad = i / 6u * 4u;
    // The same quad as last frame's: its texture and its layer.
    let a = (run.now + quad) * VERTEX_WORDS;
    let b = (run.then + quad) * VERTEX_WORDS;
    let same = posed[a + 3u] == posed_before[b + 3u] && posed[a + 4u] == posed_before[b + 4u]
        && posed[a + 5u] == posed_before[b + 5u];
    let first = posed_position(run.now);
    let first_before = posed_position_before(run.then);
    let near = distance(first_before + run.shift, first) <= run.cut
        || (length(run.shift) > run.cut && distance(first_before, first) <= run.cut);
    if !(same && near) {
        // Nowhere: the camera's motion stands.
        var none: Out;
        none.clip = vec4(2.0, 2.0, 2.0, 1.0);
        return none;
    }
    return moved(posed_position(run.now + quad + corner),
        posed_position_before(run.then + quad + corner) + run.shift, vec2(0.0), 0u);
}

fn moved(position: vec3<f32>, previous: vec3<f32>, uv: vec2<f32>, flags: u32) -> Out {
    var out: Out;
    out.uv = uv;
    out.flags = flags;
    let now = horizon_warp(position, params.world_warp);
    out.clip = params.jittered * vec4(now, 1.0);
    out.current = params.current * vec4(now, 1.0);
    if params.warp[0].x != 0.0 || params.previous_warp[0].x != 0.0 {
        let there = previous + params.offset.xyz;
        out.previous = params.previous_view_proj * vec4(horizon_warp(there, params.previous_warp), 1.0);
    } else {
        out.previous = params.previous * vec4(previous, 1.0);
    }
    return out;
}

// xy: the motion vector in UV (to where the pixel was last frame, FSR's convention), z: 1;
// w: 1 alone for NEW.
@fragment fn fs_motion(in: Out) -> @location(0) vec4<f32> {
    let stored = textureLoad(depth, vec2<i32>(in.clip.xy), 0).r;
    let tolerance = stored * 1e-3 + 1e-7;
    // Not what the world shows here: a transparent texel, or behind something.
    if (in.flags & TRANSLUCENT) != 0u {
        let alpha = textureSampleLevel(atlas, atlas_sampler, in.uv, 0.0).a;
        if alpha < 0.1 || in.clip.z < stored - tolerance {
            discard;
        }
    } else if abs(in.clip.z - stored) > tolerance {
        discard;
    }
    if (in.flags & NEW) != 0u {
        return vec4(0.0, 0.0, 0.0, 1.0);
    }
    if in.previous.w <= 0.0 {
        discard;
    }
    let now = in.current.xy / in.current.w;
    let then = in.previous.xy / in.previous.w;
    return vec4((then - now) * vec2(0.5, -0.5), 1.0, 0.0);
}

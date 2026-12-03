//! Whether a pack moves its own projection by a sub-pixel jitter each frame, as packs with a
//! temporal anti-aliasing of their own do (SEUS's `TemporalJitterProjPos`, BSL's and
//! Complementary's `TAAJitter` from `framemod8`, Photon's `taa_offset`): their picture already
//! comes out of their TAA, and an upscaler that jitters the projection again on top of theirs
//! sees it move under it every frame.
use std::collections::BTreeSet;

use naga::{AddressSpace, Block, Expression, Function, Handle, Module, ShaderStage, Statement};

use crate::{Post, Program};

/// The game's frame counter: every TAA jitter is a sequence over it.
const FRAME_COUNTER: &str = "frameCounter";

impl Post {
    /// Whether the pack's world programs (`gbuffers_terrain` and the others that draw the world)
    /// jitter their own projection: their vertex stage reads `frameCounter`, directly or through
    /// a custom uniform that follows it (`uniform.float.framemod8 = frameCounter % 8`).
    pub fn jitters(&self) -> bool {
        let mut names = self.custom.following(FRAME_COUNTER);
        names.push(FRAME_COUNTER);
        [
            &self.terrain,
            &self.terrain_cutout,
            &self.water,
            &self.entities,
            &self.block,
            &self.hand,
        ]
        .into_iter()
        .flatten()
        .filter_map(|p| p.program.as_ref())
        .any(|p| {
            let read = p.vertex_uniforms();
            names.iter().any(|n| read.contains(*n))
        })
    }
}

impl Program {
    /// The uniform-block members the vertex stage reads, in its entry point and every function
    /// it calls.
    pub fn vertex_uniforms(&self) -> BTreeSet<String> {
        // GLSL's front end makes an expression for each member of a block in every function,
        // read or not: only those still there once the unused ones go are read.
        let mut module = self.vertex.clone();
        naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
        let mut out = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for entry in module.entry_points.iter() {
            if entry.stage == ShaderStage::Vertex {
                reads(&module, &entry.function, &mut seen, &mut out);
            }
        }
        out
    }
}

/// The uniform members `function` and its callees read, each callee once.
fn reads(
    module: &Module,
    function: &Function,
    seen: &mut BTreeSet<Handle<Function>>,
    out: &mut BTreeSet<String>,
) {
    for (_, expression) in function.expressions.iter() {
        let Expression::AccessIndex { base, index } = *expression else {
            continue;
        };
        let Expression::GlobalVariable(global) = function.expressions[base] else {
            continue;
        };
        let global = &module.global_variables[global];
        if global.space != AddressSpace::Uniform {
            continue;
        }
        if let naga::TypeInner::Struct { members, .. } = &module.types[global.ty].inner
            && let Some(name) = members.get(index as usize).and_then(|m| m.name.as_ref())
        {
            out.insert(name.clone());
        }
    }
    let mut callees = Vec::new();
    calls(&function.body, &mut callees);
    for callee in callees {
        if seen.insert(callee) {
            reads(module, &module.functions[callee], seen, out);
        }
    }
}

/// The functions `block` calls, nested blocks included.
fn calls(block: &Block, out: &mut Vec<Handle<Function>>) {
    for statement in block.iter() {
        match statement {
            Statement::Call { function, .. } => out.push(*function),
            Statement::Block(b) => calls(b, out),
            Statement::If { accept, reject, .. } => {
                calls(accept, out);
                calls(reject, out);
            }
            Statement::Switch { cases, .. } => cases.iter().for_each(|c| calls(&c.body, out)),
            Statement::Loop {
                body, continuing, ..
            } => {
                calls(body, out);
                calls(continuing, out);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameInputs, Macros, Pack, load_post};

    fn post(files: &[(&str, &str)], properties: &str) -> crate::Post {
        let mut all: Vec<(&str, &str)> = files.to_vec();
        all.push(("shaders/shaders.properties", properties));
        let pack =
            Pack::from_zip_bytes("jitter", crate::pack::tests::zip(&all)).expect("the pack opens");
        let mut macros = Macros::standard();
        let (properties, _) = crate::read_properties(&pack, &mut macros);
        let terrain = crate::GbuffersInputs {
            declarations: "layout(location = 0) in vec3 hz_v_pos;".into(),
            body: "    hz_Vertex = vec4(hz_v_pos, 1.0);\n    hz_Color = vec4(1.0);\n".into(),
            ..Default::default()
        };
        let inputs = GameInputs {
            terrain: Some(terrain),
            ..Default::default()
        };
        load_post(&pack, "", &properties, &macros, &inputs)
    }

    const FRAGMENT: &str = "#version 120\nvoid main() { gl_FragData[0] = vec4(1.0); }\n";

    #[test]
    fn a_pack_that_jitters_its_terrain_for_its_taa_is_told_from_one_that_does_not() {
        // SEUS: the frame counter itself, in a function the vertex stage calls.
        let direct = "#version 120\nuniform int frameCounter;\nuniform float viewWidth;\n\
            vec4 jitter(vec4 p) { p.xy += vec2(float(frameCounter % 8) / viewWidth) * p.w; return p; }\n\
            void main() { gl_Position = jitter(ftransform()); }\n";
        // BSL: a custom uniform of it.
        let custom = "#version 120\nuniform float framemod8;\nuniform float viewWidth;\n\
            void main() { gl_Position = ftransform(); gl_Position.x += framemod8 / viewWidth; }\n";
        // Photon: a custom uniform of variables of it.
        let chained = "#version 120\nuniform vec2 taa_offset;\n\
            void main() { gl_Position = ftransform(); gl_Position.xy += taa_offset * gl_Position.w; }\n";
        // Only its fragment stage reads the counter (dithered noise): no jitter.
        let fragment_only = "#version 120\nuniform int frameCounter;\n\
            void main() { gl_FragData[0] = vec4(float(frameCounter % 2)); }\n";
        let still = "#version 120\nvoid main() { gl_Position = ftransform(); }\n";
        let photon = "variable.float.jx = frameCounter % 8\nvariable.float.jy = jx * 0.5\n\
            uniform.vec2.taa_offset = vec2(jx / viewWidth, jy / viewHeight)\n";
        let cases = [
            ("direct", direct, FRAGMENT, "", true),
            (
                "custom",
                custom,
                FRAGMENT,
                "uniform.float.framemod8 = frameCounter % 8\n",
                true,
            ),
            ("chained", chained, FRAGMENT, photon, true),
            ("fragment only", still, fragment_only, "", false),
            (
                "still",
                still,
                FRAGMENT,
                "uniform.float.framemod8 = frameCounter % 8\n",
                false,
            ),
        ];
        for (what, vertex, fragment, properties, jitters) in cases {
            let post = post(
                &[
                    ("shaders/gbuffers_terrain.vsh", vertex),
                    ("shaders/gbuffers_terrain.fsh", fragment),
                ],
                properties,
            );
            assert!(
                post.terrain.is_some(),
                "{what}: terrain loads: {:?}",
                post.notes
            );
            assert_eq!(post.jitters(), jitters, "{what}");
        }
    }
}

//! Majestic Edition: what the game takes out of a `shaders/` pack while it runs, over the pack's
//! defaults and the player's own choices, which stay as they were in the pack's options file.
//!
//! * Its motion blur ([`Cuts::motion_blur`]): the smear along the camera's turn.
//! * Its temporal anti-aliasing ([`Cuts::temporal_aa`]), while an upscaler with one of its own
//!   (NVIDIA DLSS) rebuilds the screen from the pack's smaller picture. A pack's TAA blends that
//!   small picture with its last ones, which DLSS can't undo: it needs each frame as drawn, moved
//!   by a sub-pixel jitter it knows. The pack's FXAA and sharpening go too: they work on pixels
//!   DLSS replaces, and its picture is sharpened at the screen's size.
//!
//! A pack's options are found by the names packs give them. The packs whose TAA has the shape of
//! BSL's (`TAAJitter` moves the vertices, `TemporalAA` or `DoTAA` blends the history: BSL,
//! Complementary, Solas, AstraLex, Rethinking Voxels, Insanity) keep the option on and lose only
//! those two functions ([`cut_functions`]): with the option on, their clouds, fog and shadows
//! take a new noise each frame, which DLSS settles, and with it off a fixed one, which it can't.
use std::collections::BTreeMap;

use crate::PackOption;

/// What the game takes out of the pack that runs (module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cuts {
    pub motion_blur: bool,
    pub temporal_aa: bool,
}

impl Cuts {
    pub fn any(self) -> bool {
        self != Self::default()
    }
}

type Options = BTreeMap<String, PackOption>;
type Values = BTreeMap<String, String>;

/// Options that turn a pack's TAA off, in the order they are looked for: the first the pack has
/// is the one. `TAA_MODE` is Mellow's, and a kind of TAA in the packs that have a `TAA` switch.
const TAA: &[&str] = &[
    "taa",
    "taa_enabled",
    "taaenabled",
    "enable_taa",
    "effect_taa_enabled",
    "temporal_aa",
    "taa_mode",
    "aa_type",
    "anti_aliasing",
    "antialiasing",
];
/// Options of the filters on the finished picture that DLSS and its sharpening replace.
const FILTERS: &[&str] = &[
    "fxaa",
    "fxaa_enabled",
    "fxaa_define",
    "effect_fxaa_enabled",
    "smaa",
    "image_sharpening",
    "imagesharpenenabled",
    "sharpen",
    "sharpen_enabled",
    "sharpen_filter",
    "sharpening_enabled",
    "contrast_adaptative_sharpening",
    "contrast_adaptive_sharpening",
    "effect_taa_sharpen",
    "taa_sharpen",
];

/// The values that carry out `cuts` in a pack with `options`, over what the player `chose`.
/// `bypassed`: its TAA is taken out of its programs instead ([`cut_functions`]).
pub(crate) fn values(options: &Options, chosen: &Values, cuts: Cuts, bypassed: bool) -> Values {
    let mut out = Values::new();
    if cuts.motion_blur {
        motion_blur(options, &mut out);
    }
    if cuts.temporal_aa {
        if bypassed {
            // BSL's second kind of TAA draws the pixels half a pixel aside for its resolve
            // (Rethinking Voxels' `TAA_MODE`, which turns it off, has three values).
            if options
                .get("TAA_MODE")
                .is_some_and(|o| o.values == ["0", "1"])
            {
                out.insert("TAA_MODE".into(), "0".into());
            }
        } else if let Some(option) = TAA.iter().find_map(|name| named(options, name)) {
            out.extend(off(option));
        }
        out.extend((FILTERS.iter().filter_map(|name| named(options, name))).filter_map(off));
    }
    // What is off already stays as it is, whatever the pack spells off as.
    out.retain(|name, value| {
        let now = chosen.get(name).or(options.get(name).map(|o| &o.default));
        now.is_some_and(|now| now != value && !(is_off(now) && is_off(value)))
    });
    out
}

/// The switch of the pack's motion blur, or its strength at none where it has no switch. The
/// names that only tune it (its samples, who it leaves out) change nothing with it off.
fn motion_blur(options: &Options, out: &mut Values) {
    let named = |name: &str| {
        let plain: String = name.to_lowercase().split('_').collect();
        plain.find("motionblur").map(|at| {
            (
                plain[..at].to_owned(),
                plain[at + "motionblur".len()..].to_owned(),
            )
        })
    };
    let mut found = false;
    for option in options.values() {
        let Some((before, after)) = named(&option.name) else {
            continue;
        };
        // `NO_MOTION_BLUR`, were a pack to have it, is the other way round.
        let negated = ["no", "disable"].contains(&before.as_str());
        let master =
            (before.is_empty() || negated || ["enable", "do", "use"].contains(&before.as_str()))
                && ["", "ring", "toggle", "enabled", "effect", "mode", "type"]
                    .contains(&after.as_str());
        if !master {
            continue;
        }
        if negated {
            if option.switch {
                out.insert(option.name.clone(), "true".into());
                found = true;
            }
        } else if let Some((name, value)) = off(option) {
            out.insert(name, value);
            found = true;
        }
    }
    if found {
        return;
    }
    for option in options.values() {
        let strength = named(&option.name).is_some_and(|(_, after)| {
            ["strength", "amount", "scale", "intensity"].contains(&after.as_str())
        });
        if strength && let Some(none) = option.values.iter().find(|v| zero(v)) {
            out.insert(option.name.clone(), none.clone());
        }
    }
}

/// The option called `name`, in any case.
fn named<'a>(options: &'a Options, name: &str) -> Option<&'a PackOption> {
    options.values().find(|o| o.name.eq_ignore_ascii_case(name))
}

/// `option` at the value that is off: a switch's `false`, the number 0, or the lowest one below
/// it where 0 isn't offered (Complementary's `-1`, BSL's).
fn off(option: &PackOption) -> Option<(String, String)> {
    let value = if option.switch {
        "false".to_owned()
    } else {
        let number = |v: &String| v.trim().parse::<f32>().ok();
        let zero = option.values.iter().find(|v| zero(v));
        let below = || {
            let below = option
                .values
                .iter()
                .filter(|v| number(v).is_some_and(|n| n < 0.0));
            below.min_by(|a, b| {
                number(a)
                    .partial_cmp(&number(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        };
        zero.or_else(below)?.clone()
    };
    Some((option.name.clone(), value))
}

fn zero(value: &str) -> bool {
    value.trim().parse::<f32>().is_ok_and(|n| n == 0.0)
}
fn is_off(value: &str) -> bool {
    value == "false" || zero(value)
}

/// A function of a TAA shaped as BSL's: its type and name, its parameters' types, and what it
/// does with the history left out, for the names the pack gave those parameters.
struct Resolve {
    kind: &'static str,
    name: &'static str,
    parameters: &'static [&'static str],
    body: fn(&[&str]) -> String,
}

/// Moves a vertex by this frame's jitter: left where it is, for the upscaler's own
/// (`Post::jitters` is then false).
const JITTER: Resolve = Resolve {
    kind: "vec2",
    name: "TAAJitter",
    parameters: &["vec2", "float"],
    body: |p| format!("return {};", p[0]),
};
/// Blend this frame's colour with the last one's: this frame's alone, still kept as the history
/// the pack reads elsewhere (its reflections).
const HISTORY: [Resolve; 4] = [
    // BSL, Insanity.
    Resolve {
        kind: "vec4",
        name: "TemporalAA",
        parameters: &["inout vec3", "float"],
        body: |p| format!("return vec4({}, {});", p[1], p[0]),
    },
    // Solas.
    Resolve {
        kind: "vec4",
        name: "TemporalAA",
        parameters: &["inout vec3", "float", "float"],
        body: |p| format!("return vec4({}, {});", p[1], p[0]),
    },
    // Complementary, Rethinking Voxels.
    Resolve {
        kind: "void",
        name: "DoTAA",
        parameters: &["inout vec3", "inout vec3", "float"],
        body: |p| format!("{} = {};", p[1], p[0]),
    },
    // AstraLex.
    Resolve {
        kind: "void",
        name: "TAA",
        parameters: &["inout vec3", "inout vec4"],
        body: |p| format!("{} = vec4({}.r, {});", p[1], p[1], p[0]),
    },
];

/// Whether the TAA in `texts` (a pack's sources) can be taken out by [`cut_functions`]: both of
/// its functions are there.
pub(crate) fn bypasses<'a>(texts: impl Iterator<Item = &'a str>) -> bool {
    let (mut jitter, mut history) = (false, false);
    for text in texts {
        jitter |= find(text, &JITTER).is_some();
        history |= HISTORY.iter().any(|f| find(text, f).is_some());
        if jitter && history {
            return true;
        }
    }
    false
}

/// `text` with the pack's two TAA functions doing nothing ([`JITTER`], [`HISTORY`]). Lines keep
/// their place, for the compiler's messages.
pub(crate) fn cut_functions(text: &str) -> String {
    let mut out = text.to_owned();
    for f in std::iter::once(&JITTER).chain(&HISTORY) {
        if let Some((body, parameters)) = find(&out, f) {
            let lines = out[body.clone()].matches('\n').count();
            let new = format!("{{ {} {}}}", (f.body)(&parameters), "\n".repeat(lines));
            out.replace_range(body, &new);
        }
    }
    out
}

/// The body of `f` in `text`, braces included, and the names of its parameters.
fn find<'a>(text: &'a str, f: &Resolve) -> Option<(std::ops::Range<usize>, Vec<&'a str>)> {
    let mut from = 0;
    while let Some(at) = text[from..].find(f.name).map(|at| at + from) {
        from = at + f.name.len();
        let line = text[..at].rfind('\n').map_or(0, |n| n + 1);
        if text[line..at].trim() != f.kind {
            continue;
        }
        let Some(rest) = text[from..].trim_start().strip_prefix('(') else {
            continue;
        };
        let Some((inside, rest)) = rest.split_once(')') else {
            continue;
        };
        let parameters: Option<Vec<&str>> = inside
            .split(',')
            .zip(f.parameters)
            .map(|(p, kind)| {
                let (declared, name) = p.trim().rsplit_once(char::is_whitespace)?;
                let same = declared.split_whitespace().eq(kind.split_whitespace());
                same.then_some(name)
            })
            .collect();
        let counted = inside.split(',').count() == f.parameters.len();
        let Some(parameters) = parameters.filter(|_| counted) else {
            continue;
        };
        if !rest.trim_start().starts_with('{') {
            continue;
        }
        let open = text.len() - rest.trim_start().len();
        let mut depth = 0_i32;
        for (i, c) in text[open..].char_indices() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some((open..open + i + 1, parameters));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pack;
    use crate::pack::tests::zip;

    const BOTH: Cuts = Cuts {
        motion_blur: true,
        temporal_aa: true,
    };

    fn pack(settings: &str, more: &[(&str, &str)]) -> Pack {
        let mut files = vec![("shaders/lib/settings.glsl", settings)];
        files.extend_from_slice(more);
        Pack::from_zip_bytes("cuts", zip(&files)).unwrap()
    }
    fn settings(pack: &Pack) -> String {
        pack.read_text("lib/settings.glsl").unwrap()
    }

    #[test]
    fn motion_blur_goes_off_however_a_pack_spells_it() {
        for (written, off) in [
            ("#define MOTION_BLUR\n", "//#define MOTION_BLUR\n"),
            ("#define motionblurToggle\n", "//#define motionblurToggle\n"),
            (
                "#define MOTION_BLURRING // on\n",
                "//#define MOTION_BLURRING // on\n",
            ),
            (
                "#define MOTION_BLUR_EFFECT 1 //[-1 1]\n",
                "#define MOTION_BLUR_EFFECT -1 //[-1 1]\n",
            ),
            (
                "#define MOTION_BLUR 2 //[0 1 2]\n",
                "#define MOTION_BLUR 0 //[0 1 2]\n",
            ),
            // No switch: its strength at none.
            (
                "#define MOTION_BLUR_STRENGTH 1.0 //[0.0 0.5 1.0]\n",
                "#define MOTION_BLUR_STRENGTH 0.0 //[0.0 0.5 1.0]\n",
            ),
        ] {
            let cut = pack(written, &[]).with_cuts(Cuts {
                temporal_aa: false,
                ..BOTH
            });
            assert_eq!(settings(&cut), off);
            // Untouched without the cut, and what the player chose is taken over with it.
            assert_eq!(
                settings(&pack(written, &[]).with_cuts(Cuts::default())),
                written
            );
        }
        let chosen = BTreeMap::from([("MOTION_BLUR".to_owned(), "true".to_owned())]);
        let on = pack("//#define MOTION_BLUR\n", &[]).with_chosen(chosen);
        assert_eq!(settings(&on), "#define MOTION_BLUR\n");
        assert_eq!(settings(&on.with_cuts(BOTH)), "//#define MOTION_BLUR\n");
        // What only tunes it stays.
        let tuned = "#define MOTION_BLUR\n#define PLAYER_MOTION_BLUR 1 //[0 1]\n#define MOTION_BLUR_SAMPLES 4 //[2 4]\n";
        let cut = settings(&pack(tuned, &[]).with_cuts(BOTH));
        assert_eq!(cut, tuned.replacen("#define", "//#define", 1));
    }

    #[test]
    fn an_upscaler_takes_the_place_of_the_packs_own_taa_and_filters() {
        // Photon's and Nostalgia's switches, MakeUp's and Mellow's numbers.
        for (written, off) in [
            (
                "#define TAA\n#define FXAA\n",
                "//#define TAA\n//#define FXAA\n",
            ),
            ("#define taaEnabled\n", "//#define taaEnabled\n"),
            (
                "#define AA_TYPE 2 // [0 1 2 3]\n",
                "#define AA_TYPE 0 // [0 1 2 3]\n",
            ),
            (
                "#define TAA_MODE 1 // [0 1 4 2 3]\n",
                "#define TAA_MODE 0 // [0 1 4 2 3]\n",
            ),
        ] {
            let cut = pack(written, &[]).with_cuts(Cuts {
                motion_blur: false,
                ..BOTH
            });
            assert_eq!(settings(&cut), off);
            let kept = pack(written, &[]).with_cuts(Cuts {
                temporal_aa: false,
                ..BOTH
            });
            assert_eq!(settings(&kept), written);
        }
    }

    #[test]
    fn a_taa_shaped_as_bsls_loses_its_jitter_and_its_history_and_keeps_its_noise() {
        let jitter = "vec2 TAAJitter(vec2 coord, float w) {\n\tvec2 offset = o[int(framemod8)] * w;\n\treturn coord + offset;\n}\n";
        let taa = "vec3 Blur() { return vec3(0.0); }\n\nvec4 TemporalAA(inout vec3 color, float tempData) {\n\t#ifdef VOXY\n\tif (a) {\n\t} else {\n\t#endif\n\t#ifdef VOXY\n\t}\n\t#endif\n\treturn vec4(0.0);\n}\nvoid after() {}\n";
        let options = "#define TAA\n#define TAA_MODE 1 //[0 1]\n#define SHARPEN 2 //[-1 0 1 2]\n#define FXAA\n";
        let files = [
            ("shaders/lib/util/jitter.glsl", jitter),
            ("shaders/lib/antialiasing/taa.glsl", taa),
        ];
        let cut = pack(options, &files).with_cuts(BOTH);
        assert_eq!(
            settings(&cut),
            "#define TAA\n#define TAA_MODE 0 //[0 1]\n#define SHARPEN 0 //[-1 0 1 2]\n//#define FXAA\n"
        );
        let read = cut.read_text("lib/util/jitter.glsl").unwrap();
        assert!(
            read.starts_with("vec2 TAAJitter(vec2 coord, float w) { return coord; "),
            "{read}"
        );
        assert_eq!(read.lines().count(), jitter.lines().count());
        let read = cut.read_text("lib/antialiasing/taa.glsl").unwrap();
        assert!(
            read.contains("float tempData) { return vec4(tempData, color); "),
            "{read}"
        );
        assert!(read.starts_with("vec3 Blur() { return vec3(0.0); }\n"));
        assert!(read.ends_with("}\nvoid after() {}\n"), "{read}");
        assert_eq!(read.lines().count(), taa.lines().count());
        // Without the cut, as written.
        let kept = pack(options, &files).with_cuts(Cuts {
            temporal_aa: false,
            ..BOTH
        });
        assert_eq!(kept.read_text("lib/util/jitter.glsl").unwrap(), jitter);
    }

    #[test]
    fn the_other_families_functions_are_told_by_their_parameters() {
        for (function, body) in [
            (
                "void DoTAA(inout vec3 color, inout vec3 temp, float z1) { x(); }",
                "{ temp = color; }",
            ),
            (
                "void TAA(inout vec3 color, inout vec4 temp) { x(); }",
                "{ temp = vec4(temp.r, color); }",
            ),
            (
                "vec4 TemporalAA(inout vec3 color, float tempData, float z1) { x(); }",
                "{ return vec4(tempData, color); }",
            ),
        ] {
            let cut = cut_functions(function);
            assert!(cut.ends_with(body), "{cut}");
        }
        // Another pack's function of the same name, a call and a prototype are left alone.
        for other in [
            "void TAA(inout vec3 Color, vec3 CurrentPos, vec2 Prev, bool IsDH) { x(); }",
            "void main() { TAA(color, temp); }",
            "void TAA(inout vec3 color, inout vec4 temp);",
        ] {
            assert_eq!(cut_functions(other), other);
        }
    }
}

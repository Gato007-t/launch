//! Whether a shader pack's terrain draws its depth first (`PackPost`'s depth pre-pass, made by
//! `horizon_shaders::build_depth_prepass`), measured here.
//!
//! A pack lights each terrain pixel in `gbuffers_terrain`: shadows, reflections, colored light. Its
//! `discard` for cutout blocks keeps the GPU from knowing what a face hides until its shader has
//! run, so under trees the same pixel is lit once per leaf behind the one that shows. With the
//! depth drawn first, by a shader that only decides what is cut out, every pixel is lit once: the
//! same picture for one more run over the geometry. That pays under leaves and grass and costs a
//! little over open ground, by how much depends on the pack, the scene and the GPU. So the two
//! take turns for a second, the frames' own GPU time says which is faster, and that one stays
//! until the next look. Apple's GPUs, which it was made for, always draw depth first.

/// How a loaded pack uses its pre-pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Use {
    /// Not made.
    Never,
    /// Every frame.
    Always,
    /// The faster of the two (`PrepassAuto`).
    Measured,
}

impl Use {
    /// What this GPU does; `HORIZON_PACK_PREPASS=0` or `1` says it instead. A software renderer
    /// is left alone: its frames take a hundred times longer than what is measured.
    pub(super) fn of(info: &wgpu::AdapterInfo, features: wgpu::Features) -> Self {
        if !features.contains(wgpu::Features::SHADER_EARLY_DEPTH_TEST) {
            return Self::Never;
        }
        match std::env::var("HORIZON_PACK_PREPASS").ok().as_deref() {
            Some("0") => return Self::Never,
            Some("1") => return Self::Always,
            _ => {}
        }
        if super::tiled_solid_gpu(info) {
            Self::Always
        } else if info.device_type == wgpu::DeviceType::Cpu
            || !features.contains(wgpu::Features::TIMESTAMP_QUERY)
        {
            Self::Never
        } else {
            Self::Measured
        }
    }
}

/// Frames drawn one way before the other takes its turn.
const TURN: u32 = 10;
/// GPU times left out at the start of a turn: those of frames drawn the other way, still on their
/// way back.
const LATE: u32 = 4;
/// The turns of a look, one letter each (`true`: depth first): a view that gets heavier or lighter
/// while it lasts weighs the same on both.
const TURNS: [bool; 8] = [false, true, true, false, false, true, true, false];
/// Depth first is taken up when the frame's GPU time falls under this share of the other's, and
/// kept while it doesn't go over it.
const TAKE_UP: f32 = 0.985;
/// GPU times between a pack's start and its first look, and then between looks: longer each time
/// the answer stays the same. A look draws half its frames the slower way, so where that way
/// costs `CLEAR` of the frame or more the next one is not soon either.
const FIRST_LOOK: u32 = 240;
const NEXT_LOOK: [u32; 4] = [1_800, 3_600, 7_200, 14_400];
const CLEAR: f32 = 0.05;

/// The faster of the two for a pack's terrain, looked at again from time to time.
pub(super) struct PrepassAuto {
    how: Use,
    /// The answer of the last look.
    faster: bool,
    /// GPU times until the next look.
    wait: u32,
    /// Looks in a row with the same answer.
    same: usize,
    /// The turn under way and its GPU times so far, those left out too.
    turn: Option<(usize, u32)>,
    /// Each way's GPU times in this look: `[without, with]`.
    times: [Vec<f32>; 2],
}

impl PrepassAuto {
    pub(super) fn new(how: Use) -> Self {
        Self {
            how,
            faster: false,
            wait: FIRST_LOOK,
            same: 0,
            turn: None,
            times: Default::default(),
        }
    }

    /// Whether the next frame draws its terrain's depth first.
    pub(super) fn on(&self) -> bool {
        match (self.how, self.turn) {
            (Use::Never, _) => false,
            (Use::Always, _) => true,
            (Use::Measured, Some((turn, _))) => TURNS[turn],
            (Use::Measured, None) => self.faster,
        }
    }

    /// A drawn frame's GPU milliseconds. Answers the look's medians, `[without, with]`, when this
    /// one ended it.
    pub(super) fn note_gpu(&mut self, ms: f32) -> Option<[f32; 2]> {
        if self.how != Use::Measured {
            return None;
        }
        let Some((turn, seen)) = &mut self.turn else {
            self.wait = self.wait.saturating_sub(1);
            if self.wait == 0 {
                self.turn = Some((0, 0));
            }
            return None;
        };
        if *seen >= LATE {
            self.times[usize::from(TURNS[*turn])].push(ms);
        }
        *seen += 1;
        if *seen < TURN {
            return None;
        }
        if *turn + 1 < TURNS.len() {
            self.turn = Some((*turn + 1, 0));
            return None;
        }
        self.turn = None;
        let medians = [0, 1].map(|way| median(&mut self.times[way]));
        self.times.iter_mut().for_each(Vec::clear);
        let most = if self.faster { 1.0 } else { TAKE_UP };
        let faster = medians[1] < medians[0] * most;
        let clear = (medians[1] - medians[0]).abs() > CLEAR * medians[0];
        let same = if faster == self.faster {
            self.same + 1
        } else {
            0
        };
        self.same = if clear { same.max(2) } else { same };
        self.faster = faster;
        self.wait = NEXT_LOOK[self.same.min(NEXT_LOOK.len() - 1)];
        Some(medians)
    }
}

fn median(values: &mut [f32]) -> f32 {
    values.sort_by(f32::total_cmp);
    let half = values.len() / 2;
    let Some(&upper) = values.get(half) else {
        return 0.0;
    };
    // The middle two of an even count: the turns mirror each other around them.
    if values.len().is_multiple_of(2) {
        (values[half - 1] + upper) / 2.0
    } else {
        upper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames until a look ends, each `without` or `with` milliseconds by how it drew, its time
    /// back three frames later.
    fn look(auto: &mut PrepassAuto, without: f32, with: f32) -> [f32; 2] {
        let mut late = std::collections::VecDeque::from([without; 3]);
        for _ in 0..100_000 {
            late.push_back(if auto.on() { with } else { without });
            if let Some(medians) = auto.note_gpu(late.pop_front().unwrap()) {
                return medians;
            }
        }
        panic!("no look");
    }

    #[test]
    fn the_faster_way_stays() {
        let mut auto = PrepassAuto::new(Use::Measured);
        assert!(!auto.on());
        // Under trees: the times of frames still on their way back don't blur the two.
        assert_eq!(look(&mut auto, 5.0, 4.2), [5.0, 4.2]);
        assert!(auto.on());
        // Over the sea it costs more than it saves.
        assert_eq!(look(&mut auto, 3.0, 3.1), [3.0, 3.1]);
        assert!(!auto.on());
        // A gain within the measurement's noise is not taken up, nor given up.
        look(&mut auto, 3.0, 2.98);
        assert!(!auto.on());
        look(&mut auto, 3.0, 2.5);
        look(&mut auto, 3.0, 2.98);
        assert!(auto.on());
    }

    #[test]
    fn it_looks_less_often_while_the_answer_stays() {
        let mut auto = PrepassAuto::new(Use::Measured);
        look(&mut auto, 5.0, 4.9);
        let mut waits = vec![auto.wait];
        for _ in 0..4 {
            look(&mut auto, 5.0, 4.9);
            waits.push(auto.wait);
        }
        assert_eq!(waits, [1_800, 3_600, 7_200, 14_400, 14_400]);
        look(&mut auto, 4.9, 5.0);
        assert_eq!(auto.wait, 1_800);
        // A way that costs a lot isn't tried again soon.
        look(&mut auto, 4.0, 5.0);
        assert_eq!(auto.wait, 7_200);
    }

    #[test]
    fn a_view_that_gets_heavier_during_the_look_weighs_the_same_on_both() {
        let mut auto = PrepassAuto::new(Use::Measured);
        let mut ms = 4.0;
        let medians = loop {
            ms += 0.01;
            if let Some(medians) = auto.note_gpu(ms) {
                break medians;
            }
        };
        assert!((medians[0] - medians[1]).abs() < 0.05, "{medians:?}");
        assert!(!auto.on());
    }

    #[test]
    fn a_way_that_is_not_measured_never_changes() {
        for (how, on) in [(Use::Never, false), (Use::Always, true)] {
            let mut auto = PrepassAuto::new(how);
            for _ in 0..5_000 {
                assert_eq!(auto.on(), on);
                assert_eq!(auto.note_gpu(1.0), None);
            }
        }
    }
}

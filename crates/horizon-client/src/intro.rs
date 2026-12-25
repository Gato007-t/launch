//! The boot animation of Majestic Edition: light draws the three ribbons of our M, the M rises to
//! its place, the name comes out under it, a gold line opens below, and "Based on Rust" closes it.
//! It then waits, a light passing along the line and over the M now and then, for as long as the
//! game takes to load: it never holds the menu back.
//!
//! Majestic's own file. Everything is an outline ([`shapes`]) filled on the CPU with smooth edges, so
//! it moves by fractions of a pixel and is sharp at any size, and the window can show it before there
//! is a renderer. On Windows a thread of its own paints it from the window's first moment until the
//! title is on the screen ([`cover`]), whatever the game is busy with meanwhile.

mod shapes;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Instant;

/// A line of text as outlines, in thousandths of an em with y down from the capitals' top.
pub struct Line {
    /// The capitals' height.
    pub cap: f32,
    pub letters: &'static [Letter],
}

pub struct Letter {
    pub advance: f32,
    pub outline: &'static [&'static [[f32; 2]]],
}

/// What everything is painted over, and what the title comes out of.
pub const BACKDROP: u32 = 0x0B_0713;
const GLOW: [f32; 3] = [58.0, 14.0, 128.0];
const GOLD: [f32; 3] = [255.0, 192.0, 46.0];
const LILAC: [f32; 3] = [190.0, 170.0, 232.0];

/// The logo as our icon has it, in its units (256 to a side).
const LEFT: &[[f32; 2]] = &[
    [16.0, 55.6],
    [157.0, 139.2],
    [127.5, 158.9],
    [49.2, 107.5],
    [49.2, 168.0],
    [16.0, 193.4],
];
const RIGHT: &[[f32; 2]] = &[
    [240.0, 55.6],
    [240.0, 193.4],
    [206.4, 168.0],
    [206.4, 107.5],
    [160.3, 137.1],
    [131.0, 119.0],
];
const CHEVRON: &[[f32; 2]] = &[
    [65.0, 135.2],
    [127.5, 176.6],
    [190.2, 135.2],
    [190.2, 159.3],
    [127.5, 199.9],
    [65.0, 159.3],
];
/// The logo's box in those units.
const LOGO: [f32; 4] = [16.0, 55.6, 240.0, 199.9];

/// How long the animation lasts: the menu waits for it, while the game goes on loading behind.
pub const LENGTH: f32 = 1.6;
/// When everything is in its place: a game that is ready by then takes over at once.
pub const SETTLED: f32 = 1.35;
/// How long it takes to go, and the title to come out of the dark it leaves.
pub const LEAVE: f32 = 0.16;
pub const VEIL: f32 = 0.28;

/// When its first frame was painted: the animation's clock.
static START: OnceLock<Instant> = OnceLock::new();
static LEAVING: OnceLock<Instant> = OnceLock::new();
/// The title's last frame under the veil, and the seconds of it gone by then.
static TITLE: Mutex<Option<(Instant, f32)>> = Mutex::new(None);
/// A thread paints the animation on the window ([`cover`]).
static COVERS: AtomicBool = AtomicBool::new(false);

/// Seconds since the first frame, which the first call is; whether it was.
pub fn begin() -> (f32, bool) {
    let mut first = false;
    let start = START.get_or_init(|| {
        first = true;
        Instant::now()
    });
    (start.elapsed().as_secs_f32(), first)
}

fn since(at: &OnceLock<Instant>) -> Option<f32> {
    Some(at.get()?.elapsed().as_secs_f32())
}

/// How long ago the first frame was painted, in seconds.
pub fn seen() -> Option<f32> {
    since(&START)
}

/// Whether the menu may take over: the animation, first seen `seen` seconds ago, has said
/// everything; or nobody has seen a frame of it in the second the menu has `waited` (a minimized
/// window).
pub fn over(seen: Option<f32>, waited: f32, ready: bool) -> bool {
    let length = if ready { SETTLED } else { LENGTH };
    seen.map_or(waited >= 1.0, |t| t >= length)
}

/// The animation goes, for the menu to take its place.
pub fn leave() {
    LEAVING.get_or_init(Instant::now);
}

/// How long ago it began to go.
pub fn leaving() -> Option<f32> {
    since(&LEAVING)
}

/// Whether nothing of it is left on the screen but [`BACKDROP`].
pub fn gone() -> bool {
    leaving().is_some_and(|t| t >= LEAVE)
}

/// How much of the title [`BACKDROP`] covers in the frame being drawn, 1 to 0, from its first frame
/// on. Nothing when no animation went before it.
pub fn lift_veil() -> f32 {
    if LEAVING.get().is_none() {
        return 0.0;
    }
    let mut title = TITLE.lock().unwrap_or_else(PoisonError::into_inner);
    let gone = title.map_or(0.0, |(last, gone)| {
        lifted(gone, last.elapsed().as_secs_f32())
    });
    *title = Some((Instant::now(), gone));
    1.0 - smooth(0.0, VEIL, gone)
}

/// The veil's seconds after a frame `since` the last: one that took long, as the first does while
/// its pipelines are built, doesn't take the whole veil along.
fn lifted(gone: f32, since: f32) -> f32 {
    (gone + since.min(0.1)).min(VEIL)
}

/// Whether the title's last frame was still under the veil.
pub fn veiled() -> bool {
    let title = TITLE.lock().unwrap_or_else(PoisonError::into_inner);
    LEAVING.get().is_some() && title.is_none_or(|(_, gone)| gone < VEIL)
}

/// A thread paints the animation on the window from now on: nothing else is to be shown there until
/// it is [`gone`], and [`uncover`] says the window shows the title.
pub fn cover() {
    COVERS.store(true, Ordering::Relaxed);
}

pub fn covers() -> bool {
    COVERS.load(Ordering::Relaxed)
}

pub fn uncover() {
    COVERS.store(false, Ordering::Relaxed);
}

/// 0 before `a`, 1 after `b`, eased in between.
fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// As [`smooth`], fast at first and slow to settle.
fn settle(a: f32, b: f32, t: f32) -> f32 {
    let x = 1.0 - ((t - a) / (b - a)).clamp(0.0, 1.0);
    1.0 - x * x * x
}

/// Which part of the window a frame repaints: `size` pixels from `at`, `0x00RRGGBB`, top row first.
pub struct Picture<'a> {
    pub at: [u32; 2],
    pub size: [u32; 2],
    pub pixels: &'a [u32],
}

/// Where everything goes on a window.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Layout {
    /// Physical pixels in one of the logo's units.
    unit: f32,
    center: f32,
    /// The logo's top in its place, and at first: alone in the middle.
    logo: f32,
    logo_alone: f32,
    /// The capitals' top and height of the name and of the line under it.
    word: [f32; 2],
    tagline: [f32; 2],
    line: f32,
    /// What the animation ever paints: x0, y0, x1, y1.
    area: [u32; 4],
}

/// Between two letters, in ems.
const WORD_TRACKING: f32 = 0.17;
const TAGLINE_TRACKING: f32 = 0.10;

impl Layout {
    fn of([w, h]: [u32; 2]) -> Self {
        let (w, h) = (w as f32, h as f32);
        let wide = (w * 0.25).min(h * 0.44).max(96.0).min(w);
        let unit = wide / (LOGO[2] - LOGO[0]);
        let tall = (LOGO[3] - LOGO[1]) * unit;
        // The name as wide as the logo.
        let word = wide / width(&shapes::WORD, WORD_TRACKING) * shapes::WORD.cap;
        let tag = (word * 0.36).max(8.0);
        let gaps = [wide * 0.12, wide * 0.085, wide * 0.075];
        let all = tall + word + tag + gaps.iter().sum::<f32>();
        let logo = ((h - all) / 2.0).max(0.0);
        let word_top = logo + tall + gaps[0];
        let line = (word_top + word + gaps[1]).round();
        let center = w / 2.0;
        // The glow round the logo reaches the farthest.
        let (gx, gy) = (wide * GLOW_REACH[0], wide * GLOW_REACH[1]);
        let middle = logo + tall / 2.0;
        let bottom = (middle + gy).max(line + gaps[2] + tag * 1.6 + 2.0);
        Self {
            unit,
            center,
            logo,
            logo_alone: (h - tall) / 2.0,
            word: [word_top, word],
            tagline: [line + gaps[2], tag],
            line,
            area: [
                (center - gx).floor().max(0.0) as u32,
                (middle - gy).floor().max(0.0) as u32,
                (center + gx).ceil().min(w) as u32,
                bottom.ceil().min(h) as u32,
            ],
        }
    }
}

/// The glow's reach, in widths of the logo.
const GLOW_REACH: [f32; 2] = [1.2, 0.9];

/// `line`'s width in thousandths of an em, letters `tracking` ems apart.
fn width(line: &Line, tracking: f32) -> f32 {
    let between = (line.letters.len() as f32 - 1.0) * tracking * 1000.0;
    line.letters.iter().map(|l| l.advance).sum::<f32>() + between
}

/// Paints the animation, frame after frame, on the CPU.
#[derive(Default)]
pub struct Painter {
    size: [u32; 2],
    layout: Option<Layout>,
    /// The backdrop with the whole glow, over the layout's area.
    glow: Vec<u32>,
    pixels: Vec<u32>,
    cover: Coverage,
}

impl Painter {
    /// The animation `t` seconds in, `leaving` seconds after it began to go, on a window of `size`
    /// physical pixels: the whole window at first and when its size changes, then what moves. No
    /// `glow` where every pixel painted costs a rectangle ([`runs`]).
    pub fn frame(
        &mut self,
        size: [u32; 2],
        t: f32,
        leaving: Option<f32>,
        glow: bool,
    ) -> Picture<'_> {
        let anew = self.layout.is_none() || self.size != size;
        if anew {
            let layout = Layout::of(size);
            self.size = size;
            self.layout = Some(layout);
            self.glow.clear();
            if glow {
                paint_glow(&layout, &mut self.glow);
            }
        }
        let layout = self.layout.expect("just made");
        let [x0, y0, x1, y1] = layout.area;
        let (at, [w, h]) = if anew {
            ([0, 0], size)
        } else {
            ([x0, y0], [x1 - x0, y1 - y0])
        };
        self.pixels.clear();
        self.pixels.resize(w as usize * h as usize, BACKDROP);
        let stays = 1.0 - leaving.map_or(0.0, |l| smooth(0.0, LEAVE, l));
        if glow {
            let shown = (smooth(0.05, 0.9, t) * stays * 256.0) as u32;
            let across = (x1 - x0) as usize;
            for (row, lit) in (y0 - at[1]..).zip(self.glow.chunks_exact(across.max(1))) {
                let from = row as usize * w as usize + (x0 - at[0]) as usize;
                let row = &mut self.pixels[from..][..across];
                if shown == 256 {
                    row.copy_from_slice(lit);
                    continue;
                }
                for (pixel, &lit) in row.iter_mut().zip(lit) {
                    *pixel = toward(BACKDROP, lit, shown);
                }
            }
        }
        if stays > 0.0 {
            let mut canvas = Canvas {
                pixels: &mut self.pixels,
                size: [w as usize, h as usize],
                origin: at.map(|v| v as f32),
                cover: &mut self.cover,
                stays,
            };
            paint(&mut canvas, &layout, t);
        }
        Picture {
            at,
            size: [w, h],
            pixels: &self.pixels,
        }
    }
}

/// `a` moved toward `b` by `k` in 256.
fn toward(a: u32, b: u32, k: u32) -> u32 {
    // Red and blue at once, then green: each has eight bits to spare above it, and a half rounds.
    let part = |mask: u32| {
        let half = mask & 0x80_8080;
        (((a & mask) * (256 - k) + (b & mask) * k + half) >> 8) & mask
    };
    part(0xFF_00FF) | part(0x00_FF00)
}

/// A soft violet light behind the logo, dithered: on so dark a backdrop its steps would show as
/// rings.
fn paint_glow(layout: &Layout, out: &mut Vec<u32>) {
    const TILE: usize = 64;
    let [x0, y0, x1, y1] = layout.area;
    let wide = (LOGO[2] - LOGO[0]) * layout.unit;
    let middle = layout.logo + (LOGO[3] - LOGO[1]) * layout.unit / 2.0;
    let base = rgb(BACKDROP);
    // Interleaved gradient noise: no two neighbours round the same way.
    let noise: Vec<f32> = (0..TILE * TILE)
        .map(|i| {
            let (x, y) = ((i % TILE) as f32, (i / TILE) as f32);
            (52.982_918 * (0.067_110_56 * x + 0.005_837_15 * y).fract()).fract()
        })
        .collect();
    out.reserve((x1 - x0) as usize * (y1 - y0) as usize);
    for y in y0..y1 {
        let dy = (y as f32 + 0.5 - middle) / (wide * GLOW_REACH[1]);
        let noise = &noise[y as usize % TILE * TILE..][..TILE];
        out.extend((x0..x1).map(|x| {
            let dx = (x as f32 + 0.5 - layout.center) / (wide * GLOW_REACH[0]);
            let far = (1.0 - dx * dx - dy * dy).max(0.0);
            let light = far * far * far * 0.62;
            let noise = noise[x as usize % TILE];
            // Between two colours: nothing to clamp.
            (0..3).fold(0, |c, i| {
                c << 8 | (base[i] + (GLOW[i] - base[i]) * light + noise) as u32
            })
        }));
    }
}

fn rgb(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| ((c >> s) & 0xFF) as f32)
}

fn pack(c: [f32; 3]) -> u32 {
    c.iter()
        .fold(0, |p, v| p << 8 | (v + 0.5).clamp(0.0, 255.0) as u32)
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// The light that passes over the M and the name, from left to right: how much of it falls `along`
/// (in the logo's units from its left) at `t`.
fn passing(t: f32, along: f32) -> f32 {
    // Once as the last ribbon closes, then again every so often while the game loads.
    const FIRST: f32 = 0.80;
    const AGAIN: f32 = 2.6;
    const TAKES: f32 = 0.62;
    if t < FIRST {
        return 0.0;
    }
    let at = ((t - FIRST) % AGAIN) / TAKES;
    if at >= 1.0 {
        return 0.0;
    }
    let near = 1.0 - (along - (-60.0 + 400.0 * at)).abs() / 34.0;
    near.max(0.0).powi(2)
}

/// Where along its ribbon a point of the left strand is, from the foot up and then down to the tip:
/// the corner turns round its inside, so the light's front does too.
fn along_strand([x, y]: [f32; 2]) -> f32 {
    const CORNER: [f32; 2] = [49.2, 107.5];
    const DOWN: [f32; 2] = [0.860_3, 0.509_8];
    const LEG: f32 = 193.4 - CORNER[1];
    const TURN: f32 = 2.106;
    const ROUND: f32 = 36.0;
    let (dx, dy) = (x - CORNER[0], y - CORNER[1]);
    if dy >= 0.0 && dx <= 0.0 {
        return LEG - dy;
    }
    let turned = std::f32::consts::PI - (-dy).atan2(dx);
    if turned < TURN {
        return LEG + turned * ROUND;
    }
    LEG + TURN * ROUND + dx * DOWN[0] + dy * DOWN[1]
}

fn paint(canvas: &mut Canvas<'_>, l: &Layout, t: f32) {
    const WHITE: [f32; 3] = [255.0; 3];
    let logo_top = l.logo_alone + (l.logo - l.logo_alone) * smooth(0.42, 0.98, t);
    let left = l.center - (LOGO[0] + LOGO[2]) / 2.0 * l.unit;
    let top = logo_top - LOGO[1] * l.unit;
    let (unit, to_logo) = (l.unit, move |x: f32, y: f32| {
        [(x - left) / l.unit, (y - top) / l.unit]
    });
    type Along = fn([f32; 2]) -> f32;
    // Each ribbon: its outline, its colours from one end to the other across the icon, where along it
    // a point is, how long it is, and when the light draws it.
    let ribbons: [(&[[f32; 2]], [[f32; 3]; 2], Along, f32, [f32; 2]); 3] = [
        (
            CHEVRON,
            [[100.0, 4.0, 216.0], [82.0, 2.0, 180.0]],
            |[x, _]| (x - 127.5).abs(),
            63.0,
            [0.46, 0.92],
        ),
        (
            RIGHT,
            [[104.0, 6.0, 222.0], [92.0, 2.0, 202.0]],
            |[x, y]| along_strand([256.0 - x, y]),
            234.0,
            [0.10, 0.78],
        ),
        (
            LEFT,
            [[176.0, 44.0, 253.0], [140.0, 10.0, 249.0]],
            along_strand,
            272.0,
            [0.0, 0.70],
        ),
    ];
    for (outline, colors, along, length, [from, to]) in ribbons {
        let drawn = smooth(from, to, t);
        if drawn <= 0.0 {
            continue;
        }
        // The front is a soft edge with the light's heat behind it.
        const SOFT: f32 = 5.0;
        const HEAT: f32 = 46.0;
        let front = drawn * (length + SOFT + HEAT);
        let whole = front >= length + SOFT + HEAT;
        let place = outline
            .iter()
            .map(|[x, y]| [left + x * unit, top + y * unit]);
        canvas.fill([place], |x, y| {
            let p = to_logo(x, y);
            let across = ((p[0] - LOGO[0]) / (LOGO[2] - LOGO[0])).clamp(0.0, 1.0);
            let color = mix(colors[0], colors[1], (across * 1.6).min(1.0));
            let lit = passing(t, p[0] - LOGO[0] + (p[1] - LOGO[1]) * 0.4) * 0.6;
            if whole {
                return (mix(color, WHITE, lit), 1.0);
            }
            let behind = front - along(p);
            let heat = (1.0 - (behind - SOFT) / HEAT).clamp(0.0, 1.0);
            (
                mix(color, WHITE, (heat * heat * 0.9).max(lit)),
                (behind / SOFT).clamp(0.0, 1.0),
            )
        });
    }

    // The name, a letter after another, each rising a little as it comes.
    let em = l.word[1] / shapes::WORD.cap;
    let mut x = l.center - width(&shapes::WORD, WORD_TRACKING) * em / 2.0;
    for (i, letter) in shapes::WORD.letters.iter().enumerate() {
        let from = 0.66 + i as f32 * 0.032;
        let comes = settle(from, from + 0.38, t);
        if comes > 0.0 {
            let top = l.word[0] + l.word[1] * 0.42 * (1.0 - comes);
            canvas.letter(letter, [x, top], em, |x, y| {
                let down = ((y - top) / l.word[1]).clamp(0.0, 1.0);
                let lit = passing(t, (x - l.center) / unit + 112.0 + 40.0);
                (
                    mix(mix(WHITE, [214.0, 196.0, 255.0], down), WHITE, lit),
                    comes,
                )
            });
        }
        x += (letter.advance + WORD_TRACKING * 1000.0) * em;
    }

    // The line opens from its middle and fades toward its ends; then a light goes along it.
    let opens = settle(0.72, 1.20, t);
    if opens > 0.0 {
        let half = (LOGO[2] - LOGO[0]) * unit * 0.5 * opens;
        let thick = (unit * 1.3).round().max(1.0);
        let light = (t - 1.2).max(0.0) % 1.5 / 1.1;
        canvas.fill(
            [[
                [l.center - half, l.line],
                [l.center + half, l.line],
                [l.center + half, l.line + thick],
                [l.center - half, l.line + thick],
            ]
            .into_iter()],
            |x, _| {
                let far = (x - l.center) / half;
                let ends = (1.0 - far * far).max(0.0);
                let near = if t > 1.2 && light < 1.0 {
                    (1.0 - (far - (light * 2.6 - 1.3)).abs() / 0.34).max(0.0)
                } else {
                    0.0
                };
                (mix(GOLD, WHITE, near * 0.85), ends * (0.62 + 0.38 * near))
            },
        );
    }

    let says = smooth(0.95, 1.30, t);
    if says > 0.0 {
        let em = l.tagline[1] / shapes::TAGLINE.cap;
        let mut x = l.center - width(&shapes::TAGLINE, TAGLINE_TRACKING) * em / 2.0;
        for letter in shapes::TAGLINE.letters {
            canvas.letter(letter, [x, l.tagline[0]], em, |_, _| (LILAC, says * 0.92));
            x += (letter.advance + TAGLINE_TRACKING * 1000.0) * em;
        }
    }
}

/// A picture being painted: `size` pixels whose first one is at `origin` on the window.
struct Canvas<'a> {
    pixels: &'a mut [u32],
    size: [usize; 2],
    origin: [f32; 2],
    cover: &'a mut Coverage,
    /// The opacity of everything (it is leaving).
    stays: f32,
}

impl Canvas<'_> {
    fn letter(
        &mut self,
        letter: &Letter,
        [x, y]: [f32; 2],
        em: f32,
        shade: impl Fn(f32, f32) -> ([f32; 3], f32),
    ) {
        let place = move |p: &[f32; 2]| [x + p[0] * em, y + p[1] * em];
        self.fill(letter.outline.iter().map(|c| c.iter().map(place)), shade);
    }

    /// Fills the shape inside `outline`, closed contours on the window, with the colour and opacity
    /// `shade` gives each pixel's centre.
    fn fill<C: Iterator<Item = [f32; 2]> + Clone>(
        &mut self,
        outline: impl IntoIterator<Item = C, IntoIter: Clone>,
        shade: impl Fn(f32, f32) -> ([f32; 3], f32),
    ) {
        let [ox, oy] = self.origin;
        let outline = outline.into_iter();
        let Some([bx, by]) = self.cover.trace(outline, [ox, oy]) else {
            return;
        };
        let across = self.cover.size[0];
        for (row, y) in self.cover.sums.chunks_exact(across).zip(by..) {
            let Ok(line) = usize::try_from(y) else {
                continue;
            };
            if line >= self.size[1] {
                break;
            }
            let mut sum = 0.0;
            for (part, x) in row.iter().zip(bx..) {
                sum += part;
                let covered = sum.abs().min(1.0);
                if covered < 0.002 || x < 0 || x as usize >= self.size[0] {
                    continue;
                }
                let (color, alpha) = shade(x as f32 + 0.5 + ox, y as f32 + 0.5 + oy);
                let alpha = covered * alpha * self.stays;
                if alpha > 0.0 {
                    let under = &mut self.pixels[line * self.size[0] + x as usize];
                    *under = pack(mix(rgb(*under), color, alpha));
                }
            }
        }
    }
}

/// How much of each pixel a shape covers: every edge adds its area to the row it crosses, and the
/// running sum along the row is the coverage.
#[derive(Default)]
struct Coverage {
    sums: Vec<f32>,
    size: [usize; 2],
}

impl Coverage {
    /// Traces `outline` less `origin`; the first pixel's place, `None` for an empty shape.
    fn trace<C: Iterator<Item = [f32; 2]> + Clone>(
        &mut self,
        outline: impl Iterator<Item = C> + Clone,
        origin: [f32; 2],
    ) -> Option<[i32; 2]> {
        let mut low = [f32::MAX; 2];
        let mut high = [f32::MIN; 2];
        for p in outline.clone().flatten() {
            for i in 0..2 {
                low[i] = low[i].min(p[i] - origin[i]);
                high[i] = high[i].max(p[i] - origin[i]);
            }
        }
        if low[0] > high[0] {
            return None;
        }
        let first = low.map(|v| v.floor());
        // Two more columns: an edge's area goes to its pixel and the next.
        self.size = [
            (high[0] - first[0]).ceil() as usize + 2,
            (high[1] - first[1]).ceil() as usize + 1,
        ];
        self.sums.clear();
        self.sums.resize(self.size[0] * self.size[1], 0.0);
        let place = |p: [f32; 2]| [p[0] - origin[0] - first[0], p[1] - origin[1] - first[1]];
        for contour in outline {
            let mut points = contour.map(place);
            let Some(start) = points.next() else {
                continue;
            };
            let mut from = start;
            for to in points.chain([start]) {
                self.edge(from, to);
                from = to;
            }
        }
        Some(first.map(|v| v as i32))
    }

    fn edge(&mut self, a: [f32; 2], b: [f32; 2]) {
        if a[1] == b[1] {
            return;
        }
        let (way, a, b) = if a[1] < b[1] {
            (1.0, a, b)
        } else {
            (-1.0, b, a)
        };
        let slope = (b[0] - a[0]) / (b[1] - a[1]);
        let mut x = a[0];
        for y in a[1] as usize..self.size[1].min(b[1].ceil() as usize) {
            let row = &mut self.sums[y * self.size[0]..][..self.size[0]];
            let tall = (y as f32 + 1.0).min(b[1]) - (y as f32).max(a[1]);
            let next = (x + slope * tall).max(0.0);
            let area = tall * way;
            let (x0, x1) = if x < next { (x, next) } else { (next, x) };
            let (first, last) = (x0.floor(), x1.ceil());
            let i = first as usize;
            if last <= first + 1.0 {
                // Within one pixel.
                let right = 0.5 * (x0 + x1) - first;
                row[i] += area * (1.0 - right);
                row[i + 1] += area * right;
            } else {
                // Across several: how much of its height it has done by each pixel's far side.
                let per = 1.0 / (x1 - x0);
                let mut before = 0.0;
                let mut inside = 0.0;
                for (k, cell) in row[i..=last as usize].iter_mut().enumerate() {
                    let far = (first + k as f32 + 1.0).min(x1);
                    let near = (first + k as f32).max(x0);
                    let done = ((far - near) * per).max(0.0);
                    // The part of this pixel to the right of the edge, over the heights it crosses.
                    let covered = before + done * (first + k as f32 + 1.0 - 0.5 * (near + far));
                    *cell += area * (covered - inside);
                    inside = covered;
                    before += done;
                }
            }
            x = next;
        }
    }
}

/// `picture`'s pixels that aren't the backdrop, as runs of nearly one colour: x0, y, x1 and the
/// colour, for a renderer that draws rectangles.
pub fn runs(picture: &Picture<'_>, mut run: impl FnMut(u32, u32, u32, u32)) {
    let close = |a: u32, b: u32| rgb(a).iter().zip(rgb(b)).all(|(a, b)| (a - b).abs() < 5.0);
    for (row, y) in picture
        .pixels
        .chunks_exact(picture.size[0].max(1) as usize)
        .zip(picture.at[1]..)
    {
        let mut from: Option<(u32, u32)> = None;
        for (&color, x) in row.iter().chain([&BACKDROP]).zip(picture.at[0]..) {
            if from.is_some_and(|(_, c)| color != BACKDROP && close(c, color)) {
                continue;
            }
            if let Some((start, c)) = from.take() {
                run(start, y, x, c);
            }
            if color != BACKDROP {
                from = Some((x, color));
            }
        }
    }
}

#[cfg(test)]
mod tests;

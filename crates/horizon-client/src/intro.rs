//! The boot animation of Majestic Edition: the M of our logo falls block by block and builds
//! itself, a gold line opens under it, the name comes out of the line, and "Based on Rust" closes
//! it. It then waits, the light passing over the M now and then, for as long as the game takes to
//! load: it never holds the menu back.
//!
//! Majestic's own file. Everything is a rectangle on whole physical pixels ([`draw`] gives them to
//! `fill`), so the loading window can paint it on the CPU before there is a renderer
//! (`ui_theme::BootPainter`).

/// The logo, block by block: `A` the bright strand, `B` the deep one and the chevron.
const LOGO: [&str; 13] = [
    "A...................B",
    "AAA...............BBB",
    "AAAAA...........BBBBB",
    "AAAAAA.........BBBBBB",
    "AAAAAAAA.....BBBBBBBB",
    "AAA..AAAAA.BBBBB..BBB",
    "AAA...AAAAAABBB...BBB",
    "AAA.....AAAAA.....BBB",
    "AAA..BB..AAA..BB..BBB",
    "AAA..BBB.....BBB..BBB",
    "AAA....BBB.BBB....BBB",
    "A.......BBBBB.......B",
    "..........B..........",
];
const COLUMNS: f32 = 21.0;
const ROWS: f32 = 13.0;

/// "MAJESTIC", five rows high.
const LETTERS: [[&str; 5]; 8] = [
    ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
    [".###.", "#...#", "#####", "#...#", "#...#"],
    ["..###", "....#", "....#", "#...#", ".###."],
    ["#####", "#....", "####.", "#....", "#####"],
    [".####", "#....", ".###.", "....#", "####."],
    ["#####", "..#..", "..#..", "..#..", "..#.."],
    ["###", ".#.", ".#.", ".#.", "###"],
    [".####", "#....", "#....", "#....", ".####"],
];
/// Columns between two letters.
const GAP: f32 = 1.0;

const GOLD: u32 = 0xFFC02E;
const LILAC: u32 = 0xC9B6F2;
pub const TAGLINE: &str = "Based on Rust";

/// How long the animation lasts: the menu waits for it, while the game goes on loading behind.
pub const LENGTH: f32 = 1.7;

/// When everything is in its place. A game that is `ready` by then takes over at once: its last
/// step holds the window for a moment, and the finished logo covers it.
pub const SETTLED: f32 = 1.45;

/// Whether the menu may take over: the animation, first seen `seen` seconds ago, has said
/// everything; or nobody has seen a frame of it in the second the menu has `waited` (a minimized
/// window).
pub fn over(seen: Option<f32>, waited: f32, ready: bool) -> bool {
    let length = if ready { SETTLED } else { LENGTH };
    seen.map_or(waited >= 1.0, |t| t >= length)
}

/// Where the tagline goes, in physical pixels: the middle of its line, its top, its height, and its
/// opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tagline {
    pub center: f32,
    pub top: f32,
    pub size: f32,
    pub opacity: f32,
    pub color: u32,
}

/// 0 before `a`, 1 after `b`, eased in between.
fn smooth(a: f32, b: f32, t: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A repeatable pseudo-random value in `0..1` for `seed` and `salt`.
fn noise(seed: u32, salt: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFF_FFFF) as f32 / 16_777_216.0
}

/// `a` blended toward `b` by `k` (RGB).
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let k = k.clamp(0.0, 1.0);
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round() as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// How high above its place a block still is, in blocks, `t` seconds after it was let go: it falls,
/// and settles with one short bounce.
fn height(t: f32) -> f32 {
    const FALL: f32 = 0.26;
    const BOUNCE: f32 = 0.14;
    if t < FALL {
        let k = t / FALL;
        return 7.0 * (1.0 - k * k);
    }
    let k = ((t - FALL) / BOUNCE).min(1.0);
    0.35 * 4.0 * k * (1.0 - k)
}

/// When each block of the logo is let go: from the bottom row up, the middle first.
fn let_go(column: usize, row: usize) -> f32 {
    (ROWS as usize - 1 - row) as f32 * 0.034 + (column as f32 - 10.0).abs() * 0.011
}

/// The animation `t` seconds in, on a window of `width` × `height` physical pixels: rectangles
/// (`x0, y0, x1, y1`, colour, opacity) in the order they are painted, over black.
pub fn draw(
    t: f32,
    width: f32,
    height_px: f32,
    fill: &mut impl FnMut([f32; 4], u32, f32),
) -> Tagline {
    let side = (width * 0.30 / COLUMNS)
        .min(height_px * 0.34 / ROWS)
        .floor()
        .max(4.0);
    let letter = (side * 0.62).floor().max(2.0);
    let columns: f32 =
        LETTERS.iter().map(|l| l[0].len() as f32).sum::<f32>() + GAP * (LETTERS.len() as f32 - 1.0);
    let tag = (side * 1.15).round().max(12.0);
    let (line_gap, word_gap, tag_gap) = (side * 1.6, side * 1.5, side * 1.5);
    let block = ROWS * side + line_gap + word_gap + 5.0 * letter + tag_gap + tag;
    let top = ((height_px - block) / 2.0).floor().max(0.0);
    let left = ((width - COLUMNS * side) / 2.0).floor();
    let center = width / 2.0;

    // A few loose blocks floating at the sides, as in the launcher's scenes.
    let floating = smooth(0.2, 1.2, t);
    for i in 0..14u32 {
        let hand = if i % 2 == 0 { -1.0 } else { 1.0 };
        let far = COLUMNS * side * (0.62 + 0.75 * noise(i, 1));
        let x = center + hand * far;
        let sway = (t * (0.35 + 0.3 * noise(i, 2)) + noise(i, 3) * 6.3).sin();
        let y = top + ROWS * side * (1.55 * noise(i, 4) - 0.15) + sway * side * 0.7;
        let s = (side * (0.45 + 0.75 * noise(i, 5))).round();
        let near = 0.16 + 0.30 * noise(i, 6);
        cube(
            fill,
            x,
            y,
            s,
            mix(0x3A0A86, 0x7A1BE0, noise(i, 7)),
            0.0,
            near * floating,
        );
    }

    // The logo.
    // The light crosses it from corner to corner, first as the name comes out.
    let light = (t - 1.05).rem_euclid(2.6) / 0.75 * (COLUMNS + ROWS + 8.0) - 4.0;
    for (row, cells) in LOGO.iter().enumerate().rev() {
        for (column, kind) in cells.bytes().enumerate() {
            let since = t - let_go(column, row);
            if kind == b'.' || since < 0.0 {
                continue;
            }
            let up = height(since);
            let x = left + column as f32 * side;
            let y = top + ((row as f32 - up) * side).round();
            let base = if kind == b'A' {
                mix(0xB036FF, 0x8A0AF6, column as f32 / 12.0)
            } else {
                mix(0x6C0BE2, 0x5203B6, row as f32 / 12.0)
            };
            // Hot as it falls, violet once it is in its place.
            let mut lit = 0.75 * (1.0 - smooth(0.26, 0.62, since));
            if t > 1.05 {
                let away = (column as f32 + row as f32 - light).abs();
                lit = lit.max(0.55 * (1.0 - away / 3.0).max(0.0));
            }
            cube(fill, x, y, side, base, lit, smooth(0.0, 0.10, since));
        }
    }
    // Dust where the last row of blocks hits.
    let hit = t - 0.30;
    if (0.0..0.5).contains(&hit) {
        for i in 0..16u32 {
            let hand = if i % 2 == 0 { -1.0 } else { 1.0 };
            let k = hit / 0.5;
            let x = center + hand * side * (1.0 + (3.0 + 6.0 * noise(i, 11)) * k * (2.0 - k));
            let y = top + ROWS * side - side * (0.2 + 1.8 * noise(i, 12)) * 4.0 * k * (1.0 - k);
            let s = (side * (0.12 + 0.16 * noise(i, 13))).round().max(1.0);
            let (x, y) = (x.round(), y.round());
            fill([x, y, x + s, y + s], LILAC, 0.8 * (1.0 - k));
        }
    }

    // The gold line, and a brighter stretch that runs along it while the game loads.
    let line_y = (top + ROWS * side + line_gap).round();
    let thick = (side * 0.16).round().max(2.0);
    let full = columns * letter / 2.0;
    let open = smooth(0.62, 0.98, t) * full;
    if open >= 1.0 {
        let bar = |from: f32, to: f32| {
            [
                (center + from).round(),
                line_y,
                (center + to).round(),
                line_y + thick,
            ]
        };
        let settled = smooth(1.5, 2.1, t);
        fill(bar(-open, open), mix(GOLD, 0x8A5A12, 0.75 * settled), 1.0);
        if settled > 0.0 {
            let run = full * 0.22;
            let at = ((t * 0.55).fract() * 2.0 - 1.0) * (full + run);
            let (from, to) = ((at - run).max(-full), (at + run).min(full));
            if to > from {
                fill(bar(from, to), GOLD, settled);
            }
        }
    }

    // The name, each letter up out of the line.
    let mut x = (center - columns * letter / 2.0).round();
    let word_top = (line_y + word_gap).round();
    for (i, glyph) in LETTERS.iter().enumerate() {
        let shows = smooth(0.0, 0.22, t - 0.72 - i as f32 * 0.045);
        if shows > 0.0 {
            let y = word_top - ((1.0 - shows) * word_gap * 0.8).round();
            for (row, cells) in glyph.iter().enumerate() {
                let color = mix(0xFFFFFF, 0xD6C6FA, row as f32 / 4.0);
                // Runs of cells, one rectangle each.
                let mut from = None;
                for (column, on) in cells.bytes().map(|b| b == b'#').chain([false]).enumerate() {
                    match (on, from) {
                        (true, None) => from = Some(column),
                        (false, Some(start)) => {
                            let y0 = y + row as f32 * letter;
                            let x0 = x + start as f32 * letter;
                            let x1 = x + column as f32 * letter;
                            fill([x0, y0, x1, y0 + letter], color, shows);
                            from = None;
                        }
                        _ => {}
                    }
                }
            }
        }
        x += (glyph[0].len() as f32 + GAP) * letter;
    }

    Tagline {
        center,
        top: (word_top + 5.0 * letter + tag_gap).round(),
        size: tag,
        opacity: smooth(1.10, 1.45, t),
        color: LILAC,
    }
}

/// A block seen from the front: lit along its top and left, dark along the bottom and right.
/// `lit` (0..1) turns it white.
fn cube(
    fill: &mut impl FnMut([f32; 4], u32, f32),
    x: f32,
    y: f32,
    side: f32,
    color: u32,
    lit: f32,
    opacity: f32,
) {
    if opacity <= 0.0 {
        return;
    }
    let (x, y) = (x.round(), y.round());
    let edge = (side * 0.14).round().max(1.0);
    let color = mix(color, 0xFFFFFF, lit);
    fill([x, y, x + side, y + side], color, opacity);
    let bright = mix(color, 0xFFFFFF, 0.28);
    let dark = mix(color, 0x12002E, 0.42);
    fill([x, y, x + side, y + edge], bright, opacity);
    fill([x, y + edge, x + edge, y + side - edge], bright, opacity);
    fill([x, y + side - edge, x + side, y + side], dark, opacity);
    fill(
        [x + side - edge, y + edge, x + side, y + side - edge],
        dark,
        opacity,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_ends_built_and_stays_inside_the_window() {
        for (w, h) in [
            (854.0, 480.0),
            (1920.0, 1080.0),
            (3440.0, 1440.0),
            (400.0, 700.0),
        ] {
            for step in 0..60 {
                let t = step as f32 * 0.05;
                let tag = draw(t, w, h, &mut |[x0, y0, x1, y1], _, a| {
                    // Whole pixels, or the CPU painter and the renderer would round apart.
                    for v in [x0, y0, x1, y1] {
                        assert_eq!(v, v.round(), "{t} {w}x{h}");
                    }
                    assert!(x1 >= x0 && y1 >= y0 && (0.0..=1.0).contains(&a));
                });
                assert!(tag.top + tag.size <= h && tag.opacity <= 1.0);
            }
        }
        // Every block is in its place before the name has come out.
        let last = LOGO
            .iter()
            .enumerate()
            .flat_map(|(y, r)| (0..r.len()).map(move |x| let_go(x, y)))
            .fold(0.0, f32::max);
        assert_eq!(height(1.05 - last), 0.0);
        assert_eq!(draw(SETTLED, 1920.0, 1080.0, &mut |_, _, _| {}).opacity, 1.0);
    }

    #[test]
    fn the_menu_waits_for_the_animation_and_never_for_a_window_nobody_sees() {
        assert!(!over(Some(SETTLED - 0.1), 5.0, true));
        assert!(over(Some(SETTLED), 0.0, true));
        assert!(!over(Some(SETTLED), 5.0, false));
        assert!(over(Some(LENGTH), 0.0, false));
        assert!(!over(None, 0.5, true));
        assert!(over(None, 1.0, false));
    }

    #[test]
    fn the_logo_and_the_letters_are_whole_grids() {
        assert!(LOGO.iter().all(|r| r.len() == COLUMNS as usize));
        assert_eq!(LOGO.len(), ROWS as usize);
        for l in LETTERS {
            assert!(l.iter().all(|r| r.len() == l[0].len()));
        }
    }
}

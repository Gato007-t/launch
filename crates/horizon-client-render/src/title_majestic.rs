//! "MAJESTIC EDITION" under the classic title screen's logo (Majestic Edition, the game of
//! Majestic Launcher), in place of vanilla's "JAVA EDITION" banner.
//!
//! The banner is a sprite of its own ([`MAJESTIC`], 176×22 GUI pixels, vanilla's is 128×14),
//! built at load time: our own letters on a pixel grid (one cell is one GUI pixel, four texels),
//! drawn the way the logo's letters are built (a face lit from above with a light bottom lip and
//! darker sides, an extrusion under it that leans toward the banner's middle, a dark outline and
//! a soft rim), in Majestic's colours: a white face that turns lilac, over a violet extrusion. It is made only while the resource packs leave vanilla 26.3's
//! `edition.png` as it is: a pack's own banner stays as its author drew it, where vanilla draws it.
//!
//! Majestic's own file (Horizon's `title_edition` draws its 3D "RUST EDITION"): `hud.rs` makes
//! this sprite first and Horizon's banner and its live overlay stay out while it exists.

use std::collections::VecDeque;

/// Vanilla's banner sprite: what a resource pack replaces (Horizon's own constant).
pub use crate::title_edition::SPRITE;
/// Ours, drawn instead of [`SPRITE`] when it exists.
pub const MAJESTIC: &str = "majestic/majestic_edition";
/// Its size where the title screen draws it.
pub const GUI_WIDTH: f32 = 176.0;
pub const GUI_HEIGHT: f32 = 22.0;
/// Texels per GUI pixel, and per cell of the letters' grid.
const CELL: usize = 4;
pub const WIDTH: usize = 176 * CELL;
pub const HEIGHT: usize = 22 * CELL;
/// FNV-1a over the size and RGBA pixels of 26.3's edition.png.
const VANILLA: u64 = 0x4249_0538_6dfb_181f;
/// Where the faces start, and how deep the extrusion and the outline are, in texels.
pub const FACE_TOP: usize = 2 * CELL;
const EXTRUSION: usize = 3 * CELL;
const OUTLINE: usize = CELL;
/// The extrusion leans toward the banner's middle, as the logo's does: `LEAN` texels per texel
/// of distance from it at full depth (one cell at the outermost letters).
const VANISH_X: f64 = WIDTH as f64 / 2.0;
const LEAN: f64 = 0.012;
/// Cells between letters and between the words.
const LETTER_GAP: usize = 1;
const WORD_GAP: usize = 5;
/// The words the banner reads.
const TEXT: &str = "MAJESTIC EDITION";
/// The letters' height in cells.
const ROWS: usize = 15;

/// Letters 11 cells wide (the I, a stem's 3) and 15 tall: 3-cell stems and bars, 3-cell
/// counters, one-cell notches for the rounded corners.
const F: [&str; ROWS] = [
    "###########",
    "###########",
    "###########",
    "###........",
    "###........",
    "###........",
    "#########..",
    "#########..",
    "#########..",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
];
/// The M's diagonals step one cell inward every three rows and meet in a V below the middle.
const M: [&str; ROWS] = [
    "####...####",
    "####...####",
    "####...####",
    "#####.#####",
    "#####.#####",
    "#####.#####",
    "###.###.###",
    "###.###.###",
    "###.###.###",
    "###..#..###",
    "###..#..###",
    "###..#..###",
    "###.....###",
    "###.....###",
    "###.....###",
];
const J: [&str; ROWS] = [
    "...########",
    "...########",
    "...########",
    "........###",
    "........###",
    "........###",
    "........###",
    "........###",
    "........###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###########",
    "###########",
    ".#########.",
];
const A: [&str; ROWS] = [
    ".#########.",
    "###########",
    "###########",
    "###.....###",
    "###.....###",
    "###.....###",
    "###########",
    "###########",
    "###########",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
];
/// The diagonal is a two-cell band that steps one cell right every three rows, from the left
/// stem's top to the right stem's foot.
const N: [&str; ROWS] = [
    "#####...###",
    "#####...###",
    "#####...###",
    "###.##..###",
    "###.##..###",
    "###.##..###",
    "###..##.###",
    "###..##.###",
    "###..##.###",
    "###...#####",
    "###...#####",
    "###...#####",
    "###....####",
    "###....####",
    "###....####",
];
const T: [&str; ROWS] = [
    "###########",
    "###########",
    "###########",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
    "....###....",
];
const S: [&str; ROWS] = [
    ".##########",
    "###########",
    "###########",
    "###........",
    "###........",
    "###........",
    ".#########.",
    ".#########.",
    ".#########.",
    "........###",
    "........###",
    "........###",
    "###########",
    "###########",
    "##########.",
];
const I: [&str; ROWS] = ["###"; ROWS];
const C: [&str; ROWS] = [
    ".##########",
    "###########",
    "###########",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###........",
    "###########",
    "###########",
    ".##########",
];
const E: [&str; ROWS] = [
    "###########",
    "###########",
    "###########",
    "###........",
    "###........",
    "###........",
    "#########..",
    "#########..",
    "#########..",
    "###........",
    "###........",
    "###........",
    "###########",
    "###########",
    "###########",
];
const D: [&str; ROWS] = [
    "##########.",
    "###########",
    "###########",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###########",
    "###########",
    "##########.",
];
const O: [&str; ROWS] = [
    ".#########.",
    "###########",
    "###########",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###.....###",
    "###########",
    "###########",
    ".#########.",
];

type Glyph = &'static [&'static str; ROWS];

fn glyph(letter: char) -> Option<Glyph> {
    Some(match letter {
        'M' => &M,
        'J' => &J,
        'F' => &F,
        'A' => &A,
        'N' => &N,
        'T' => &T,
        'S' => &S,
        'I' => &I,
        'C' => &C,
        'E' => &E,
        'D' => &D,
        'O' => &O,
        _ => return None,
    })
}

/// Each letter's left edge in cells, the words centred in the banner.
fn layout() -> Vec<(usize, Glyph)> {
    let mut placed = Vec::new();
    let mut x = 0;
    let mut after_letter = false;
    for letter in TEXT.chars() {
        match glyph(letter) {
            Some(rows) => {
                if after_letter {
                    x += LETTER_GAP;
                }
                placed.push((x, rows));
                x += rows[0].len();
                after_letter = true;
            }
            None => {
                x += WORD_GAP;
                after_letter = false;
            }
        }
    }
    let left = (WIDTH / CELL - x) / 2;
    placed.into_iter().map(|(x, g)| (left + x, g)).collect()
}

/// Our banner, `WIDTH` by `HEIGHT` RGBA, when `edition` (the resource packs' `edition.png`, its
/// size and pixels) is vanilla 26.3's; None for a pack's own.
pub fn majestic_banner(width: u32, height: u32, edition: &[u8]) -> Option<Vec<u8>> {
    (fingerprint(width, height, edition) == VANILLA).then(compose)
}

fn fingerprint(width: u32, height: u32, pixels: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let bytes = width.to_le_bytes().into_iter().chain(height.to_le_bytes());
    for b in bytes.chain(pixels.iter().copied()) {
        hash = (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

type Rgba = [u8; 4];

/// Gold, from the face's top to the extrusion's dark edge.
const FACE_TOP_COLOUR: Rgba = [0xfb, 0xf6, 0xff, 0xff];
const FACE_BOTTOM_COLOUR: Rgba = [0xc8, 0x8a, 0xff, 0xff];
const SHINE: Rgba = [0xff, 0xff, 0xff, 0xff];
const LIP: Rgba = [0xf0, 0xdc, 0xff, 0xff];
const SIDE: Rgba = [0x8e, 0x2c, 0xe0, 0xff];
const EXTRUSION_TOP: Rgba = [0x74, 0x10, 0xd8, 0xff];
const EXTRUSION_BOTTOM: Rgba = [0x4a, 0x04, 0x9c, 0xff];
const EDGE: Rgba = [0x34, 0x02, 0x70, 0xff];
const OUTLINE_COLOUR: Rgba = [0x12, 0x02, 0x24, 0xff];
const SOFT: Rgba = [0x12, 0x02, 0x24, 0xe6];

fn mix(a: Rgba, b: Rgba, t: f64) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| {
        (f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t).round() as u8
    })
}

fn lum(p: Rgba) -> u32 {
    (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3
}

fn pixel(pixels: &[u8], x: usize, y: usize) -> Rgba {
    let i = (y * WIDTH + x) * 4;
    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
}

/// The letters' faces, texel by texel.
fn faces() -> Vec<bool> {
    let mut face = vec![false; WIDTH * HEIGHT];
    for (left, rows) in layout() {
        for (row, line) in rows.iter().enumerate() {
            for (col, c) in line.bytes().enumerate() {
                if c != b'#' {
                    continue;
                }
                for y in FACE_TOP + row * CELL..FACE_TOP + (row + 1) * CELL {
                    for x in (left + col) * CELL..(left + col + 1) * CELL {
                        face[y * WIDTH + x] = true;
                    }
                }
            }
        }
    }
    face
}

/// How far the extrusion `depth` texels under face column `x` leans toward the middle.
fn lean(x: usize, depth: usize) -> isize {
    ((VANISH_X - x as f64) * LEAN * depth as f64 / EXTRUSION as f64).round() as isize
}

/// Paints `p` over what is there unless that is more opaque, or as opaque and brighter (a
/// letter's body wins over a neighbour's outline).
fn put(out: &mut [u8], x: usize, y: usize, p: Rgba) {
    let old = pixel(out, x, y);
    if (p[3], lum(p)) > (old[3], lum(old)) {
        out[(y * WIDTH + x) * 4..][..4].copy_from_slice(&p);
    }
}

fn compose() -> Vec<u8> {
    let face = faces();
    let at = |grid: &[bool], x: isize, y: isize| {
        (0..WIDTH as isize).contains(&x)
            && (0..HEIGHT as isize).contains(&y)
            && grid[y as usize * WIDTH + x as usize]
    };
    // The body: the faces and their extrusion, and how deep each extruded texel is.
    let mut body = face.clone();
    let mut depth_of = vec![0usize; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if !face[y * WIDTH + x] {
                continue;
            }
            for depth in 1..=EXTRUSION {
                let bx = x as isize + lean(x, depth);
                let by = y + depth;
                if by < HEIGHT && (0..WIDTH as isize).contains(&bx) {
                    let i = by * WIDTH + bx as usize;
                    if !face[i] && (!body[i] || depth_of[i] > depth) {
                        depth_of[i] = depth;
                    }
                    body[i] = true;
                }
            }
        }
    }
    let face_rows = (ROWS * CELL) as f64;
    let mut out = vec![0; WIDTH * HEIGHT * 4];
    let reach = OUTLINE as isize + 1;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (xi, yi) = (x as isize, y as isize);
            let colour = if at(&face, xi, yi) {
                if !at(&face, xi, yi - 1) {
                    SHINE
                } else if !at(&face, xi, yi + 1) {
                    LIP
                } else if !at(&face, xi - 1, yi) || !at(&face, xi + 1, yi) {
                    SIDE
                } else {
                    let t = (y - FACE_TOP) as f64 / face_rows;
                    mix(FACE_TOP_COLOUR, FACE_BOTTOM_COLOUR, t)
                }
            } else if at(&body, xi, yi) {
                if !at(&body, xi - 1, yi) || !at(&body, xi + 1, yi) || !at(&body, xi, yi + 1) {
                    EDGE
                } else {
                    let depth = depth_of[y * WIDTH + x].max(1);
                    mix(
                        EXTRUSION_TOP,
                        EXTRUSION_BOTTOM,
                        (depth - 1) as f64 / (EXTRUSION - 1) as f64,
                    )
                }
            } else {
                let distance = (-reach..=reach)
                    .flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy)))
                    .filter(|&(dx, dy)| at(&body, xi + dx, yi + dy))
                    .map(|(dx, dy)| dx.abs().max(dy.abs()))
                    .min();
                match distance {
                    Some(d) if d <= OUTLINE as isize => OUTLINE_COLOUR,
                    Some(_) => SOFT,
                    None => continue,
                }
            };
            put(&mut out, x, y, colour);
        }
    }
    fill_counters(&mut out);
    out
}

/// Closes the pockets no gap reaches from outside with the outline, as the logo's letters fill
/// their counters.
fn fill_counters(out: &mut [u8]) {
    let open = |out: &[u8], x: usize, y: usize| pixel(out, x, y)[3] < 255;
    let mut seen = vec![false; WIDTH * HEIGHT];
    let mut queue = VecDeque::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let border = x == 0 || y == 0 || x == WIDTH - 1 || y == HEIGHT - 1;
            if border && open(out, x, y) {
                seen[y * WIDTH + x] = true;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            if !(0..WIDTH as isize).contains(&nx) || !(0..HEIGHT as isize).contains(&ny) {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if !seen[ny * WIDTH + nx] && open(out, nx, ny) {
                seen[ny * WIDTH + nx] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if !seen[y * WIDTH + x] && open(out, x, y) {
                out[(y * WIDTH + x) * 4..][..4].copy_from_slice(&OUTLINE_COLOUR);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_face(out: &[u8], x: usize, y: usize) -> bool {
        lum(pixel(out, x, y)) >= 150
    }

    /// Every `#` cell of every letter is lit, every `.` inside a letter is not.
    #[test]
    fn the_banner_reads_majestic_edition() {
        let out = compose();
        assert_eq!(out.len(), WIDTH * HEIGHT * 4);
        assert_eq!(layout().len(), "MAJESTICEDITION".len());
        for (left, rows) in layout() {
            for (row, line) in rows.iter().enumerate() {
                for (col, c) in line.bytes().enumerate() {
                    // The middle of the cell: the face's own colour, not its edge.
                    let x = (left + col) * CELL + CELL / 2;
                    let y = FACE_TOP + row * CELL + CELL / 2;
                    assert_eq!(is_face(&out, x, y), c == b'#', "{left} {row} {col}");
                }
            }
        }
        // Majestic's violet: more blue than red, more red than green, on a face.
        let p = pixel(&out, layout()[0].0 * CELL + 2, FACE_TOP + 6 * CELL + 2);
        assert!(p[2] >= p[0] && p[0] > p[1], "{p:?}");
    }

    /// The words sit in the middle of the sprite and inside it, the gap between them open.
    #[test]
    fn the_banner_is_centred_and_inside_its_sprite() {
        let out = compose();
        let used = |x: usize| (0..HEIGHT).any(|y| pixel(&out, x, y)[3] > 0);
        let first = (0..WIDTH).find(|&x| used(x)).unwrap();
        let last = (0..WIDTH).rev().find(|&x| used(x)).unwrap();
        assert!(first > 0 && last < WIDTH - 1, "{first} {last}");
        assert!(first.abs_diff(WIDTH - 1 - last) <= CELL, "{first} {last}");
        let row_used = |y: usize| (0..WIDTH).any(|x| pixel(&out, x, y)[3] > 0);
        assert!(!row_used(0) && !row_used(HEIGHT - 1));
        let c = layout()[7].0;
        let e = layout()[8].0;
        assert!(
            ((c + 11) * CELL..e * CELL).any(|x| !used(x)),
            "the word gap"
        );
    }

    /// The extrusion leans toward the middle: right under the first letters, left under the
    /// last, by at most a cell.
    #[test]
    fn the_extrusion_leans_toward_the_middle() {
        assert!(lean(10, EXTRUSION) > 0);
        assert!(lean(WIDTH - 10, EXTRUSION) < 0);
        assert_eq!(lean(WIDTH / 2, EXTRUSION), 0);
        assert!(lean(0, EXTRUSION) <= CELL as isize);
    }

    #[test]
    fn a_packs_own_edition_png_keeps_its_banner() {
        assert!(majestic_banner(512, 64, &vec![0; 512 * 64 * 4]).is_none());
    }

    /// Against the prepared vanilla resources when they are present.
    #[test]
    fn prepared_vanilla_edition() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../.local/horizon-client")
            .join(horizon_core::VANILLA_VERSION)
            .join("assets/minecraft/textures/gui/title/edition.png");
        let Ok((w, h, pixels)) = crate::hud::decode(&path) else {
            return;
        };
        assert_eq!(majestic_banner(w, h, &pixels), Some(compose()));
        let mut edited = pixels.clone();
        edited[3] ^= 1;
        assert!(majestic_banner(w, h, &edited).is_none());
    }
}

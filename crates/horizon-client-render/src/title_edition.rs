//! "FANTASTIC EDITION" under the classic title screen's logo (Fantastic Edition, the Tierras
//! Fantásticas build of Horizon).
//!
//! Vanilla's `textures/gui/title/edition.png` reads "JAVA EDITION". Horizon
//! never ships Mojang's art, so the banner is rebuilt at load time from the
//! player's own texture: every letter of "FANTASTIC EDITION" is one of our own
//! glyphs (the rectangles below), drawn the way the texture's letters are built
//! (a face with darker sides and a light bottom edge, a dark extrusion under it
//! that leans toward the banner's vanishing point, a black outline and a soft
//! rim) in the shades sampled from the texture itself. "FANTASTIC EDITION" is
//! longer than "JAVA EDITION", so the glyphs are narrower than vanilla's (30
//! texels instead of 42) and as tall, and the two words are centred in the
//! banner. Only vanilla 26.3's exact texture is rebuilt: a resource pack's
//! edition.png stays as its author drew it.

use std::collections::{HashMap, VecDeque};
use std::ops::Range;

/// The atlas sprite.
pub const SPRITE: &str = "gui/title/edition";
const WIDTH: usize = 512;
const HEIGHT: usize = 64;
/// FNV-1a over the size and RGBA pixels of 26.3's edition.png.
const VANILLA: u64 = 0x4249_0538_6dfb_181f;
/// Where the texture's letters put their faces, and how deep they are drawn.
const FACE_TOP: usize = 4;
const EXTRUSION: usize = 8;
const OUTLINE: usize = 3;
/// The texture's letters are drawn in perspective: the extrusion's bottom row
/// sits `LEAN * (VANISH_X - x)` texels to the side of the face column `x` it
/// comes from, growing evenly with depth. Measured on 26.3's texture: "J"'s
/// extrusion leans 3 to 4 texels right, "D" and "I" not at all, "N" 2 to 3 left.
const VANISH_X: f64 = 280.0;
const LEAN: f64 = 0.013;
/// Our glyphs: 30 texels wide (the I as wide as a stem) and 39 tall like the
/// texture's, 8-texel stems, 9-texel bars and 6-texel notches for the rounded
/// corners; 4 texels between letters and 20 between the words.
const GLYPH_WIDTH: usize = 30;
const LETTER_GAP: usize = 4;
const WORD_GAP: usize = 20;
/// The words the banner reads.
const TEXT: &str = "FANTASTIC EDITION";

/// Face rectangles `[x0, y0, x1, y1)` in texels from the face's top-left.
const F: &[[usize; 4]] = &[[0, 0, 8, 39], [0, 0, 30, 9], [0, 15, 25, 24]];
const A: &[[usize; 4]] = &[
    [0, 6, 8, 39],
    [22, 6, 30, 39],
    [6, 0, 24, 9],
    [0, 18, 30, 27],
];
/// The N's diagonal is a staircase of 6-row steps, 2 texels apart, from the
/// left stem's top to the right stem's foot.
const N: &[[usize; 4]] = &[
    [0, 0, 8, 39],
    [22, 0, 30, 39],
    [8, 0, 14, 6],
    [10, 6, 16, 12],
    [12, 12, 18, 18],
    [14, 18, 20, 24],
    [16, 24, 22, 30],
    [18, 30, 24, 36],
    [20, 36, 26, 39],
];
const T: &[[usize; 4]] = &[[0, 0, 30, 9], [11, 0, 19, 39]];
/// Vanilla-proportioned S: its two notches (upper right, lower left) and
/// rounded top-left and bottom-right corners.
const S: &[[usize; 4]] = &[
    [5, 0, 30, 9],
    [0, 6, 8, 18],
    [5, 15, 25, 24],
    [22, 21, 30, 33],
    [0, 30, 25, 39],
];
const I: &[[usize; 4]] = &[[0, 0, 8, 39]];
const C: &[[usize; 4]] = &[[6, 0, 30, 9], [0, 6, 8, 33], [6, 30, 30, 39]];
const E: &[[usize; 4]] = &[
    [0, 0, 8, 39],
    [0, 0, 30, 9],
    [0, 15, 25, 24],
    [0, 30, 30, 39],
];
const D: &[[usize; 4]] = &[
    [0, 0, 8, 39],
    [0, 0, 24, 9],
    [22, 6, 30, 33],
    [0, 30, 24, 39],
];
const O: &[[usize; 4]] = &[
    [6, 0, 24, 9],
    [0, 6, 8, 33],
    [22, 6, 30, 33],
    [6, 30, 24, 39],
];

/// A letter's face rectangles and width; None for the space.
fn glyph(letter: char) -> Option<(&'static [[usize; 4]], usize)> {
    let shape = match letter {
        'F' => F,
        'A' => A,
        'N' => N,
        'T' => T,
        'S' => S,
        'I' => I,
        'C' => C,
        'E' => E,
        'D' => D,
        'O' => O,
        _ => return None,
    };
    let width = shape.iter().map(|r| r[2]).max().unwrap_or(GLYPH_WIDTH);
    Some((shape, width))
}

/// Where each letter's face starts, the words centred in the banner.
fn layout() -> Vec<(usize, &'static [[usize; 4]])> {
    let mut placed = Vec::new();
    let mut x = 0;
    let mut previous_letter = false;
    for letter in TEXT.chars() {
        match glyph(letter) {
            Some((shape, width)) => {
                if previous_letter {
                    x += LETTER_GAP;
                }
                placed.push((x, shape));
                x += width;
                previous_letter = true;
            }
            None => {
                x += WORD_GAP;
                previous_letter = false;
            }
        }
    }
    let left = (WIDTH - x) / 2;
    placed.into_iter().map(|(x, s)| (left + x, s)).collect()
}

/// The banner rebuilt to read "FANTASTIC EDITION", or `None` when the texture
/// is not vanilla's (a resource pack's own).
pub fn fantastic_edition(width: u32, height: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    (fingerprint(width, height, pixels) == VANILLA).then(|| compose(pixels))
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

fn lum(p: Rgba) -> u32 {
    (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3
}

fn pixel(pixels: &[u8], x: usize, y: usize) -> Rgba {
    let i = (y * WIDTH + x) * 4;
    [pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3]]
}

/// The texture's shades: the most common colour in each brightness band.
struct Palette {
    highlight: Rgba,
    face: Rgba,
    rim: Rgba,
    extrusion: Rgba,
    edge: Rgba,
    outline: Rgba,
    soft: Rgba,
}

impl Palette {
    fn sample(pixels: &[u8]) -> Self {
        let mut bands: [HashMap<Rgba, u32>; 7] = Default::default();
        for &p in pixels.as_chunks::<4>().0 {
            let band = match (p[3], lum(p)) {
                (0, _) => continue,
                (255, 215..) => 0,
                (255, 170..) => 1,
                (255, 100..) => 2,
                (255, 45..) => 3,
                (255, 20..) => 4,
                (255, _) => 5,
                _ => 6,
            };
            *bands[band].entry(p).or_default() += 1;
        }
        let mode = |band: &HashMap<Rgba, u32>, fallback: Rgba| {
            band.iter()
                .max_by_key(|&(p, n)| (*n, std::cmp::Reverse(*p)))
                .map_or(fallback, |(p, _)| *p)
        };
        let outline = mode(&bands[5], [0, 0, 0, 255]);
        let face = mode(&bands[1], [200, 200, 200, 255]);
        Self {
            highlight: mode(&bands[0], face),
            face,
            rim: mode(&bands[2], face),
            extrusion: mode(&bands[3], outline),
            edge: mode(&bands[4], outline),
            outline,
            soft: mode(&bands[6], outline),
        }
    }
}

/// Faces of the glyphs, positioned in the texture.
fn glyph_faces() -> Vec<bool> {
    let mut face = vec![false; WIDTH * HEIGHT];
    for (left, glyph) in layout() {
        for &[x0, y0, x1, y1] in glyph {
            for y in FACE_TOP + y0..FACE_TOP + y1 {
                for x in left + x0..left + x1 {
                    face[y * WIDTH + x] = true;
                }
            }
        }
    }
    face
}

/// How far the extrusion `depth` texels under face column `x` leans sideways.
fn lean(x: usize, depth: usize) -> isize {
    ((VANISH_X - x as f64) * LEAN * depth as f64 / EXTRUSION as f64).round() as isize
}

/// Draw faces within `columns` the way the texture's letters are drawn.
fn draw_glyphs(out: &mut [u8], face: &[bool], palette: &Palette, columns: Range<usize>) {
    let at = |grid: &[bool], x: isize, y: isize| {
        (columns.start as isize..columns.end as isize).contains(&x)
            && (0..HEIGHT as isize).contains(&y)
            && grid[y as usize * WIDTH + x as usize]
    };
    let mut body = face.to_vec();
    for y in 0..HEIGHT {
        for x in columns.clone() {
            if !face[y * WIDTH + x] {
                continue;
            }
            for depth in 1..=EXTRUSION {
                let bx = x as isize + lean(x, depth);
                let by = y + depth;
                if by < HEIGHT && (columns.start as isize..columns.end as isize).contains(&bx) {
                    body[by * WIDTH + bx as usize] = true;
                }
            }
        }
    }
    let reach = OUTLINE as isize + 1;
    for y in 0..HEIGHT {
        for x in columns.clone() {
            let (xi, yi) = (x as isize, y as isize);
            let colour = if at(face, xi, yi) {
                if !at(face, xi, yi + 1) {
                    palette.highlight
                } else if !at(face, xi - 1, yi) || !at(face, xi + 1, yi) {
                    palette.rim
                } else {
                    palette.face
                }
            } else if at(&body, xi, yi) {
                if at(face, xi, yi - 1) {
                    palette.rim
                } else if !at(&body, xi - 1, yi) || !at(&body, xi + 1, yi) || !at(&body, xi, yi + 1)
                {
                    palette.edge
                } else {
                    palette.extrusion
                }
            } else {
                let distance = (-reach..=reach)
                    .flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy)))
                    .filter(|&(dx, dy)| at(&body, xi + dx, yi + dy))
                    .map(|(dx, dy)| dx.abs().max(dy.abs()))
                    .min();
                match distance {
                    Some(d) if d <= OUTLINE as isize => palette.outline,
                    Some(_) => palette.soft,
                    None => continue,
                }
            };
            put(out, x, y, colour);
        }
    }
}

/// Paint `p` over what is there unless that is more opaque, or as opaque and
/// brighter (a letter's body wins over a neighbour's outline).
fn put(out: &mut [u8], x: usize, y: usize, p: Rgba) {
    let old = pixel(out, x, y);
    if (p[3], lum(p)) > (old[3], lum(old)) {
        out[(y * WIDTH + x) * 4..][..4].copy_from_slice(&p);
    }
}

/// Close the pockets that no gap reaches from outside, as the texture's
/// letters fill their counters with the outline.
fn fill_counters(out: &mut [u8], outline: Rgba) {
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
                out[(y * WIDTH + x) * 4..][..4].copy_from_slice(&outline);
            }
        }
    }
}

/// Give every edge the soft rim the texture's outlines have.
fn soften_edges(out: &mut [u8], soft: Rgba) {
    let opaque = |out: &[u8], x: isize, y: isize| {
        (0..WIDTH as isize).contains(&x)
            && (0..HEIGHT as isize).contains(&y)
            && pixel(out, x as usize, y as usize)[3] == 255
    };
    let mut rim = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (xi, yi) = (x as isize, y as isize);
            let near = (-1..=1).any(|dy| (-1..=1).any(|dx| opaque(out, xi + dx, yi + dy)));
            if pixel(out, x, y)[3] == 0 && near {
                rim.push((x, y));
            }
        }
    }
    for (x, y) in rim {
        out[(y * WIDTH + x) * 4..][..4].copy_from_slice(&soft);
    }
}

/// "FANTASTIC EDITION" in the shades of `pixels`, a 512x64 RGBA banner laid
/// out as vanilla's.
fn compose(pixels: &[u8]) -> Vec<u8> {
    let palette = Palette::sample(pixels);
    let mut out = vec![0; WIDTH * HEIGHT * 4];
    draw_glyphs(&mut out, &glyph_faces(), &palette, 0..WIDTH);
    fill_counters(&mut out, palette.outline);
    soften_edges(&mut out, palette.soft);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FACE: Rgba = [208, 197, 192, 255];

    /// A banner laid out as vanilla's, in made-up colours: every letter a
    /// solid block over its vanilla columns, with the font's shading.
    fn stand_in() -> Vec<u8> {
        // Vanilla's letter bodies (extrusion edge included) by column.
        let runs = [
            (4, 97),
            (101, 144),
            (147, 190),
            (208, 249),
            (256, 296),
            (303, 330),
            (335, 376),
            (381, 411),
            (413, 507),
        ];
        let mut face = vec![false; WIDTH * HEIGHT];
        for (x0, x1) in runs {
            for y in FACE_TOP..FACE_TOP + 39 {
                for x in x0..=x1 {
                    face[y * WIDTH + x] = true;
                }
            }
        }
        let palette = Palette {
            highlight: [226, 216, 213, 255],
            face: FACE,
            rim: [153, 147, 145, 255],
            extrusion: [61, 57, 56, 255],
            edge: [45, 42, 42, 255],
            outline: [0, 0, 0, 255],
            soft: [0, 0, 0, 244],
        };
        let mut out = vec![0; WIDTH * HEIGHT * 4];
        draw_glyphs(&mut out, &face, &palette, 0..WIDTH);
        // A colour only "JAVA" has, to see it go.
        out[(20 * WIDTH + 30) * 4..][..4].copy_from_slice(&[255, 0, 255, 255]);
        out
    }

    /// Outlines keep their soft rim all round.
    fn assert_soft_rim(out: &[u8]) {
        for y in 1..HEIGHT - 1 {
            for x in 1..WIDTH - 1 {
                if pixel(out, x, y)[3] == 255 {
                    let near = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                    assert!(
                        near.iter().all(|&(nx, ny)| pixel(out, nx, ny)[3] > 0),
                        "{x},{y}"
                    );
                }
            }
        }
    }

    /// Each letter's face left edge, in reading order.
    fn lefts() -> Vec<usize> {
        layout().into_iter().map(|(x, _)| x).collect()
    }

    #[test]
    fn the_banner_reads_fantastic_edition() {
        let out = compose(&stand_in());
        assert_eq!(out.len(), WIDTH * HEIGHT * 4);
        assert!(!out.as_chunks::<4>().0.contains(&[255, 0, 255, 255]));
        assert_eq!(layout().len(), "FANTASTICEDITION".len());
        // Every stroke of every letter is a face.
        let lit = |x: usize, y: usize| lum(pixel(&out, x, y)) >= 100;
        for (left, shape) in layout() {
            for &[x0, y0, x1, y1] in shape {
                assert!(
                    lit(left + (x0 + x1) / 2, FACE_TOP + (y0 + y1) / 2),
                    "a stroke of the letter at {left}"
                );
            }
        }
        let x = lefts();
        let at = |letter: usize, dx: usize, dy: usize| lit(x[letter] + dx, FACE_TOP + dy);
        // F (0): open right of its middle bar. A (1, 4): open between the legs.
        assert!(!at(0, 28, 20) && !at(0, 20, 34), "F's open side");
        assert!(!at(1, 15, 35) && !at(4, 15, 35), "A's open bottom");
        assert!(!at(1, 2, 2), "A's rounded corner");
        // N (2): its diagonal crosses the middle, the corners it leaves are open.
        assert!(
            at(2, 15, 20) && !at(2, 18, 3) && !at(2, 11, 35),
            "N's diagonal"
        );
        // T (3, 6): bar and stem, open beside the stem.
        assert!(at(3, 2, 4) && at(3, 15, 30) && !at(3, 4, 30), "T");
        // S (5): its two notches.
        assert!(!at(5, 2, 21) && !at(5, 27, 15), "S's notches");
        // C (8): open on the right.
        assert!(!at(8, 20, 20), "C's open side");
        // E (9): three bars, open on the right between them.
        assert!(at(9, 27, 4) && at(9, 27, 34) && !at(9, 27, 12), "E");
        // D (10) and O (14): closed counters (filled with the outline, not lit).
        assert!(!at(10, 15, 20) && !at(14, 15, 20), "D's and O's counters");
        assert!(at(14, 3, 20) && at(14, 26, 20), "O's sides");
        assert_soft_rim(&out);
        // Nothing below the 14 GUI rows vanilla draws.
        assert!(out[WIDTH * 56 * 4..].iter().all(|&b| b == 0));
        // The word gap stays open between C and E.
        let c_end = x[8] + GLYPH_WIDTH;
        let column_used = |x: usize| (0..HEIGHT).any(|y| pixel(&out, x, y)[3] > 0);
        assert!(
            (c_end..x[9]).any(|x| !column_used(x)),
            "a gap between the words"
        );
        // Centred: the first and last drawn columns are as far from the edges.
        let first = (0..WIDTH).find(|&x| column_used(x)).unwrap();
        let last = (0..WIDTH).rev().find(|&x| column_used(x)).unwrap();
        assert!(first >= 2 && WIDTH - 1 - last >= 2, "inside the banner");
        assert!(first.abs_diff(WIDTH - 1 - last) <= 4, "{first} and {last}");
    }

    /// The first opaque, non-outline column of row `y` within `range`.
    fn body_left(out: &[u8], y: usize, mut range: Range<usize>) -> usize {
        range
            .find(|&x| {
                let p = pixel(out, x, y);
                p[3] == 255 && lum(p) >= 20
            })
            .expect("a body in the range")
    }

    /// The extrusion leans toward the vanishing point as the texture's letters'
    /// do: a face's left edge far left of it drops its last extrusion row 4
    /// texels right (26.3's "J"), one near it straight down, one far right 2
    /// texels left (its "N").
    #[test]
    fn extrusions_lean_toward_the_vanishing_point() {
        let mut face = vec![false; WIDTH * HEIGHT];
        for (x0, x1) in [(10, 37), (270, 290), (466, 478)] {
            for y in FACE_TOP..FACE_TOP + 39 {
                for x in x0..x1 {
                    face[y * WIDTH + x] = true;
                }
            }
        }
        let palette = Palette::sample(&stand_in());
        let mut out = vec![0; WIDTH * HEIGHT * 4];
        draw_glyphs(&mut out, &face, &palette, 0..WIDTH);
        let last = FACE_TOP + 38 + EXTRUSION;
        for (range, left, shift) in [(0..60, 10, 4), (240..320, 270, 0), (440..512, 466, -2)] {
            let edge = body_left(&out, last, range.clone()) as isize;
            assert_eq!(edge - left, shift, "{range:?}");
        }
    }

    #[test]
    fn only_vanilla_is_rebuilt() {
        let source = stand_in();
        assert!(fantastic_edition(512, 64, &source).is_none());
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
        let out = fantastic_edition(w, h, &pixels).expect("vanilla's edition.png");
        assert_ne!(out, pixels);
        assert_eq!(Palette::sample(&pixels).face, FACE);
        assert_soft_rim(&out);
        let mut edited = pixels.clone();
        edited[3] ^= 1;
        assert!(fantastic_edition(w, h, &edited).is_none());
    }
}

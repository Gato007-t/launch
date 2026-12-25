use super::*;

/// Draws the frames at `times` on a window that shows them, as the painter's thread does.
fn shown(size: [u32; 2], times: &[(f32, Option<f32>)]) -> Vec<u32> {
    let mut painter = Painter::default();
    let mut window = vec![0; (size[0] * size[1]) as usize];
    for &(t, leaving) in times {
        let picture = painter.frame(size, t, leaving, true);
        assert_eq!(
            picture.pixels.len(),
            (picture.size[0] * picture.size[1]) as usize
        );
        assert!((0..2).all(|i| picture.at[i] + picture.size[i] <= size[i]));
        for (y, row) in picture
            .pixels
            .chunks_exact(picture.size[0].max(1) as usize)
            .enumerate()
        {
            let to = (picture.at[1] as usize + y) * size[0] as usize + picture.at[0] as usize;
            window[to..][..row.len()].copy_from_slice(row);
        }
    }
    window
}

#[test]
fn a_shape_covers_its_area() {
    let mut cover = Coverage::default();
    let shapes: [&[[f32; 2]]; 5] = [
        &[[1.25, 1.5], [4.75, 1.5], [4.75, 3.0], [1.25, 3.0]],
        // A nearly flat edge crosses many pixels of one row.
        &[[0.0, 0.0], [9.5, 0.7], [0.0, 0.7]],
        &[[3.0, 0.2], [6.0, 5.9], [0.3, 4.1]],
        LEFT,
        RIGHT,
    ];
    for outline in shapes {
        let next = outline.iter().cycle().skip(1);
        let twice: f32 = outline
            .iter()
            .zip(next)
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        let area = twice.abs() / 2.0;
        for way in [false, true] {
            let mut points = outline.to_vec();
            if way {
                points.reverse();
            }
            let outline = [points.iter().copied()];
            cover
                .trace(outline.into_iter(), [-3.0, 2.0])
                .expect("a shape");
            let mut all = 0.0;
            for row in cover.sums.chunks_exact(cover.size[0]) {
                let mut sum = 0.0;
                for part in row {
                    sum += part;
                    let covered = if way { -sum } else { sum };
                    assert!((-0.001..=1.001).contains(&covered.abs()), "{covered}");
                    all += covered;
                }
                assert!(sum.abs() < 0.001, "every row closes");
            }
            assert!((all.abs() / area - 1.0).abs() < 0.001, "{all} for {area}");
        }
    }
}

#[test]
fn it_ends_whole_centred_and_inside_any_window() {
    for size in [
        [1920, 1080],
        [854, 480],
        [3440, 1440],
        [400, 700],
        [90, 40],
        [1, 1],
        [0, 0],
    ] {
        let l = Layout::of(size);
        assert!(l.area[2] <= size[0] && l.area[3] <= size[1], "{size:?}");
        if size[1] >= 400 {
            assert!(l.tagline[0] + l.tagline[1] < size[1] as f32, "{size:?}");
        }
        for step in 0..12 {
            shown(size, &[(0.0, None), (step as f32 * 0.21, None)]);
        }
    }
    let settled = shown([1280, 720], &[(0.3, None), (SETTLED + 0.25, None)]);
    assert_eq!(settled[0], BACKDROP);
    // Below the middle, the name is the only white thing: whole, and in the middle.
    let white: Vec<usize> = (0..settled.len())
        .filter(|&i| i / 1280 > 360 && rgb(settled[i]).iter().all(|&v| v > 200.0))
        .map(|i| i % 1280)
        .collect();
    let (left, right) = (white.iter().min().unwrap(), white.iter().max().unwrap());
    assert!(right - left > 250, "{left}..{right}");
    assert!((left + right).abs_diff(1280) < 12, "{left}..{right}");
}

/// What the later frames repaint is all that ever changes: nothing of an earlier one stays behind.
#[test]
fn a_frame_owes_nothing_to_the_ones_before() {
    let size = [1280, 720];
    let after = shown(
        size,
        &[
            (0.0, None),
            (0.4, None),
            (0.8, None),
            (1.1, None),
            (2.0, None),
        ],
    );
    assert_eq!(after, shown(size, &[(2.0, None)]));
}

#[test]
fn it_goes_leaving_only_the_backdrop() {
    let size = [854, 480];
    let gone = shown(size, &[(0.0, None), (1.6, None), (1.8, Some(LEAVE))]);
    assert!(gone.iter().all(|&p| p == BACKDROP));
    let half = shown(size, &[(1.6, None), (1.7, Some(LEAVE / 2.0))]);
    let whole = shown(size, &[(1.6, None)]);
    let light = |w: &[u32]| w.iter().map(|&p| rgb(p).iter().sum::<f32>()).sum::<f32>();
    assert!(light(&half) < light(&whole) && light(&half) > light(&gone));
}

#[test]
fn the_runs_are_the_picture() {
    let mut painter = Painter::default();
    let picture = painter.frame([854, 480], 1.4, None, false);
    let mut drawn = vec![BACKDROP; picture.pixels.len()];
    runs(&picture, |x0, y, x1, color| {
        drawn[(y * 854 + x0) as usize..(y * 854 + x1) as usize].fill(color);
    });
    for (a, b) in drawn.iter().zip(picture.pixels) {
        let off = rgb(*a)
            .iter()
            .zip(rgb(*b))
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max);
        assert!(off < 5.0 && (*a == BACKDROP) == (*b == BACKDROP));
    }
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
fn a_slow_frame_does_not_lift_the_whole_veil() {
    assert!(lifted(0.0, 3.0) < VEIL / 2.0);
    let mut gone = 0.0;
    for _ in 0..4 {
        gone = lifted(gone, 3.0);
    }
    assert_eq!(gone, VEIL);
}

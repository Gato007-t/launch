//! The thread that paints the boot animation on the game's window (Windows), from the window's
//! first moment until the title is ready to be shown there: the main thread stops for the renderer,
//! the title's artwork and the world renderer meanwhile, for seconds on some machines. GDI shows
//! the pictures (`horizon_threads::boot_paint`), which works until wgpu first presents, so nothing
//! else is presented while it covers the window (`intro::covers`).
use horizon_client::intro;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use winit::window::Window;

/// The window to paint on. Held while a frame is painted: a window taken from here gets no more.
static TARGET: Mutex<Option<(isize, Arc<Window>)>> = Mutex::new(None);

/// Some 120 frames a second at most, whatever the monitor shows.
const FRAME: Duration = Duration::from_micros(7_000);

fn target() -> MutexGuard<'static, Option<(isize, Arc<Window>)>> {
    TARGET.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Covers `window` with the animation. Its sound comes from `root` at `volume` on `device`.
pub(super) fn start(window: &Arc<Window>, volume: f32, root: PathBuf, device: String) {
    let Some(hwnd) = super::hwnd(window) else {
        return;
    };
    *target() = Some((hwnd, window.clone()));
    let painter = std::thread::Builder::new().name("Boot animation".into());
    match painter.spawn(move || paint(volume, root, device)) {
        Ok(_) => intro::cover(),
        // The renderer's frames show it.
        Err(_) => *target() = None,
    }
}

/// The game goes on in another window: the animation moves there. After any paint on the old one.
pub(super) fn follow(window: &Arc<Window>) {
    let mut target = target();
    if target.is_some() {
        *target = super::hwnd(window).map(|hwnd| (hwnd, window.clone()));
    }
}

/// Lets the window go, after any paint on it: the renderer's frames show from here on.
pub(super) fn stop() {
    *target() = None;
    intro::uncover();
}

fn paint(volume: f32, root: PathBuf, device: String) {
    horizon_threads::boot_paint::ahead();
    let mut painter = intro::Painter::default();
    let mut on = 0;
    let (mut frames, mut last, mut longest) = (0u32, Instant::now(), Duration::ZERO);
    let from = last;
    loop {
        let began = Instant::now();
        {
            let target = target();
            let Some((hwnd, window)) = target.as_ref() else {
                break;
            };
            if std::mem::replace(&mut on, *hwnd) != *hwnd {
                painter = intro::Painter::default();
            }
            let (t, first) = intro::begin();
            let picture = painter.frame(window.inner_size().into(), t, intro::leaving(), true);
            horizon_threads::boot_paint::paint(*hwnd, picture.pixels, picture.at, picture.size);
            if first {
                horizon_client::ui_theme::boot_sound(volume, &root, &device);
            }
        }
        if frames > 0 {
            longest = longest.max(last.elapsed());
        }
        (frames, last) = (frames + 1, Instant::now());
        // On the screen's own beat, or by the clock where Windows doesn't tell it.
        while began.elapsed() < FRAME {
            let waited = Instant::now();
            if !horizon_threads::boot_paint::wait_shown()
                || waited.elapsed() < Duration::from_micros(500)
            {
                std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
            }
        }
    }
    log::info!(
        "Majestic: the boot animation showed {frames} frames in {} ms, at most {} ms apart",
        from.elapsed().as_millis(),
        longest.as_millis()
    );
}

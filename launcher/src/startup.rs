use super::*;

// Windows' process-entry stack is only 1 MiB. Keep the entire launcher, including CLI
// dispatch, on an explicitly sized stack instead of constructing startup frames there.
// GPUI initializes OLE, creates windows and pumps their messages on this same thread:
// no COM or GUI state is constructed on the entry thread that waits for it.
// 16 MiB is a generous reserve, sixteen times the 1 MiB default that the startup regression
// test constrains the entry thread to; Windows commits a thread stack only as it grows.
#[cfg(windows)]
pub(super) fn run() {
    let launcher = std::thread::Builder::new()
        .name("launcher".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(run_launcher)
        .unwrap_or_else(|error| {
            eprintln!(
                "{}",
                trf(
                    "Could not start the launcher: {error}",
                    &[("error", &error.to_string())],
                )
            );
            std::process::exit(1);
        });
    if let Err(payload) = launcher.join() {
        std::panic::resume_unwind(payload);
    }
}

// In particular, AppKit must stay on macOS's original main thread.
#[cfg(not(windows))]
pub(super) fn run() {
    run_launcher();
}

/// The bundled faces, which every window of the launcher's sets its text in.
pub(super) fn add_fonts(cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            Cow::Borrowed(majestic_theme::fonts::GEIST_MONO),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_REGULAR),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_MEDIUM),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_SEMIBOLD),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_BOLD),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_DISPLAY_BOLD),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_DISPLAY_SEMIBOLD),
            Cow::Borrowed(majestic_theme::fonts::BRICOLAGE_HEADING_SEMIBOLD),
            Cow::Borrowed(majestic_theme::fonts::GEIST_REGULAR),
            Cow::Borrowed(majestic_theme::fonts::GEIST_MEDIUM),
            Cow::Borrowed(majestic_theme::fonts::GEIST_SEMIBOLD),
        ])
        .expect("bundled fonts");
    // Majestic Launcher's faces: Chakra Petch and Outfit (SIL OFL 1.1).
    cx.text_system()
        .add_fonts(
            majestic::recursos::FUENTES
                .iter()
                .map(|f| Cow::Borrowed(*f))
                .collect(),
        )
        .expect("Majestic Launcher's fonts");
}

fn run_launcher() {
    // First, before any other thread reads the environment.
    majestic_launcher::update_handoff::take_min_restarted_env();
    majestic_platform::mod_package::holder::retain_capability();
    if let Some(code) = native_mods::internals_rustc_wrapper() {
        std::process::exit(code);
    }
    if let Err(error) = console::attach_for_cli() {
        eprintln!(
            "{}",
            trf(
                "Could not restore the launcher's terminal streams: {error}",
                &[("error", &error.to_string())],
            )
        );
        std::process::exit(1);
    }
    // Windows setup: `setup --quiet` / `uninstall --quiet` run here without a window, and never
    // reach the CLI parser below (so neither the MCP tools nor the completions list them).
    #[cfg(windows)]
    if let Some(code) = majestic_launcher::installer::run_quiet() {
        std::process::exit(code);
    }
    if let Some(worker) = majestic_launcher::relocation::Worker::from_args() {
        let code = if worker.restarts() {
            move_window::run(worker)
        } else {
            worker.run_and_finish(|_| {}, &std::sync::atomic::AtomicBool::new(false))
        };
        std::process::exit(code);
    }
    // A broken location must still open a window: startup() falls back to the default
    // folders and records the error, which Settings shows with Retry and Use the default folder.
    // It keeps the migration lease for the life of the process.
    let _location_error = majestic_launcher::data_location::startup();
    perf::process_started();
    backend::exe_path();
    if let Some(code) = majestic_launcher::update_handoff::run() {
        std::process::exit(code);
    }
    #[cfg(windows)]
    backend::remove_replaced_binaries();
    backend::cleanup_launcher_updates();
    // What the launcher downloads goes through the player's proxy, if they set one: the parts
    // that build their own agents (`majestic-port-pack`) are told before anything starts.
    majestic_launcher::proxy::announce(majestic_launcher::backend::Settings::load().proxy);
    // The setup wizard and `majestic-launcher.exe uninstall` (what Control Panel runs) are windows,
    // not CLI commands: asked of the CLI parser first, `uninstall` was refused as an unknown
    // subcommand, with the error going to the console that Control Panel's start doesn't have.
    #[cfg(windows)]
    let setup_window = majestic_launcher::installer::window_mode();
    #[cfg(not(windows))]
    let setup_window: Option<majestic_launcher::setup_args::Mode> = None;
    if setup_window.is_none() {
        if let Some(code) = cli::run() {
            std::process::exit(code);
        }
    }
    // The GPU's texture limit, which caps the pictures made from disk (`picture_cache`).
    majestic_launcher::pictures::probe_gpu_limit();
    gpui_platform::application()
        .with_assets(blocks::Assets)
        // `move`: the closure owns `setup_window`; `run` wants it to outlive this frame.
        .run(move |cx: &mut App| {
            add_fonts(cx);
            cx.bind_keys(key_bindings());
            cx.on_action(|_: &Quit, cx| shut_down(cx));
            // The key press is being handled inside the window, so the window can only be
            // removed once that update has finished.
            cx.on_action(|_: &CloseWindow, cx| {
                cx.defer(|cx| {
                    for window in cx.windows() {
                        let _ = window.update(cx, |_, window, _| window.remove_window());
                    }
                })
            });
            cx.set_menus(menus());
            // The setup exe (and `majestic-launcher.exe uninstall`) opens its own window instead.
            #[cfg(windows)]
            if let Some(mode) = setup_window {
                setup_page::open(mode, cx);
                return;
            }
            #[cfg(not(windows))]
            let _ = setup_window;
            // Majestic Launcher's design is drawn for 1280×800, but a laptop's 1080p screen at
            // 150 % (the usual Windows scale) leaves about 1280×680 above the taskbar: the window
            // takes at most 94 % of the screen's usable area, centred in it, so JUGAR's bar is
            // never under the taskbar.
            let (ancho, alto) = if majestic::activo() {
                (1280., 800.)
            } else {
                (1180., 760.)
            };
            let bounds = match cx.primary_display().map(|d| d.visible_bounds()) {
                Some(util) => {
                    let tam = size(
                        px(ancho).min(util.size.width * 0.94),
                        px(alto).min(util.size.height * 0.94),
                    );
                    Bounds {
                        origin: util.origin
                            + gpui::point(
                                (util.size.width - tam.width) / 2.,
                                (util.size.height - tam.height) / 2.,
                            ),
                        size: tam,
                    }
                }
                None => Bounds::centered(None, size(px(ancho), px(alto)), cx),
            };
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(if majestic::activo() {
                        size(px(960.), px(600.))
                    } else {
                        size(px(960.), px(600.))
                    }),
                    titlebar: Some(titlebar::options()),
                    #[cfg(target_os = "linux")]
                    window_decorations: Some(gpui::WindowDecorations::Client),
                    app_id: Some("majestic-launcher".into()),
                    // GPUI draws a window without focus at most every 33 ms to save energy. A
                    // benchmark's window often starts without it (KDE keeps focus from windows
                    // a background process opens), and it measures drawing, not that limit.
                    inactive_frame_interval: if perf::Bench::wanted() {
                        None
                    } else {
                        WindowOptions::default().inactive_frame_interval
                    },
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| crate::window_root::Shell::new(window, cx)),
            )
            .expect("window");
            cx.on_window_closed(|cx, _| shut_down(cx)).detach();
            cx.activate(true);
        });
}

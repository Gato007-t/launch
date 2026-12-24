//! The window's root: what is behind the launcher (the sunset scene or a theme's painted sky,
//! Hypr Neon's rain, the dimming away from Home) and the launcher over it, as two sibling views.
//! A view's frame dirties the views it sits in, so a drifting sky inside the launcher drew the
//! whole launcher again on every sky frame. As siblings, a sky frame draws the sky and this thin
//! root; the launcher is drawn from its last frame (GPUI Fast retains views).
use crate::{rain, scene, sky, Launcher};
use gpui::{div, prelude::*, Context, Entity, Hsla, IntoElement, Render, Window};

/// What is behind the launcher, as its last frame asked for.
#[derive(Clone, Copy, PartialEq)]
pub struct Back {
    /// Behind everything, where the sky leaves gaps.
    pub side: Hsla,
    /// The sunset scene (the glass look's own) rather than a theme's sky.
    pub sunset: bool,
    pub rains: bool,
    /// The sunset dimmed behind the work, away from Home.
    pub dim: bool,
    /// Majestic Launcher's own background, instead of all of the above.
    pub majestic: Option<Fondo>,
    /// The scene the player keeps behind Majestic Launcher; without one they take turns.
    pub scene: Option<usize>,
}

/// What Majestic Launcher shows behind itself.
#[derive(Clone, Copy, PartialEq)]
pub enum Fondo {
    /// The scene as it is (Home and signing in).
    Inicio,
    /// The same scene almost dark, behind the work screens.
    Trabajo,
}

pub struct Backdrop {
    back: Option<Back>,
    scene: Entity<scene::Scene>,
    sky: Entity<sky::SkyView>,
    rain: Entity<rain::Rain>,
    pub(crate) pase: crate::majestic::Pase,
}

impl Backdrop {
    pub fn new(
        scene: Entity<scene::Scene>,
        sky: Entity<sky::SkyView>,
        rain: Entity<rain::Rain>,
    ) -> Self {
        Self {
            back: None,
            scene,
            sky,
            rain,
            pase: Default::default(),
        }
    }

    /// What Majestic Launcher shows now, and the scene the player keeps.
    pub(crate) fn a_la_vista(&self) -> (Option<Fondo>, Option<usize>) {
        self.back.map_or((None, None), |b| (b.majestic, b.scene))
    }

    /// Called from the launcher's frame: draws again only when something changed.
    pub fn set(&mut self, back: Back, cx: &mut Context<Self>) {
        if self.back != Some(back) {
            self.back = Some(back);
            cx.notify();
        }
    }
}

impl Render for Backdrop {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut back = div().absolute().top_0().left_0().size_full();
        let Some(b) = self.back else {
            return back;
        };
        back = back.bg(b.side);
        if let Some(fondo) = b.majestic {
            return back.child(self.pase.dibujar(fondo, b.scene, window, cx));
        }
        back = if b.sunset {
            back.child(self.scene.clone())
        } else {
            back.child(self.sky.clone())
        };
        back.when(b.rains, |d| d.child(self.rain.clone()))
            .when(b.dim, |d| {
                d.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .bg(gpui::black().opacity(0.38)),
                )
            })
    }
}

pub struct Shell {
    backdrop: Entity<Backdrop>,
    launcher: Entity<Launcher>,
}

impl Shell {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let launcher = cx.new(|cx| Launcher::new(window, cx));
        let backdrop = launcher.read(cx).backdrop.clone();
        Self { backdrop, launcher }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .child(self.backdrop.clone())
            .child(self.launcher.clone())
    }
}

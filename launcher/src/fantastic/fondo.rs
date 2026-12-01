//! Lo que hay detrás del launcher: el paisaje de Navidad (sin los castillos con banderas) con su
//! nieve, o el mismo paisaje desenfocado y oscuro detrás de las pantallas de trabajo. Lo dibuja
//! `window_root::Backdrop`, una vista hermana del launcher: cada copo que cae vuelve a dibujar
//! solo el fondo, no las pantallas.
use super::estilo::*;
use crate::window_root::Fondo;
use gpui::{div, prelude::*, px, relative, Animation, AnimationExt, AnyElement, Div, ElementId};
use std::time::Duration;

pub(crate) fn fondo(fondo: Fondo) -> Div {
    match fondo {
        Fondo::Borroso => fondo_borroso(),
        Fondo::Escena { nieve } => div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            .bg(c(FONDO))
            .child(
                imagen("navidad-recorte.webp")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .when(nieve, |d| d.children(copos())),
    }
}

/// Cuarenta copos, siempre en los mismos sitios (un generador fijo), cada uno a su ritmo.
fn copos() -> Vec<AnyElement> {
    let mut semilla: u32 = 11;
    let mut azar = move || {
        semilla = (semilla.wrapping_mul(9301).wrapping_add(49297)) % 233280;
        semilla as f32 / 233280.
    };
    (0..40)
        .map(|i| {
            let x = azar();
            let tam = 1.5 + azar() * 3.2;
            let alfa = 0.3 + azar() * 0.5;
            let dura = 12. + azar() * 14.;
            let fase = azar();
            div()
                .absolute()
                .left(relative(x))
                .top(px(-12.))
                .size(px(tam))
                .rounded_full()
                .bg(ca(0xffffff, alfa))
                .with_animation(
                    ElementId::named_usize("copo", i),
                    Animation::new(Duration::from_secs_f32(dura)).repeat(),
                    move |copo, t| {
                        let t = (t + fase) % 1.;
                        copo.top(px(-12. + t * 1100.))
                            .ml(px((t * std::f32::consts::TAU).sin() * 14.))
                    },
                )
                .into_any_element()
        })
        .collect()
}

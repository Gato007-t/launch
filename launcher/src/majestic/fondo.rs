//! Lo que hay detrás del launcher: la noche negra y violeta con las V de la M
//! (`assets/majestic/img/fondo.webp`), tal cual en Inicio y más oscura detrás de las pantallas de
//! trabajo. Lo dibuja `window_root::Backdrop`, una vista hermana del launcher.
use super::estilo::*;
use crate::window_root::Fondo;
use gpui::{div, prelude::*, Div, ObjectFit};

pub(crate) fn fondo(fondo: Fondo) -> Div {
    let velo = match fondo {
        Fondo::Inicio => 0.,
        Fondo::Trabajo => 0.42,
    };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .overflow_hidden()
        .bg(c(FONDO))
        .child(
            imagen("fondo.webp")
                .object_fit(ObjectFit::Cover)
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .bg(ca(FONDO, velo)),
        )
}

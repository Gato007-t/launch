//! La barra de arriba, en todas las pantallas: la M y el nombre (se arrastra para mover la ventana),
//! las secciones, JUGAR cuando no se está en Inicio, tu cuenta y los botones de la ventana.
use super::*;

/// Lo que cabe en la barra.
#[derive(Debug, PartialEq)]
struct Reparto {
    /// El nombre junto a la M del logo.
    palabra: bool,
    /// El nombre de la cuenta junto a su cara.
    nombre: bool,
    /// Entre sección y sección.
    hueco: f32,
}

/// Lo que ocupa siempre la barra: el logo, las letras de las siete secciones, el aire que las separa
/// de lo de la derecha, la cara de la cuenta y los tres botones de la ventana.
const SIEMPRE: f32 = 102. + 384. + 24. + 58. + 138.;

/// En una ventana estrecha se van, por este orden, la palabra del logo y el nombre de la cuenta, y
/// las secciones se juntan: nada pisa a nada. `mas`: lo que ocupan JUGAR y la campana, si están.
fn reparto(ancho: f32, mas: f32, letras: usize) -> Reparto {
    let libre = ancho - SIEMPRE - mas;
    let (palabra, nombre) = (154., 10. + (letras as f32 * 8.6).min(150.));
    let entre = |pone: f32| (libre - pone) / 6.;
    let con_nombre = entre(nombre) >= 18.;
    let con_palabra = con_nombre && entre(nombre + palabra) >= 20.;
    let puesto = if con_nombre { nombre } else { 0. } + if con_palabra { palabra } else { 0. };
    Reparto {
        palabra: con_palabra,
        nombre: con_nombre,
        hueco: entre(puesto).clamp(10., 30.),
    }
}

impl Launcher {
    pub(super) fn majestic_barra(&mut self, ancho: f32, cx: &mut Context<Self>) -> Div {
        let actual = self.majestic.pagina;
        let cuenta = self.majestic_cuenta();
        let jugar_ancho = if ancho >= 1360. { 176. } else { 148. };
        let Reparto {
            palabra: con_palabra,
            nombre: con_nombre,
            hueco,
        } = reparto(
            ancho,
            if actual == Pagina::Inicio {
                0.
            } else {
                jugar_ancho + 14.
            } + if self.majestic_hay_nuevo() { 48. } else { 0. },
            cuenta.as_ref().map_or(10, |(n, _)| n.chars().count()),
        );
        let marca = ventana::arrastre(
            div()
                .id("barra-marca")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(12.))
                .h_full()
                .pl(px(32.))
                .pr(px(if con_palabra { 44. } else { 26. })),
        )
        .child(imagen("logo-m.png").flex_none().w(px(44.)).h(px(28.)))
        .children(
            con_palabra.then(|| imagen("marca-texto.png").flex_none().w(px(124.)).h(px(10.))),
        );

        let mut secciones = div().flex().flex_none().h_full().gap(px(hueco));
        for pagina in Pagina::TODAS {
            let on = pagina == actual;
            secciones = secciones.child(
                div()
                    .id(SharedString::from(format!("barra-{}", pagina.icono())))
                    .relative()
                    .flex()
                    .items_center()
                    .h_full()
                    .cursor_pointer()
                    .group("seccion")
                    .children(on.then(|| {
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(3.))
                            .bg(c(VIOLETA))
                    }))
                    .child(
                        texto(
                            15.,
                            if on {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            },
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .whitespace_nowrap()
                        .group_hover("seccion", |s| s.text_color(c(0xffffff)))
                        .child(pagina.nombre()),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic_ir(pagina);
                        cx.notify();
                    })),
            );
        }

        // JUGAR en pequeño, en las pantallas que no lo tienen en grande.
        let jugar = (actual != Pagina::Inicio).then(|| {
            div()
                .flex_none()
                .w(px(jugar_ancho))
                .mr(px(14.))
                .child(self.majestic_boton_jugar("barra-jugar", 42., cx))
        });

        // Hay una versión nueva: una campana que abre las novedades.
        let campana = self.majestic_hay_nuevo().then(|| {
            corte_vivo(
                div()
                    .id("barra-novedades")
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(42.))
                    .mr(px(6.))
                    .cursor_pointer(),
                8.,
                ca(0xffffff, 0.),
                ca(0xffffff, 0.08),
            )
            .child(
                div()
                    .relative()
                    .child(icono("campana", 19., c(TINTA)))
                    .child(
                        div()
                            .absolute()
                            .right(px(-4.))
                            .top(px(-4.))
                            .child(punto(VIOLETA)),
                    ),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.majestic.novedades.panel = Some(novedades::Panel::Nuevo);
                cx.notify();
            }))
        });

        // Tu cuenta: lleva a Ajustes. El punto dice cómo está; con el ratón encima, en palabras.
        // Sin la app de Microsoft de Majestic Launcher, una cuenta guardada no puede renovar su
        // sesión, que dura 24 horas: se dice, en vez de «En línea».
        let sin_app = horizon_launcher::account::client_id().is_none();
        let (nombre, color) = match (&cuenta, self.client.is_some()) {
            (Some((n, _)), true) => (n.clone(), VERDE),
            (Some((n, _)), false) if sin_app => (n.clone(), AMBAR),
            (Some((n, _)), false) => (n.clone(), VERDE),
            (None, _) => ("Sin cuenta".to_string(), TENUE),
        };
        let tu_cuenta = corte_vivo(
            div()
                .id("barra-cuenta")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(10.))
                .h(px(48.))
                .px(px(10.))
                .mr(px(8.))
                .cursor_pointer(),
            8.,
            ca(0xffffff, 0.),
            ca(0xffffff, 0.08),
        )
        .child(
            div()
                .relative()
                .flex_none()
                .size(px(30.))
                .child(self.majestic_cabeza(30.))
                .child(
                    div()
                        .absolute()
                        .right(px(-4.))
                        .bottom(px(-4.))
                        .child(punto(color)),
                ),
        )
        .children(con_nombre.then(|| {
            texto(15., FontWeight::SEMIBOLD, c(TINTA))
                .max_w(px(150.))
                .truncate()
                .child(nombre)
        }))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.majestic.ajustes = 0;
            this.majestic_ir(Pagina::Ajustes);
            cx.notify();
        }));

        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(px(ALTO_TITULO))
            .bg(ca(FONDO, 0.72))
            .child(marca)
            .child(secciones)
            .child(ventana::arrastre(
                div().id("barra-arrastre").flex_1().min_w_0().h_full(),
            ))
            .children(jugar)
            .children(campana)
            .child(tu_cuenta)
            .child(ventana::controles())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_fits_every_window() {
        for ancho in (980..2600).step_by(20) {
            for mas in [0., 162., 210.] {
                for letras in [3, 10, 16] {
                    let r = reparto(ancho as f32, mas, letras);
                    let nombre = 10. + (letras as f32 * 8.6).min(150.);
                    let usado = SIEMPRE
                        + mas
                        + r.hueco * 6.
                        + if r.nombre { nombre } else { 0. }
                        + if r.palabra { 154. } else { 0. };
                    assert!(
                        usado <= ancho as f32 + 0.5,
                        "{ancho} {mas} {letras}: {r:?} {usado}"
                    );
                }
            }
        }
        // En la ventana de siempre, con todo.
        assert_eq!(reparto(1280., 0., 10).hueco, 30.);
        assert!(reparto(1280., 162., 10).palabra);
    }
}

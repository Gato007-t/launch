//! Inicio: el paisaje de Navidad entero (detrás, con su nieve), el nombre del servidor y sus
//! datos de verdad, y las novedades. Sin cosas de la tienda.
use super::*;

const NOVEDADES: [(&str, u32, &str, &str); 3] = [
    (
        "luna",
        0xff8f8a,
        "Luna de Sangre",
        "Cada 30 noches, si hay 4 jugadores conectados: élites y campeones.",
    ),
    (
        "fuego",
        0xffb066,
        "El Eclipse de Ascuas",
        "El Umbral se abre y con él, por fin, el Nether.",
    ),
    (
        "escudo",
        0x8fc3ff,
        "Clanes",
        "Guerras, alianzas y el banco del clan.",
    ),
];

impl Launcher {
    pub(super) fn fantastic_inicio(&mut self, cx: &mut Context<Self>) -> Div {
        let servidor = self.fantastic.servidor.dato.clone();
        let sin_red = self.fantastic.servidor.error.is_some() && servidor.is_none();
        let (jugadores, maximo) = match &servidor {
            Some(s) => (
                s.en_linea.map_or("—".to_string(), |n| n.to_string()),
                s.maximo.map_or("—".to_string(), |n| n.to_string()),
            ),
            None => ("—".to_string(), "—".to_string()),
        };
        let dato = |valor: String, nombre: &str, punto_verde: bool| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .when(punto_verde, |d| d.child(punto(VERDE_AGUA)))
                        .child(titular(22., c(0xffffff)).child(valor)),
                )
                .child(
                    texto(11., FontWeight::EXTRA_BOLD, c(SUAVE))
                        .child(espaciado(&nombre.to_uppercase())),
                )
        };
        let heroe = div()
            .flex()
            .flex_col()
            .gap(px(18.))
            .max_w(px(600.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(rombo(7., c(ORO)))
                    .child(
                        texto(11.5, FontWeight::EXTRA_BOLD, c(ORO))
                            .child(espaciado("SERVIDOR OFICIAL · TEMPORADA DE NAVIDAD")),
                    ),
            )
            .child(
                div()
                    .font_family(UNBOUNDED)
                    .font_weight(FontWeight::EXTRA_BOLD)
                    .text_size(px(68.))
                    .line_height(px(66.))
                    .text_color(c(0xffffff))
                    .child(div().child("Tierras"))
                    .child(div().child("Fantásticas")),
            )
            .child(
                texto(17., FontWeight::NORMAL, c(0xd5dbe5))
                    .max_w(px(470.))
                    .line_height(px(26.))
                    .child(if sin_red {
                        "Estás sin conexión: puedes jugar en tus mundos de un jugador mientras vuelve internet."
                    } else {
                        "Jefes de incursión, clanes, eventos de temporada y el casino. Tu reino te espera."
                    }),
            )
            .child(
                div()
                    .mt(px(14.))
                    .flex()
                    .items_stretch()
                    .child(div().pr(px(28.)).child(dato(jugadores, "Jugadores en línea", true)))
                    .child(
                        div()
                            .px(px(28.))
                            .border_l_1()
                            .border_color(ca(0xffffff, 0.16))
                            .child(dato(maximo, "Plazas", false)),
                    )
                    .child(
                        div()
                            .pl(px(28.))
                            .border_l_1()
                            .border_color(ca(0xffffff, 0.16))
                            .child(dato("26.3".into(), "Versión", false)),
                    ),
            );
        let mut novedades = marco()
            .w(px(372.))
            .flex_none()
            .px(px(22.))
            .pt(px(22.))
            .pb(px(12.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(titulo("Novedades").mb(px(6.)));
        for (i, (icono_nombre, color, nombre, detalle)) in NOVEDADES.into_iter().enumerate() {
            if i > 0 {
                novedades = novedades.child(div().h(px(1.)).bg(ca(0xffffff, 0.07)));
            }
            novedades = novedades.child(
                div()
                    .id(ElementId::named_usize("novedad", i))
                    .flex()
                    .gap(px(14.))
                    .mx(px(-10.))
                    .px(px(10.))
                    .py(px(12.))
                    .cursor_pointer()
                    .hover(|s| s.bg(ca(0xffffff, 0.04)))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(40.))
                            .bg(ca(color, 0.08))
                            .border_1()
                            .border_color(ca(color, 0.35))
                            .child(icono(icono_nombre, 19., c(color))),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(texto(15., FontWeight::EXTRA_BOLD, c(TINTA)).child(nombre))
                            .child(
                                texto(13., FontWeight::NORMAL, c(SUAVE))
                                    .line_height(px(19.))
                                    .child(detalle),
                            ),
                    )
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.fantastic_ir(Pagina::Servidor);
                        cx.notify();
                    })),
            );
        }
        div()
            .relative()
            .size_full()
            // El velo: oscuro a la izquierda (donde va el texto) y abajo (donde va la barra).
            .child(
                div()
                    .absolute()
                    .top(px(-ALTO_NAV))
                    .bottom(px(-ALTO_DOCK))
                    .left_0()
                    .w(relative(0.72))
                    .bg(horizontal(ca(0x04070e, 0.94), ca(0x04070e, 0.))),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-ALTO_DOCK))
                    .h(relative(0.55))
                    .bg(vertical(ca(0x04070e, 0.), ca(0x04070e, 0.92))),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(64.))
                    .right(px(64.))
                    .pb(px(46.))
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(px(48.))
                    .child(heroe)
                    .child(novedades),
            )
    }
}

//! La barra lateral, en todas las pantallas: la M y el nombre arriba (se arrastra para mover la
//! ventana), las secciones, el bloque de JUGAR con la versión y, abajo del todo, tu cuenta.
use super::*;

impl Launcher {
    pub(super) fn majestic_barra(&mut self, cx: &mut Context<Self>) -> Div {
        let actual = self.majestic.pagina;
        let marca = ventana::arrastre(
            div()
                .id("barra-marca")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(12.))
                .h(px(86.))
                .px(px(22.)),
        )
        .child(imagen("logo-m.png").w(px(46.)).h(px(30.)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(5.))
                .child(imagen("marca-texto.png").w(px(122.)).h(px(10.)))
                .child(texto(9.5, FontWeight::BOLD, c(LILA)).child(espaciado("LAUNCHER"))),
        );

        let mut secciones = div().flex().flex_col().gap(px(4.)).px(px(14.));
        for pagina in Pagina::TODAS {
            let on = pagina == actual;
            secciones = secciones.child(
                div()
                    .id(SharedString::from(format!("barra-{}", pagina.icono())))
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(13.))
                    .h(px(44.))
                    .px(px(14.))
                    .rounded(px(12.))
                    .cursor_pointer()
                    .when(on, |d| {
                        d.bg(degradado_suave(0.24))
                            .border_1()
                            .border_color(ca(VIOLETA, 0.38))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(-1.))
                                    .top(px(11.))
                                    .w(px(3.))
                                    .h(px(20.))
                                    .rounded_full()
                                    .bg(degradado()),
                            )
                    })
                    .when(!on, |d| d.hover(|s| s.bg(ca(0xffffff, 0.05))))
                    .child(icono(
                        pagina.icono(),
                        19.,
                        if on { c(0xffffff) } else { c(TENUE) },
                    ))
                    .child(
                        texto(
                            14.5,
                            if on {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            },
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .child(pagina.nombre()),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic_ir(pagina);
                        cx.notify();
                    })),
            );
        }

        // JUGAR, con la versión encima.
        let (version, estado) = self.majestic_version_actual();
        let jugar = self.majestic_boton_jugar("barra-jugar", 52., cx);
        let debajo = self.majestic_debajo_jugar(cx);
        let bloque_jugar = tarjeta()
            .mx(px(14.))
            .p(px(14.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .id("barra-version")
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .cursor_pointer()
                    .child(hueco_icono("cubo", 34., VIOLETA))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                texto(13., FontWeight::SEMIBOLD, c(TINTA))
                                    .truncate()
                                    .child(version),
                            )
                            .child(texto(11.5, FontWeight::MEDIUM, c(TENUE)).child(estado)),
                    )
                    .child(icono("chevron", 13., c(TENUE)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic_ir(Pagina::Instalaciones);
                        cx.notify();
                    })),
            )
            .child(jugar)
            .children(debajo.map(|d| div().flex().justify_center().child(d)));

        // Tu cuenta. Sin la app de Microsoft de Majestic Launcher, una cuenta guardada no puede
        // renovar su sesión, que dura 24 horas: se dice, en vez de «En línea».
        let cuenta = self.majestic_cuenta();
        let jugando = self.client.is_some();
        let sin_app = majestic_launcher::account::client_id().is_none();
        let (nombre, estado, color) = match (&cuenta, jugando) {
            (Some((n, _)), true) => (n.clone(), "Jugando ahora", VERDE),
            (Some((n, _)), false) if sin_app => (n.clone(), "Sesión sin renovar", AMBAR),
            (Some((n, _)), false) => (n.clone(), "En línea", VERDE),
            (None, _) => ("Sin cuenta".to_string(), "Juegas sin conexión", TENUE),
        };
        let tu_cuenta = div()
            .id("barra-cuenta")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(11.))
            .mx(px(14.))
            .px(px(10.))
            .py(px(9.))
            .rounded(px(12.))
            .cursor_pointer()
            .hover(|s| s.bg(ca(0xffffff, 0.05)))
            .child(
                div()
                    .flex_none()
                    .size(px(36.))
                    .rounded(px(9.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(ca(0xffffff, 0.12))
                    .child(self.majestic_cabeza(36.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        texto(14., FontWeight::SEMIBOLD, c(TINTA))
                            .truncate()
                            .child(nombre),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(punto(color))
                            .child(texto(11.5, FontWeight::MEDIUM, c(SUAVE)).child(estado)),
                    ),
            )
            .child(icono("chevron", 13., c(TENUE)))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.majestic.ajustes = 0;
                this.majestic_ir(Pagina::Ajustes);
                cx.notify();
            }));

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(ANCHO_BARRA))
            .h_full()
            .pb(px(14.))
            .bg(vertical(ca(PANEL, 0.82), ca(FONDO, 0.9)))
            .border_r_1()
            .border_color(ca(0xffffff, 0.06))
            .child(marca)
            .child(
                div()
                    .px(px(28.))
                    .pb(px(10.))
                    .child(texto(10.5, FontWeight::BOLD, c(TENUE)).child(espaciado("MENÚ"))),
            )
            .child(secciones)
            .child(div().flex_1())
            .child(bloque_jugar)
            .child(div().h(px(10.)))
            .child(tu_cuenta)
    }
}

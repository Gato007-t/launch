//! Inicio: el logo de Majestic en grande con su resplandor, JUGAR, lo que juegas ahora y los
//! accesos a lo que más se usa (shaders, mods y skins).
use super::*;

/// Los accesos de abajo: icono, nombre, detalle, a qué pantalla llevan y qué pestaña de Mods.
const ACCESOS: [(&str, &str, &str, Pagina, usize); 3] = [
    (
        "rayo",
        "Shaders",
        "Photon, Complementary, BSL y más, probados en Majestic.",
        Pagina::Mods,
        1,
    ),
    (
        "pieza",
        "Mods de Majestic",
        "Añade, enciende o quita los mods de tu instalación.",
        Pagina::Mods,
        0,
    ),
    (
        "camiseta",
        "Skins",
        "Sube tu skin y póntela en tu cuenta de Minecraft.",
        Pagina::Skins,
        0,
    ),
];

impl Launcher {
    pub(super) fn majestic_inicio(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let (version, estado) = self.majestic_version_actual();
        let jugar = self.majestic_boton_jugar("inicio-jugar", 60., cx);
        let debajo = self.majestic_debajo_jugar(cx);
        let cuenta = self.majestic_cuenta();
        let instalacion = self
            .selected_instance()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "Majestic".into());
        let jugado = self.selected_instance().map(|i| i.played);

        let heroe = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(22.))
            .child(
                div()
                    .relative()
                    .w(px(364.))
                    .h(px(150.))
                    .child(
                        imagen("brillo.png")
                            .absolute()
                            .top(px(-100.))
                            .left(px(-50.))
                            .w(px(464.))
                            .h(px(350.))
                            .opacity(0.55),
                    )
                    .child(
                        imagen("logo-completo.png")
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(364.))
                            .h(px(150.)),
                    ),
            )
            .child(
                texto(17., FontWeight::NORMAL, c(SUAVE))
                    .max_w(px(500.))
                    .line_height(px(26.))
                    .child(format!(
                        "Minecraft: Java Edition {} reescrito en Rust. Tus mundos, tus \
                         shaders y tus mods, en un launcher a tu medida.",
                        horizon_platform::version::VANILLA_VERSION
                    )),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .child(div().w(px(300.)).child(jugar))
                    .child(
                        boton("inicio-instalaciones", Tono::Secundario, Tam::Grande)
                            .h(px(60.))
                            .rounded(px(14.))
                            .child(icono("cubo", 18., c(TINTA)))
                            .child("Instalaciones")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.majestic_ir(Pagina::Instalaciones);
                                cx.notify();
                            })),
                    ),
            )
            .children(debajo.map(|d| div().pl(px(4.)).child(d)));

        // Lo que juegas: versión, instalación y cuenta.
        let dato = |etiqueta_texto: &str, valor: String, detalle: String| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(etiqueta(etiqueta_texto))
                .child(titular(18., c(TINTA)).truncate().child(valor))
                .child(
                    texto(13., FontWeight::NORMAL, c(TENUE))
                        .truncate()
                        .child(detalle),
                )
        };
        let horas = jugado
            .filter(|d| !d.is_zero())
            .map(|d| {
                let h = d.as_secs() / 3600;
                if h == 0 {
                    format!("{} min jugados", d.as_secs() / 60)
                } else {
                    format!("{h} h jugadas")
                }
            })
            .unwrap_or_else(|| "aún sin jugar".into());
        let datos = tarjeta()
            .flex()
            .items_center()
            .gap(px(24.))
            .px(px(24.))
            .py(px(20.))
            .child(dato("Versión", version, estado))
            .child(separador(44.))
            .child(dato("Instalación", instalacion, horas))
            .child(separador(44.))
            .child(dato(
                "Cuenta",
                cuenta
                    .as_ref()
                    .map(|(n, _)| n.clone())
                    .unwrap_or_else(|| "Sin cuenta".into()),
                if cuenta.is_some() {
                    "Microsoft".into()
                } else {
                    "juegas sin conexión".into()
                },
            ));

        let mut accesos = div().flex().gap(px(16.));
        for (i, (icono_nombre, nombre, detalle, pagina, pestana)) in ACCESOS.into_iter().enumerate()
        {
            accesos = accesos.child(
                tarjeta()
                    .id(ElementId::named_usize("inicio-acceso", i))
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .p(px(20.))
                    .cursor_pointer()
                    .hover(|s| s.border_color(ca(VIOLETA, 0.45)).bg(degradado_suave(0.12)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(hueco_icono(icono_nombre, 42., VIOLETA))
                            .child(icono("flecha", 16., c(TENUE))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(titular(17., c(TINTA)).child(nombre))
                            .child(
                                texto(13., FontWeight::NORMAL, c(SUAVE))
                                    .line_height(px(19.))
                                    .child(detalle),
                            ),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if pagina == Pagina::Mods {
                            this.majestic.mods_tipo = pestana;
                        }
                        this.majestic_ir(pagina);
                        cx.notify();
                    })),
            );
        }

        cuerpo("pantalla-inicio")
            .pt(px(16.))
            .gap(px(22.))
            .child(heroe)
            .child(div().flex_1().min_h(px(8.)))
            .child(datos)
            .child(accesos)
    }
}

//! Tienda: las crates y los rangos de la web, con sus precios e imágenes de verdad. Se paga en la
//! web (Comprar abre esa crate con su ventana de pago), así que lo comprado llega igual que allí.
use super::*;

impl Launcher {
    pub(super) fn fantastic_tienda(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let derecha = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                boton("tienda-compras", NOCHE, Tam::Chico)
                    .child(icono("bolsa", 15., c(NOCHE.letra)))
                    .child("Mis compras")
                    .on_click(abrir(format!("{}/cuenta.html", web::WEB))),
            )
            .child(
                boton("tienda-web", NOCHE, Tam::Chico)
                    .child(icono("globo", 15., c(NOCHE.letra)))
                    .child("Abrir la web")
                    .on_click(abrir(format!("{}/tienda.html", web::WEB))),
            );
        let cabecera = Self::fantastic_cabecera(
            "Tienda",
            "La de la web de Tierras Fantásticas: se paga allí y llega al servidor.".into(),
            Some(derecha),
        );
        let mut pagina = cuerpo("pantalla-tienda").child(cabecera);
        let pedido = &self.fantastic.tienda;
        let Some(productos) = pedido.dato.clone().filter(|p| !p.is_empty()) else {
            let error = pedido.error.clone();
            return pagina.child(marco().p(px(28.)).child(
                texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(match error {
                    Some(e) => format!("No se pudo abrir la tienda: {e}"),
                    None => "Cargando la tienda…".into(),
                }),
            ));
        };
        let crates: Vec<&web::Producto> = productos
            .iter()
            .filter(|p| p.categoria == "crates")
            .collect();
        let rangos: Vec<&web::Producto> = productos
            .iter()
            .filter(|p| p.categoria == "rangos")
            .collect();

        // La destacada: la crate más cara (la Draco Imperial, si está).
        if let Some(d) = crates
            .iter()
            .find(|p| p.id == "crate-drakegoat")
            .or_else(|| crates.iter().max_by_key(|p| p.precio))
        {
            let d = (*d).clone();
            pagina =
                pagina.child(
                    marco()
                        .flex_shrink_0()
                        .h(px(200.))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .bg(horizontal(ca(0x2a2008, 0.95), ca(0x0a0f19, 0.9)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .pl(px(30.))
                                .flex()
                                .flex_col()
                                .gap(px(12.))
                                .child(div().flex().gap(px(8.)).child(sello("Destacada", ORO)))
                                .child(titular(30., c(0xffffff)).child(d.nombre.clone()))
                                .child(
                                    texto(14., FontWeight::NORMAL, c(0xd5dbe5))
                                        .line_clamp(2)
                                        .child(d.resumen()),
                                )
                                .child(
                                    div().flex().items_center().gap(px(14.)).mt(px(4.)).child(
                                        boton("tienda-destacada", COMPRAR, Tam::Normal)
                                            .child(format!("Comprar · {}", d.precio_texto()))
                                            .on_click(abrir(d.enlace())),
                                    ),
                                ),
                        )
                        .child(div().w(px(360.)).h_full().flex_none().children(
                            d.imagen.clone().map(|i| {
                                gpui::img(i)
                                    .object_fit(gpui::ObjectFit::Contain)
                                    .size_full()
                            }),
                        )),
                );
        }

        let tab = self.fantastic.tienda_tab;
        let mut pestanas = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(ca(0xffffff, 0.07));
        for (i, (nombre, n)) in [("Crates", crates.len()), ("Rangos", rangos.len())]
            .into_iter()
            .enumerate()
        {
            pestanas = pestanas.child(
                pestana(
                    ElementId::named_usize("tienda-tab", i),
                    nombre,
                    Some(n.to_string()),
                    i == tab,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic.tienda_tab = i;
                    cx.notify();
                })),
            );
        }
        pagina = pagina.child(pestanas);

        let lista: Vec<web::Producto> = if tab == 0 { &crates } else { &rangos }
            .iter()
            .map(|p| (*p).clone())
            .collect();
        let mut filas = div().flex_shrink_0().flex().flex_col().gap(px(16.));
        for (n, fila) in lista.chunks(4).enumerate() {
            let mut f = div().flex().gap(px(16.));
            for (j, p) in fila.iter().enumerate() {
                let i = n * 4 + j;
                f = f.child(
                    marco()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            div()
                                .h(px(140.))
                                .bg(vertical(c(0x141b2a), c(0x0b101a)))
                                .children(p.imagen.clone().map(|im| {
                                    gpui::img(im)
                                        .object_fit(gpui::ObjectFit::Contain)
                                        .size_full()
                                })),
                        )
                        .child(
                            div()
                                .px(px(16.))
                                .pt(px(12.))
                                .pb(px(10.))
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .child(
                                    texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                        .truncate()
                                        .child(p.nombre.clone()),
                                )
                                .child(
                                    texto(12.5, FontWeight::NORMAL, c(TENUE))
                                        .truncate()
                                        .child(p.resumen()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .mt(px(10.))
                                        .child(titular(15., c(TINTA)).child(p.precio_texto()))
                                        .child(
                                            boton(
                                                ElementId::named_usize("tienda-comprar", i),
                                                COMPRAR,
                                                Tam::Chico,
                                            )
                                            .child("Comprar")
                                            .on_click(abrir(p.enlace())),
                                        ),
                                ),
                        )
                        .child(esquinas_encima()),
                );
            }
            // Las filas incompletas no estiran sus tarjetas.
            for _ in fila.len()..4 {
                f = f.child(div().flex_1());
            }
            filas = filas.child(f);
        }
        pagina.child(filas)
    }
}

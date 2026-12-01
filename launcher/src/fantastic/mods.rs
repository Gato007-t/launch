//! Mods y paquetes: lo más descargado de Modrinth con sus imágenes de verdad. «Instalar» baja el
//! paquete a la carpeta de la instalación (`shaderpacks` o `resourcepacks`); los paquetes de
//! datos van dentro de un mundo, así que esos se abren en Modrinth.
use super::*;

/// Tipo de Modrinth, nombre en pantalla, carpeta de la instalación (ninguna: va en un mundo) y la
/// página de Modrinth con todos.
pub(crate) const TIPOS: [(&str, &str, Option<&str>, &str); 3] = [
    (
        "shader",
        "Shaders",
        Some("shaderpacks"),
        "https://modrinth.com/shaders",
    ),
    (
        "resourcepack",
        "Paquetes de recursos",
        Some("resourcepacks"),
        "https://modrinth.com/resourcepacks",
    ),
    (
        "datapack",
        "Paquetes de datos",
        None,
        "https://modrinth.com/datapacks",
    ),
];

impl Launcher {
    fn fantastic_carpeta_juego(&self) -> std::path::PathBuf {
        self.selected_instance()
            .map(|i| i.home.clone())
            .unwrap_or_else(backend::game_home)
    }

    fn fantastic_instalar(&mut self, slug: String, cx: &mut Context<Self>) {
        let Some(carpeta) = TIPOS[self.fantastic.mods_tipo].2 else {
            return;
        };
        if self.fantastic.instalando.is_some() {
            return;
        }
        let destino = self.fantastic_carpeta_juego().join(carpeta);
        self.fantastic.instalando = Some(slug.clone());
        self.fantastic.aviso_mods = None;
        cx.spawn(async move |this, cx| {
            let s = slug.clone();
            let r = cx
                .background_spawn(async move { web::descargar_paquete(&s, &destino) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.fantastic.instalando = None;
                match r {
                    Ok(nombre) => {
                        this.fantastic.instalados.insert(slug.clone());
                        this.fantastic.aviso_mods = Some(Ok(format!(
                            "Instalado: {nombre}. Actívalo dentro del juego."
                        )));
                    }
                    Err(e) => {
                        this.fantastic.aviso_mods = Some(Err(format!("No se pudo instalar: {e}")))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn fantastic_boton_instalar(
        &self,
        id: String,
        slug: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tipo = self.fantastic.mods_tipo;
        if TIPOS[tipo].2.is_none() {
            let url = format!("https://modrinth.com/datapack/{slug}");
            return boton(SharedString::from(id), NOCHE, Tam::Chico)
                .child("Ver en Modrinth")
                .on_click(abrir(url));
        }
        if self.fantastic.instalados.contains(slug) {
            return boton(SharedString::from(id), ESTADO, Tam::Chico)
                .child(icono("check", 15., c(ESTADO.letra)))
                .child("Instalado");
        }
        if self.fantastic.instalando.as_deref() == Some(slug) {
            return apagado(
                boton(SharedString::from(id), PRINCIPAL, Tam::Chico).child("Instalando…"),
            );
        }
        let slug = slug.to_string();
        let b = boton(SharedString::from(id), PRINCIPAL, Tam::Chico).child("Instalar");
        if self.fantastic.instalando.is_some() {
            return apagado(b);
        }
        b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.fantastic_instalar(slug.clone(), cx);
            cx.notify();
        }))
    }

    pub(super) fn fantastic_mods(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let tipo = self.fantastic.mods_tipo;
        let (clase, _, _, todos) = TIPOS[tipo];
        let derecha = div().child(
            boton("mods-explorar", NOCHE, Tam::Chico)
                .child(icono("buscar", 15., c(NOCHE.letra)))
                .child("Explorar en Modrinth")
                .on_click(abrir(todos.to_string())),
        );
        let cabecera = Self::fantastic_cabecera(
            "Mods y paquetes",
            "Desde Modrinth: lo más descargado de cada tipo.".into(),
            Some(derecha),
        );
        let mut pestanas = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(ca(0xffffff, 0.07));
        for (i, (_, nombre, _, _)) in TIPOS.iter().enumerate() {
            pestanas = pestanas.child(
                pestana(
                    ElementId::named_usize("mods-tipo", i),
                    nombre,
                    None,
                    i == tipo,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic.mods_tipo = i;
                    cx.notify();
                })),
            );
        }
        let pedido = &self.fantastic.mods[tipo];
        let lista = pedido.dato.clone();
        let error = pedido.error.clone();
        let mut pagina = cuerpo("pantalla-mods").child(cabecera).child(pestanas);
        if let Some(aviso) = self.fantastic.aviso_mods.clone() {
            let (color, texto_aviso) = match aviso {
                Ok(t) => (VERDE_AGUA_TEXTO, t),
                Err(t) => (0xff9f9a, t),
            };
            pagina = pagina.child(texto(13.5, FontWeight::BOLD, c(color)).child(texto_aviso));
        }
        let Some(lista) = lista.filter(|l| !l.is_empty()) else {
            return pagina.child(marco().p(px(28.)).child(
                texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(match error {
                    Some(e) => format!("No se pudo hablar con Modrinth: {e}"),
                    None => "Cargando lo más descargado de Modrinth…".into(),
                }),
            ));
        };

        // El destacado: el más descargado.
        let primero = lista[0].clone();
        let mut destacado = marco().flex_shrink_0().flex().h(px(220.)).overflow_hidden();
        destacado = destacado.child(
            div()
                .relative()
                .w(relative(0.52))
                .h_full()
                .flex_none()
                .overflow_hidden()
                .bg(c(0x0d121d))
                .children(primero.captura.clone().map(|i| {
                    gpui::img(i)
                        .object_fit(gpui::ObjectFit::Cover)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                }))
                .child(
                    div()
                        .absolute()
                        .top(px(12.))
                        .left(px(12.))
                        .child(sello("Destacado", ORO)),
                ),
        );
        let icono_destacado = |i: &web::Paquete, size: f32| {
            div()
                .flex_none()
                .size(px(size))
                .bg(c(0x0d121d))
                .border_1()
                .border_color(ca(0xffffff, 0.14))
                .children(i.icono.clone().map(|im| gpui::img(im).size_full()))
        };
        destacado = destacado.child(
            div()
                .flex_1()
                .min_w_0()
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(icono_destacado(&primero, 52.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .min_w_0()
                                .child(
                                    texto(19., FontWeight::EXTRA_BOLD, c(TINTA))
                                        .truncate()
                                        .child(primero.titulo.clone()),
                                )
                                .child(texto(13., FontWeight::SEMIBOLD, c(TENUE)).child(format!(
                                    "de {} · {} descargas",
                                    primero.autor,
                                    primero.descargas_texto()
                                ))),
                        ),
                )
                .child(
                    texto(14., FontWeight::NORMAL, c(0xc3cad6))
                        .line_height(px(21.))
                        .line_clamp(3)
                        .child(primero.descripcion.clone()),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(self.fantastic_boton_instalar(
                            "mods-destacado".into(),
                            &primero.slug,
                            cx,
                        ))
                        .child(
                            boton("mods-destacado-ver", NOCHE, Tam::Chico)
                                .child("Ver en Modrinth")
                                .on_click(abrir(primero.enlace(clase))),
                        ),
                ),
        );
        destacado = destacado.child(esquinas_encima());

        // Los siguientes, en tarjetas de tres en tres.
        let mut filas = div().flex_shrink_0().flex().flex_col().gap(px(16.));
        for (n, fila) in lista[1..].chunks(3).enumerate() {
            let mut f = div().flex().gap(px(16.));
            for (j, p) in fila.iter().enumerate() {
                let i = 1 + n * 3 + j;
                f = f.child(
                    marco()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            div()
                                .relative()
                                .h(px(112.))
                                .overflow_hidden()
                                .bg(c(0x0d121d))
                                .children(p.captura.clone().map(|im| {
                                    gpui::img(im)
                                        .object_fit(gpui::ObjectFit::Cover)
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                })),
                        )
                        .child(
                            div()
                                .px(px(16.))
                                .pt(px(14.))
                                .pb(px(12.))
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.))
                                        .child(icono_destacado(p, 36.))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.))
                                                .min_w_0()
                                                .child(
                                                    texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                                        .truncate()
                                                        .child(p.titulo.clone()),
                                                )
                                                .child(
                                                    texto(12., FontWeight::SEMIBOLD, c(TENUE))
                                                        .truncate()
                                                        .child(format!(
                                                            "de {} · {}",
                                                            p.autor,
                                                            p.descargas_texto()
                                                        )),
                                                ),
                                        ),
                                )
                                .child(div().flex().child(self.fantastic_boton_instalar(
                                    format!("mods-{i}"),
                                    &p.slug,
                                    cx,
                                ))),
                        )
                        .child(esquinas_encima()),
                );
            }
            filas = filas.child(f);
        }
        pagina.child(destacado).child(filas)
    }
}

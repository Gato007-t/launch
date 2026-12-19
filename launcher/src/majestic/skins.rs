//! Skins: tu biblioteca (las skins que subes, guardadas en la carpeta del launcher), el muñeco de
//! frente de la elegida y «Aplicar a mi cuenta», que cambia la skin de tu cuenta de Minecraft de
//! verdad. Majestic no trae skins propias: solo las tuyas.
use super::*;
use std::path::PathBuf;
use std::sync::Arc;

/// Una skin tuya: su archivo en la carpeta del launcher, los bytes y el muñeco de frente.
#[derive(Clone)]
pub(crate) struct Propia {
    pub nombre: String,
    pub ruta: PathBuf,
    pub png: Arc<Vec<u8>>,
    pub frente: Arc<gpui::Image>,
}

/// Lo que pasó al aplicar la última skin.
#[derive(Clone)]
pub(crate) enum Aplicar {
    Subiendo,
    Hecho(String),
    Fallo(String),
}

/// Donde se guardan las skins que subes.
fn carpeta() -> PathBuf {
    backend::data_dir().join("skins")
}

/// Si `png` es una skin de Minecraft: un PNG de 64×64 (o 64×32, las antiguas).
fn es_skin(png: &[u8]) -> Option<image::RgbaImage> {
    let i = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    (i.width() == 64 && (i.height() == 64 || i.height() == 32)).then(|| i.to_rgba8())
}

/// Las partes del muñeco de frente: (origen x, y, ancho, alto, destino x, y, espejo). Las seis
/// primeras son la capa de abajo; las demás, la de encima.
fn partes(nueva: bool, brazo: u32) -> Vec<(u32, u32, u32, u32, u32, u32, bool)> {
    let mut p = vec![
        (8, 8, 8, 8, 4, 0, false),                // cabeza
        (20, 20, 8, 12, 4, 8, false),             // cuerpo
        (44, 20, brazo, 12, 4 - brazo, 8, false), // brazo derecho
        (4, 20, 4, 12, 4, 20, false),             // pierna derecha
    ];
    if nueva {
        p.push((36, 52, brazo, 12, 12, 8, false)); // brazo izquierdo
        p.push((20, 52, 4, 12, 8, 20, false)); // pierna izquierda
    } else {
        // Las antiguas no tienen lado izquierdo: es el derecho en espejo.
        p.push((44, 20, brazo, 12, 12, 8, true));
        p.push((4, 20, 4, 12, 8, 20, true));
    }
    // La capa de encima: el sombrero siempre; chaqueta, mangas y pantalón solo en las nuevas.
    p.push((40, 8, 8, 8, 4, 0, false));
    if nueva {
        p.push((20, 36, 8, 12, 4, 8, false));
        p.push((44, 36, brazo, 12, 4 - brazo, 8, false));
        p.push((52, 52, brazo, 12, 12, 8, false));
        p.push((4, 36, 4, 12, 4, 20, false));
        p.push((4, 52, 4, 12, 8, 20, false));
    }
    p
}

/// El muñeco de frente (16×32 píxeles de la skin, con la capa de encima), ampliado `escala`
/// veces sin suavizar.
pub(crate) fn frente(skin: &image::RgbaImage, fino: bool, escala: u32) -> image::RgbaImage {
    let nueva = skin.height() == 64;
    let brazo = if fino { 3 } else { 4 };
    let mut m = image::RgbaImage::new(16, 32);
    for (i, (ox, oy, w, h, dx, dy, espejo)) in partes(nueva, brazo).into_iter().enumerate() {
        let encima = i >= 6;
        for y in 0..h {
            for x in 0..w {
                let sx = if espejo { ox + w - 1 - x } else { ox + x };
                let p = *skin.get_pixel(sx, oy + y);
                if encima && p[3] < 128 {
                    continue;
                }
                // La capa de abajo es opaca en el juego aunque el PNG traiga transparencia.
                let p = if encima {
                    p
                } else {
                    image::Rgba([p[0], p[1], p[2], if p[3] == 0 { 0 } else { 255 }])
                };
                m.put_pixel(dx + x, dy + y, p);
            }
        }
    }
    image::imageops::resize(
        &m,
        16 * escala,
        32 * escala,
        image::imageops::FilterType::Nearest,
    )
}

/// El muñeco de frente, como imagen de GPUI.
fn frente_png(skin: &image::RgbaImage, fino: bool) -> Arc<gpui::Image> {
    let mut png = Vec::new();
    let _ = frente(skin, fino, 12)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png);
    Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, png))
}

/// Lee una skin guardada.
fn leer(ruta: PathBuf, fino: bool) -> Option<Propia> {
    let png = std::fs::read(&ruta).ok()?;
    let skin = es_skin(&png)?;
    Some(Propia {
        nombre: ruta.file_stem()?.to_string_lossy().into_owned(),
        frente: frente_png(&skin, fino),
        png: Arc::new(png),
        ruta,
    })
}

/// Tus skins guardadas, por nombre.
fn guardadas(fino: bool) -> Vec<Propia> {
    let Ok(entradas) = std::fs::read_dir(carpeta()) else {
        return Vec::new();
    };
    let mut rutas: Vec<PathBuf> = entradas
        .flatten()
        .map(|e| e.path())
        .filter(|r| r.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")))
        .collect();
    rutas.sort();
    rutas.into_iter().filter_map(|r| leer(r, fino)).collect()
}

/// Un nombre de archivo libre en la carpeta de skins para `nombre`.
fn ruta_libre(nombre: &str) -> PathBuf {
    let limpio: String = nombre
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let limpio = if limpio.trim().is_empty() {
        "Mi skin".to_string()
    } else {
        limpio
    };
    let mut ruta = carpeta().join(format!("{limpio}.png"));
    let mut n = 2;
    while ruta.exists() {
        ruta = carpeta().join(format!("{limpio} {n}.png"));
        n += 1;
    }
    ruta
}

impl Launcher {
    /// Lee las skins guardadas la primera vez que se abre la página (y al cambiar los brazos, para
    /// que el muñeco los enseñe).
    fn majestic_leer_skins(&mut self) {
        if !self.majestic.skins_leidas {
            self.majestic.skins_leidas = true;
            self.majestic.skins_propias = guardadas(self.majestic.fino);
        }
    }

    fn majestic_subir_skin(&mut self, cx: &mut Context<Self>) {
        let elegido = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Elegir skin".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut rutas))) = elegido.await else {
                return;
            };
            let Some(origen) = rutas.pop() else {
                return;
            };
            let png = std::fs::read(&origen).unwrap_or_default();
            let nombre = origen
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Mi skin".into());
            let _ = this.update(cx, |this, cx| {
                if es_skin(&png).is_none() {
                    this.majestic.aplicar = Some(Aplicar::Fallo(
                        "Ese archivo no es una skin: tiene que ser un PNG de 64×64.".into(),
                    ));
                } else {
                    let ruta = ruta_libre(&nombre);
                    let guardada = std::fs::create_dir_all(carpeta())
                        .and_then(|()| std::fs::write(&ruta, &png));
                    match guardada {
                        Ok(()) => {
                            this.majestic.skins_propias = guardadas(this.majestic.fino);
                            this.majestic.skin = this
                                .majestic
                                .skins_propias
                                .iter()
                                .position(|p| p.ruta == ruta)
                                .unwrap_or(0);
                            this.majestic.aplicar = None;
                        }
                        Err(e) => {
                            this.majestic.aplicar =
                                Some(Aplicar::Fallo(format!("No se pudo guardar la skin: {e}")))
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn majestic_borrar_skin(&mut self, i: usize) {
        if let Some(p) = self.majestic.skins_propias.get(i) {
            let _ = std::fs::remove_file(&p.ruta);
        }
        self.majestic.skins_propias = guardadas(self.majestic.fino);
        self.majestic.skin = self
            .majestic
            .skin
            .min(self.majestic.skins_propias.len().saturating_sub(1));
        self.majestic.aplicar = None;
    }

    fn majestic_aplicar_skin(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.majestic.skins_propias.get(self.majestic.skin).cloned() else {
            return;
        };
        let fino = self.majestic.fino;
        self.majestic.aplicar = Some(Aplicar::Subiendo);
        cx.spawn(async move |this, cx| {
            let png = p.png.clone();
            let r = cx
                .background_spawn(
                    async move { majestic_launcher::account::upload_skin(&png, fino) },
                )
                .await;
            let _ = this.update(cx, |this, cx| {
                this.majestic.aplicar = Some(match r {
                    Ok(()) => Aplicar::Hecho(p.nombre.clone()),
                    Err(e) => Aplicar::Fallo(e),
                });
                // La cabeza de la cuenta cambia con la skin nueva.
                this.accounts = Accounts::load();
                this.load_profile_heads();
                cx.notify();
            });
        })
        .detach();
    }

    /// Sin skins todavía: qué es esto y el botón para subir la primera.
    fn majestic_skins_vacio(&mut self, cx: &mut Context<Self>) -> Div {
        tarjeta()
            .flex_1()
            .min_h(px(360.))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(14.))
            .p(px(40.))
            .child(hueco_icono("camiseta", 64., VIOLETA))
            .child(titular(22., c(TINTA)).child("Aún no tienes skins"))
            .child(
                texto(14., FontWeight::NORMAL, c(SUAVE))
                    .max_w(px(460.))
                    .text_center()
                    .line_height(px(21.))
                    .child(
                        "Sube el PNG de tu skin (64×64). Se guarda aquí para cambiarla cuando \
                         quieras, y con «Aplicar a mi cuenta» se ve en cualquier servidor.",
                    ),
            )
            .child(
                boton("skins-primera", Tono::Principal, Tam::Normal)
                    .mt(px(6.))
                    .child(icono("subir", 16., c(Tono::Principal.letra())))
                    .child("Subir mi primera skin")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic_subir_skin(cx);
                    })),
            )
    }

    pub(super) fn majestic_skins(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.majestic_leer_skins();
        let total = self.majestic.skins_propias.len();
        let fino = self.majestic.fino;
        let subir = boton("skins-subir", Tono::Secundario, Tam::Chico)
            .child(icono("subir", 15., c(Tono::Secundario.letra())))
            .child("Subir skin")
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.majestic_subir_skin(cx);
            }));
        let cabecera = Self::majestic_cabecera(
            "Skins",
            "Tu biblioteca de skins. Se cambian en tu cuenta de Minecraft y se ven en cualquier \
             servidor."
                .into(),
            Some(div().child(subir)),
        );
        let mut pantalla = cuerpo("pantalla-skins").child(cabecera);
        if total == 0 {
            if let Some(Aplicar::Fallo(e)) = &self.majestic.aplicar {
                pantalla =
                    pantalla.child(texto(13.5, FontWeight::SEMIBOLD, c(ROJO)).child(e.clone()));
            }
            return pantalla.child(self.majestic_skins_vacio(cx));
        }
        let elegida = self.majestic.skin.min(total - 1);
        let actual = self.majestic.skins_propias[elegida].clone();

        let mut brazos = pestanas();
        for (i, nombre) in ["Brazos clásicos", "Brazos finos"].into_iter().enumerate() {
            brazos = brazos.child(
                pestana(
                    ElementId::named_usize("skins-brazos", i),
                    nombre,
                    None,
                    (i == 1) == fino,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if this.majestic.fino != (i == 1) {
                        this.majestic.fino = i == 1;
                        this.majestic.skins_leidas = false;
                    }
                    cx.notify();
                })),
            );
        }
        let escenario = tarjeta()
            .w(px(380.))
            .flex_none()
            .p(px(22.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(titulo("Vista previa"))
                    .child(
                        titular(20., c(TINTA))
                            .truncate()
                            .child(actual.nombre.clone()),
                    ),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .items_end()
                    .justify_center()
                    .h(px(400.))
                    .w_full()
                    .child(
                        imagen("brillo.png")
                            .absolute()
                            .top(px(40.))
                            .size(px(320.))
                            .opacity(0.7),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(4.))
                            .w(px(150.))
                            .h(px(14.))
                            .rounded_full()
                            .bg(ca(VIOLETA_VIVO, 0.28)),
                    )
                    .child(
                        gpui::img(actual.frente.clone())
                            .object_fit(gpui::ObjectFit::Contain)
                            .w(px(186.))
                            .h(px(372.))
                            .mb(px(12.)),
                    ),
            )
            .child(brazos);

        let mut tarjetas = div().flex().flex_wrap().gap(px(14.));
        for (i, p) in self.majestic.skins_propias.iter().enumerate() {
            let on = i == elegida;
            let base = if on { tarjeta_elegida() } else { tarjeta() };
            tarjetas = tarjetas.child(
                base.id(ElementId::named_usize("skin", i))
                    .w(px(136.))
                    .h(px(204.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(12.))
                    .pb(px(14.))
                    .cursor_pointer()
                    .when(!on, |d| d.hover(|s| s.border_color(ca(LILA, 0.35))))
                    .child(
                        gpui::img(p.frente.clone())
                            .object_fit(gpui::ObjectFit::Contain)
                            .w(px(62.))
                            .h(px(124.)),
                    )
                    .child(
                        texto(
                            13.5,
                            FontWeight::BOLD,
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .px(px(10.))
                        .max_w_full()
                        .truncate()
                        .child(p.nombre.clone()),
                    )
                    .child(
                        div()
                            .id(ElementId::named_usize("skin-borrar", i))
                            .absolute()
                            .top(px(8.))
                            .right(px(8.))
                            .size(px(26.))
                            .rounded(px(8.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(ca(0x000000, 0.35))
                            .hover(|s| s.bg(ca(ROJO, 0.4)))
                            .child(icono("papelera", 13., c(SUAVE)))
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                cx.stop_propagation();
                                this.majestic_borrar_skin(i);
                                cx.notify();
                            })),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic.skin = i;
                        this.majestic.aplicar = None;
                        cx.notify();
                    })),
            );
        }

        let cuenta = self.majestic_cuenta();
        let (mensaje, color) = match &self.majestic.aplicar {
            Some(Aplicar::Subiendo) => ("Subiendo la skin a tu cuenta…".to_string(), SUAVE),
            Some(Aplicar::Hecho(n)) => (
                format!("Listo: tu cuenta ya lleva «{n}». Se ve en cualquier servidor."),
                VERDE_TEXTO,
            ),
            Some(Aplicar::Fallo(e)) => (e.clone(), ROJO),
            None if cuenta.is_none() => (
                "Inicia sesión para poner una skin en tu cuenta.".into(),
                TENUE,
            ),
            None => ("Elige una y pulsa «Aplicar a mi cuenta».".into(), TENUE),
        };
        let aplicar = {
            let b = boton("skins-aplicar", Tono::Principal, Tam::Normal)
                .child(icono("check", 16., c(Tono::Principal.letra())))
                .child("Aplicar a mi cuenta");
            if cuenta.is_none() || matches!(self.majestic.aplicar, Some(Aplicar::Subiendo)) {
                apagado(b)
            } else {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.majestic_aplicar_skin(cx);
                    cx.notify();
                }))
            }
        };
        let barra = tarjeta()
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(20.))
            .py(px(16.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(
                        texto(14.5, FontWeight::BOLD, c(TINTA))
                            .truncate()
                            .child(format!(
                                "{} · {}",
                                actual.nombre,
                                if fino {
                                    "brazos finos"
                                } else {
                                    "brazos clásicos"
                                }
                            )),
                    )
                    .child(texto(13., FontWeight::MEDIUM, c(color)).child(mensaje)),
            )
            .child(aplicar);

        let derecha = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(titulo("Tu biblioteca"))
            .child(tarjetas)
            .child(div().flex_1())
            .child(barra);

        pantalla.child(
            div()
                .flex_shrink_0()
                .flex()
                .gap(px(22.))
                .child(escenario)
                .child(derecha),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pintar(s: &mut image::RgbaImage, x: u32, y: u32, w: u32, h: u32, color: [u8; 4]) {
        for yy in y..y + h {
            for xx in x..x + w {
                s.put_pixel(xx, yy, image::Rgba(color));
            }
        }
    }

    /// El muñeco de frente pone cada parte de la skin donde va: la cabeza arriba, el cuerpo en
    /// medio, los brazos a los lados y las piernas abajo.
    #[test]
    fn el_frente_pone_cada_parte_en_su_sitio() {
        let mut skin = image::RgbaImage::new(64, 64);
        pintar(&mut skin, 8, 8, 8, 8, [255, 0, 0, 255]); // cabeza
        pintar(&mut skin, 20, 20, 8, 12, [0, 255, 0, 255]); // cuerpo
        pintar(&mut skin, 44, 20, 4, 12, [0, 0, 255, 255]); // brazo derecho
        pintar(&mut skin, 36, 52, 4, 12, [255, 255, 0, 255]); // brazo izquierdo
        pintar(&mut skin, 4, 20, 4, 12, [0, 255, 255, 255]); // pierna derecha
        pintar(&mut skin, 20, 52, 4, 12, [255, 0, 255, 255]); // pierna izquierda
        let f = frente(&skin, false, 1);
        assert_eq!(f.dimensions(), (16, 32));
        assert_eq!(f.get_pixel(8, 4).0, [255, 0, 0, 255]);
        assert_eq!(f.get_pixel(8, 12).0, [0, 255, 0, 255]);
        assert_eq!(f.get_pixel(1, 12).0, [0, 0, 255, 255]);
        assert_eq!(f.get_pixel(14, 12).0, [255, 255, 0, 255]);
        assert_eq!(f.get_pixel(5, 26).0, [0, 255, 255, 255]);
        assert_eq!(f.get_pixel(10, 26).0, [255, 0, 255, 255]);
        // A los lados de la cabeza no hay nada.
        assert_eq!(f.get_pixel(1, 4).0[3], 0);
        // Con brazos finos el brazo derecho empieza un píxel más adentro.
        let fino = frente(&skin, true, 1);
        assert_eq!(fino.get_pixel(0, 12).0[3], 0);
        assert_eq!(fino.get_pixel(1, 12).0, [0, 0, 255, 255]);
    }

    /// Una skin antigua (64×32) no tiene lado izquierdo: es el derecho en espejo, y su capa de
    /// encima es solo el sombrero.
    #[test]
    fn una_skin_antigua_usa_el_lado_derecho_en_espejo() {
        let mut skin = image::RgbaImage::new(64, 32);
        pintar(&mut skin, 44, 20, 4, 12, [0, 0, 255, 255]);
        pintar(&mut skin, 44, 20, 1, 12, [255, 255, 255, 255]);
        let f = frente(&skin, false, 1);
        assert_eq!(f.get_pixel(0, 12).0, [255, 255, 255, 255]);
        assert_eq!(f.get_pixel(15, 12).0, [255, 255, 255, 255]);
        assert_eq!(f.get_pixel(14, 12).0, [0, 0, 255, 255]);
    }
}

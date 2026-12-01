//! Skins: solo skins. La vista previa grande, tu biblioteca (cinco originales y las que subas) y
//! «Aplicar a mi cuenta», que cambia la skin de tu cuenta de Minecraft de verdad.
use super::*;
use std::sync::Arc;

/// Las cinco skins originales que trae el launcher.
const ORIGINALES: [(&str, &str); 5] = [
    ("Explorador", "explorador"),
    ("Maga", "maga"),
    ("Guerrera", "guerrera"),
    ("Nórdico", "nordico"),
    ("Pirata", "pirata"),
];

/// Una skin que subiste tú.
#[derive(Clone)]
pub(crate) struct Propia {
    pub nombre: String,
    pub png: Arc<Vec<u8>>,
    pub imagen: Arc<gpui::Image>,
}

/// Lo que pasó al aplicar la última skin.
#[derive(Clone)]
pub(crate) enum Aplicar {
    Subiendo,
    Hecho(String),
    Fallo(String),
}

impl Launcher {
    /// Nombre y bytes (PNG) de la skin `i` de la biblioteca.
    fn fantastic_skin(&self, i: usize) -> Option<(String, Vec<u8>)> {
        if i < ORIGINALES.len() {
            let (nombre, clave) = ORIGINALES[i];
            return recursos::cargar(&format!("fantastic/img/skin-{clave}.png"))
                .map(|b| (nombre.to_string(), b.to_vec()));
        }
        self.fantastic
            .skins_propias
            .get(i - ORIGINALES.len())
            .map(|p| (p.nombre.clone(), p.png.as_ref().clone()))
    }

    fn fantastic_subir_skin(&mut self, cx: &mut Context<Self>) {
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
            let Some(ruta) = rutas.pop() else {
                return;
            };
            let Ok(png) = std::fs::read(&ruta) else {
                return;
            };
            // Una skin de Minecraft es un PNG de 64×64 (o 64×32 de las antiguas).
            let valida = image::load_from_memory_with_format(&png, image::ImageFormat::Png)
                .is_ok_and(|i| i.width() == 64 && (i.height() == 64 || i.height() == 32));
            let nombre = ruta
                .file_stem()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Mi skin".into());
            let _ = this.update(cx, |this, cx| {
                if valida {
                    this.fantastic.skins_propias.push(Propia {
                        nombre,
                        imagen: Arc::new(gpui::Image::from_bytes(
                            gpui::ImageFormat::Png,
                            png.clone(),
                        )),
                        png: Arc::new(png),
                    });
                    this.fantastic.skin = ORIGINALES.len() + this.fantastic.skins_propias.len() - 1;
                    this.fantastic.aplicar = None;
                } else {
                    this.fantastic.aplicar = Some(Aplicar::Fallo(
                        "Ese archivo no es una skin: tiene que ser un PNG de 64×64.".into(),
                    ));
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn fantastic_aplicar_skin(&mut self, cx: &mut Context<Self>) {
        let Some((nombre, png)) = self.fantastic_skin(self.fantastic.skin) else {
            return;
        };
        let fino = self.fantastic.fino;
        self.fantastic.aplicar = Some(Aplicar::Subiendo);
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_spawn(async move { horizon_launcher::account::upload_skin(&png, fino) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.fantastic.aplicar = Some(match r {
                    Ok(()) => Aplicar::Hecho(nombre),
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

    pub(super) fn fantastic_skins(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let total = ORIGINALES.len() + self.fantastic.skins_propias.len();
        let elegida = self.fantastic.skin.min(total - 1);
        let fino = self.fantastic.fino;
        let nombre_elegida = self
            .fantastic_skin(elegida)
            .map(|(n, _)| n)
            .unwrap_or_default();
        let grande: AnyElement = if elegida < ORIGINALES.len() {
            imagen(&format!("frente-{}-grande.png", ORIGINALES[elegida].1))
                .object_fit(gpui::ObjectFit::Contain)
                .w(px(192.))
                .h(px(384.))
                .into_any_element()
        } else {
            let p = &self.fantastic.skins_propias[elegida - ORIGINALES.len()];
            // Una skin subida se ve plana (la textura entera), sin el muñeco.
            gpui::img(p.imagen.clone())
                .object_fit(gpui::ObjectFit::Contain)
                .size(px(256.))
                .into_any_element()
        };
        let mut brazos = div().flex().justify_center();
        for (i, nombre) in ["Brazos clásicos", "Brazos finos"].into_iter().enumerate() {
            brazos = brazos.child(
                pestana(
                    ElementId::named_usize("skins-brazos", i),
                    nombre,
                    None,
                    (i == 1) == fino,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic.fino = i == 1;
                    cx.notify();
                })),
            );
        }
        let escenario = marco()
            .w(px(400.))
            .flex_none()
            .p(px(22.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(titulo("Vista previa"))
                    .child(titular(18., c(0xffffff)).child(nombre_elegida.clone())),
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
                        div()
                            .absolute()
                            .bottom(px(2.))
                            .w(px(170.))
                            .h(px(16.))
                            .rounded_full()
                            .bg(ca(ORO, 0.16)),
                    )
                    .child(div().relative().child(grande)),
            )
            .child(brazos);

        let mut tarjetas = div().flex().flex_wrap().gap(px(14.));
        for i in 0..total {
            let on = i == elegida;
            let (nombre, imagen_tarjeta): (String, AnyElement) = if i < ORIGINALES.len() {
                (
                    ORIGINALES[i].0.to_string(),
                    imagen(&format!("frente-{}-grande.png", ORIGINALES[i].1))
                        .object_fit(gpui::ObjectFit::Contain)
                        .w(px(64.))
                        .h(px(128.))
                        .into_any_element(),
                )
            } else {
                let p = &self.fantastic.skins_propias[i - ORIGINALES.len()];
                (
                    p.nombre.clone(),
                    gpui::img(p.imagen.clone())
                        .object_fit(gpui::ObjectFit::Contain)
                        .size(px(96.))
                        .into_any_element(),
                )
            };
            let base = if on { marco() } else { plano() };
            tarjetas = tarjetas.child(
                base.id(ElementId::named_usize("skin", i))
                    .w(px(132.))
                    .h(px(200.))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_end()
                    .gap(px(12.))
                    .pb(px(14.))
                    .cursor_pointer()
                    .when(on, |d| d.bg(ca(ORO, 0.07)))
                    .hover(|s| s.bg(ca(0xffffff, 0.05)))
                    .child(imagen_tarjeta)
                    .child(
                        texto(
                            13.5,
                            FontWeight::EXTRA_BOLD,
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .child(nombre),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.fantastic.skin = i;
                        this.fantastic.aplicar = None;
                        cx.notify();
                    })),
            );
        }

        let cuenta = self.fantastic_cuenta();
        let (mensaje, color) = match &self.fantastic.aplicar {
            Some(Aplicar::Subiendo) => ("Subiendo la skin a tu cuenta…".to_string(), SUAVE),
            Some(Aplicar::Hecho(n)) => (
                format!("Listo: tu cuenta ya lleva «{n}». Se ve en cualquier servidor."),
                VERDE_AGUA_TEXTO,
            ),
            Some(Aplicar::Fallo(e)) => (e.clone(), 0xff9f9a),
            None if cuenta.is_none() => (
                "Inicia sesión para poner una skin en tu cuenta.".into(),
                TENUE,
            ),
            None => ("Elige una y pulsa «Aplicar a mi cuenta».".into(), TENUE),
        };
        let aplicar = {
            let b = boton("skins-aplicar", PRINCIPAL, Tam::Normal).child("Aplicar a mi cuenta");
            if cuenta.is_none() || matches!(self.fantastic.aplicar, Some(Aplicar::Subiendo)) {
                apagado(b)
            } else {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.fantastic_aplicar_skin(cx);
                    cx.notify();
                }))
            }
        };
        let barra = plano()
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(18.))
            .py(px(14.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(texto(14., FontWeight::EXTRA_BOLD, c(TINTA)).child(format!(
                        "{nombre_elegida} · {}",
                        if fino {
                            "brazos finos"
                        } else {
                            "brazos clásicos"
                        }
                    )))
                    .child(texto(13., FontWeight::SEMIBOLD, c(color)).child(mensaje)),
            )
            .child(aplicar);

        let derecha = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(titular(22., c(TINTA)).child("Tus skins"))
                            .child(
                                texto(13.5, FontWeight::NORMAL, c(SUAVE))
                                    .child("Se cambian en tu cuenta de Minecraft y se ven en cualquier servidor."),
                            ),
                    )
                    .child(
                        boton("skins-subir", NOCHE, Tam::Chico)
                            .child(icono("subir", 15., c(NOCHE.letra)))
                            .child("Subir skin")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.fantastic_subir_skin(cx);
                            })),
                    ),
            )
            .child(tarjetas)
            .child(div().flex_1())
            .child(barra);

        cuerpo("pantalla-skins").child(
            div()
                .flex_shrink_0()
                .flex()
                .gap(px(22.))
                .child(escenario)
                .child(derecha),
        )
    }
}

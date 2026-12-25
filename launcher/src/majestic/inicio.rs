//! Inicio: lo que juega la instancia elegida en grande, JUGAR, la instancia con la que se juega y, abajo, los últimos
//! mundos para seguir donde lo dejaste (o, si aún no hay ninguno, los accesos a shaders, mods y
//! skins), sobre el fondo en 3D.
use super::*;
use horizon_launcher::packs;

/// Los accesos de abajo cuando no hay mundos: icono, nombre, a qué pantalla llevan y qué pestaña de
/// Mods.
const ACCESOS: [(&str, &str, Pagina, usize); 3] = [
    ("rayo", "Shaders", Pagina::Mods, 1),
    ("pieza", "Mods", Pagina::Mods, 0),
    ("camiseta", "Skins", Pagina::Skins, 0),
];

/// Cuándo se jugó un mundo por última vez, contado en días de calendario.
fn hace(cuando: std::time::SystemTime) -> String {
    let local: chrono::DateTime<chrono::Local> = cuando.into();
    let ahora = chrono::Local::now();
    let dias = (ahora.date_naive() - local.date_naive()).num_days();
    let minutos = (ahora - local).num_minutes();
    match (dias, minutos) {
        (_, ..=0) => "ahora mismo".into(),
        (_, m @ 1..=59) => format!("hace {m} min"),
        (0, m) => format!("hace {} h", m / 60),
        (1, _) => "ayer".into(),
        (d @ 2..=6, _) => format!("hace {d} días"),
        _ => local.format("%d/%m/%Y").to_string(),
    }
}

/// El nombre de un modo de juego de vanilla, en español.
fn modo(ingles: &str) -> &str {
    match ingles {
        "Survival" => "Supervivencia",
        "Creative" => "Creativo",
        "Adventure" => "Aventura",
        "Spectator" => "Espectador",
        "Hardcore" => "Extremo",
        otro => otro,
    }
}

/// El nombre de un paquete de shaders sin su extensión ni su versión:
/// «ComplementaryReimagined_r5.5.1.zip» es «Complementary Reimagined».
fn nombre_corto(titulo: &str) -> String {
    let base = titulo.trim_end_matches(".zip");
    let corte = base.char_indices().find(|&(i, ch)| {
        let resto = base[i + ch.len_utf8()..].trim_start_matches(['v', 'V', 'r', 'R']);
        i > 0 && matches!(ch, ' ' | '_' | '-') && resto.starts_with(|d: char| d.is_ascii_digit())
    });
    separar(corte.map_or(base, |(i, _)| &base[..i]))
}

/// Separa las palabras largas escritas juntas; «MakeUp» o «UltraFast» se quedan como son.
fn separar(nombre: &str) -> String {
    let letras: Vec<char> = nombre.chars().collect();
    let mut inicios: Vec<usize> = (1..letras.len())
        .filter(|&i| letras[i].is_uppercase() && letras[i - 1].is_lowercase())
        .collect();
    inicios.insert(0, 0);
    inicios.push(letras.len());
    let larga = |k: usize| inicios[k + 1] - inicios[k] >= 5;
    let mut fuera = String::new();
    for k in 0..inicios.len() - 1 {
        if k > 0 && larga(k - 1) && larga(k) {
            fuera.push(' ');
        }
        fuera.extend(&letras[inicios[k]..inicios[k + 1]]);
    }
    fuera
}

/// Lo que lleva puesto el juego: «Complementary y 6 mods», o nada si no lleva nada.
fn equipo(shader: Option<&str>, mods: usize) -> Option<String> {
    let mods = match mods {
        0 => None,
        1 => Some("1 mod".to_string()),
        n => Some(format!("{n} mods")),
    };
    match (shader, mods) {
        (Some(s), Some(m)) => Some(format!("{s} y {m}")),
        (Some(s), None) => Some(s.to_string()),
        (None, Some(m)) => Some(m),
        (None, None) => None,
    }
}

/// Una tarjeta de abajo: una caja con las esquinas cortadas que se enciende al pasar el ratón,
/// si al pulsarla ocurre algo (`viva`).
fn ficha(id: ElementId, viva: bool) -> Stateful<Div> {
    let caja = div()
        .id(id)
        .flex_1()
        .min_w_0()
        .h(px(76.))
        .flex()
        .items_center()
        .gap(px(14.))
        .px(px(10.));
    let encendida = if viva {
        ca(PANEL, 0.96)
    } else {
        ca(FONDO, 0.84)
    };
    corte_vivo(
        if viva { caja.cursor_pointer() } else { caja },
        10.,
        ca(FONDO, 0.84),
        encendida,
    )
}

fn textos(nombre: String, detalle: String) -> Div {
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(3.))
        .child(
            texto(15., FontWeight::SEMIBOLD, c(0xffffff))
                .truncate()
                .child(nombre),
        )
        .child(
            texto(13., FontWeight::NORMAL, c(SUAVE))
                .truncate()
                .child(detalle),
        )
}

impl Launcher {
    pub(super) fn majestic_inicio(
        &mut self,
        ancho: f32,
        alto: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let edicion = self.majestic_edicion();
        let mods = self.instance_mods_count(cx).unwrap_or(0);
        let shader = self.majestic_shader(cx);
        // Lo que falta para jugar; si no falta nada, lo que lleva puesto.
        let frase = self
            .majestic_estado()
            .or_else(|| match (&edicion.cargador, mods) {
                (Some(v), 0) => Some(format!("{} {v}", edicion.quien)),
                (Some(v), n) => Some(format!(
                    "{} {v} con {n} mod{}",
                    edicion.quien,
                    if n == 1 { "" } else { "s" }
                )),
                (None, _) => equipo(shader.as_deref(), mods),
            });
        let jugar = self.majestic_boton_jugar("inicio-jugar", 78., cx);
        let debajo = self.majestic_debajo_jugar(cx);
        let grande = ancho >= 1180. && alto >= 720.;
        let letra = if grande { 66. } else { 50. };

        let arriba = div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(if grande { 24. } else { 18. }))
            .child(
                titular(letra, c(0xffffff))
                    .line_height(px(letra * 1.04))
                    .whitespace_nowrap()
                    .flex()
                    .flex_col()
                    .child(div().child(edicion.titulo()))
                    .child(div().child(edicion.minecraft.clone())),
            )
            .children(frase.map(|frase| {
                texto(18., FontWeight::NORMAL, c(SUAVE))
                    .max_w(px(560.))
                    .line_height(px(26.))
                    .child(frase)
            }))
            .child(div().w(px(330.)).child(jugar))
            .child(self.majestic_elegir_instalacion(cx))
            .children(debajo);

        let aviso = self
            .majestic_aviso_nuevo(cx)
            .map(|a| div().absolute().top(px(28.)).right(px(48.)).child(a));
        cuerpo("pantalla-inicio")
            .relative()
            .pt(px(if grande { 100. } else { 44. }))
            .pb(px(40.))
            .children(aviso)
            .child(arriba)
            .child(div().flex_1().min_h(px(8.)))
            .child(self.majestic_seguir(cx))
    }

    /// La instalación con la que se juega; al pulsarla se abre la lista para cambiarla.
    fn majestic_elegir_instalacion(&mut self, cx: &mut Context<Self>) -> Div {
        let elegida = self.selected_instance().cloned();
        let nombre = elegida
            .as_ref()
            .map(|i| i.name.clone())
            .unwrap_or_else(|| "Majestic".into());
        let juega = self.majestic_edicion().corta();
        let tag = self.selected().cloned();
        let abierta = self.majestic.elegir_instalacion;
        let boton_elegir = corte_vivo(
            div()
                .id("inicio-instalacion")
                .w_full()
                .h(px(64.))
                .flex()
                .items_center()
                .gap(px(14.))
                .px(px(20.))
                .cursor_pointer(),
            12.,
            ca(FONDO, 0.84),
            ca(PANEL, 0.96),
        )
        .child(icono("cubo", 24., c(LILA)))
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(1.))
                .child(
                    texto(17., FontWeight::SEMIBOLD, c(0xffffff))
                        .truncate()
                        .child(nombre),
                )
                .child(
                    texto(13., FontWeight::NORMAL, c(SUAVE))
                        .truncate()
                        .child(juega),
                ),
        )
        .child(icono("abajo", 18., c(SUAVE)))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.majestic.elegir_instalacion = !this.majestic.elegir_instalacion;
            cx.notify();
        }));
        let lista = abierta.then(|| {
            let mut lista = div()
                .id("inicio-instalaciones")
                .occlude()
                .absolute()
                .top(px(68.))
                .left_0()
                .w_full()
                .max_h(px(232.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .py(px(6.))
                .bg(c(PANEL))
                .border_1()
                .border_color(ca(0xffffff, 0.12))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.majestic.elegir_instalacion = false;
                    cx.notify();
                }));
            let fila = |id: ElementId, icono_nombre: &str, nombre: String, juega: String, on: bool| {
                div()
                    .id(id)
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(12.))
                    .h(px(44.))
                    .px(px(18.))
                    .cursor_pointer()
                    .hover(|s| s.bg(ca(0xffffff, 0.08)))
                    .child(icono(
                        icono_nombre,
                        17.,
                        if on { c(VIOLETA) } else { c(SUAVE) },
                    ))
                    .child(
                        texto(
                            15.,
                            if on {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            },
                            c(TINTA),
                        )
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(nombre),
                    )
                    .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).flex_none().child(juega))
            };
            for (i, inst) in self.instances.list.iter().enumerate() {
                let on = elegida.as_ref().is_some_and(|e| e.id == inst.id);
                let esta = inst.clone();
                lista = lista.child(
                    fila(
                        ElementId::named_usize("inicio-instalacion-de", i),
                        if on { "check" } else { "cubo" },
                        inst.name.clone(),
                        edicion::Edicion::de(inst, inst.version.as_deref().or(tag.as_deref()))
                            .corta(),
                        on,
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.select_instance(&esta);
                            this.majestic.elegir_instalacion = false;
                            cx.notify();
                        },
                    )),
                );
            }
            lista.child(
                fila(
                    "inicio-instalaciones-todas".into(),
                    "engranaje",
                    "Crear y gestionar".into(),
                    String::new(),
                    false,
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.majestic_ir(Pagina::Instalaciones);
                    cx.notify();
                })),
            )
        });
        div()
            .relative()
            .w(px(330.))
            .child(boton_elegir)
            .children(lista.map(|l| gpui::deferred(l).with_priority(1)))
    }

    /// El paquete de shaders encendido en la instalación elegida, leído aparte cada pocos
    /// segundos (el jugador puede cambiarlo dentro del juego).
    fn majestic_shader(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let home = self.selected_instance()?.home.clone();
        let otra = self
            .majestic
            .shader
            .dato
            .as_ref()
            .is_some_and(|(h, _)| *h != home);
        if otra {
            self.majestic.shader = Pedido::default();
        }
        if self.majestic.shader.toca(Duration::from_secs(5)) {
            self.majestic.shader.cargando = true;
            let leer = home.clone();
            cx.spawn(async move |this, cx| {
                let nombre = cx
                    .background_spawn(async move {
                        packs::list(&leer, packs::Kind::Shader)
                            .into_iter()
                            .find(|p| p.enabled)
                            .map(|p| nombre_corto(&p.title))
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let p = &mut this.majestic.shader;
                    p.cargando = false;
                    p.cuando = Some(Instant::now());
                    let nuevo = Some((home, nombre));
                    if p.dato != nuevo {
                        p.dato = nuevo;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        self.majestic.shader.dato.as_ref()?.1.clone()
    }

    /// Los tres últimos mundos, o los accesos si no hay ninguno.
    fn majestic_seguir(&mut self, cx: &mut Context<Self>) -> Div {
        if let Some(home) = self.selected_instance().map(|i| i.home.clone()) {
            self.load_worlds(home, cx);
        }
        let mundos: Vec<_> = self.worlds.list.iter().take(3).cloned().collect();
        let puede = self.can_start_selected();
        let titulo_seccion =
            |t: &'static str| texto(15., FontWeight::SEMIBOLD, c(0xffffff)).child(t);
        let mut fila = div().flex().gap(px(14.));
        if mundos.is_empty() {
            for (i, (dibujo, nombre, pagina, pestana)) in ACCESOS.into_iter().enumerate() {
                fila = fila.child(
                    ficha(ElementId::named_usize("inicio-acceso", i), true)
                        .child(hueco_icono(dibujo, 48., VIOLETA).ml(px(4.)))
                        .child(
                            texto(15., FontWeight::SEMIBOLD, c(0xffffff))
                                .flex_1()
                                .min_w_0()
                                .child(nombre),
                        )
                        .child(icono("chevron", 16., c(LILA)).mr(px(8.)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if pagina == Pagina::Mods {
                                this.majestic.mods_tipo = pestana;
                            }
                            this.majestic_ir(pagina);
                            cx.notify();
                        })),
                );
            }
        }
        let vacio = mundos.is_empty();
        for (i, mundo) in mundos.into_iter().enumerate() {
            let foto = self.worlds.icons.get(&mundo.path).cloned();
            let foto = match foto {
                Some(f) => gpui::img(gpui::ImageSource::from(f))
                    .object_fit(gpui::ObjectFit::Cover)
                    .size_full()
                    .into_any_element(),
                None => div()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(ca(VIOLETA, 0.18))
                    .child(icono("cubo", 24., c(LILA)))
                    .into_any_element(),
            };
            let carpeta = mundo.folder.clone();
            let tarjeta_mundo = ficha(ElementId::named_usize("inicio-mundo", i), puede)
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .size(px(56.))
                        .overflow_hidden()
                        .child(foto),
                )
                .child(textos(
                    mundo.name.clone(),
                    format!("{}, {}", modo(mundo.mode), hace(mundo.last_played)),
                ));
            fila = fila.child(if puede {
                tarjeta_mundo
                    .child(icono("jugar", 18., c(LILA)).mr(px(8.)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.quick_play("--world", carpeta.clone());
                        cx.notify();
                    }))
            } else {
                tarjeta_mundo
            });
        }
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(12.))
            .children((!vacio).then(|| titulo_seccion("Tus mundos")))
            .child(fila)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_says_what_the_game_has_on() {
        assert_eq!(equipo(None, 0), None);
        assert_eq!(equipo(None, 1).as_deref(), Some("1 mod"));
        assert_eq!(equipo(Some("BSL"), 0).as_deref(), Some("BSL"));
        assert_eq!(
            equipo(Some("Complementary"), 6).as_deref(),
            Some("Complementary y 6 mods")
        );
    }

    #[test]
    fn a_shader_pack_is_named_without_its_version() {
        for (titulo, corto) in [
            (
                "ComplementaryReimagined_r5.5.1.zip",
                "Complementary Reimagined",
            ),
            ("BSL_v10.0.zip", "BSL"),
            ("photon-1.1", "photon"),
            ("MakeUp-UltraFast-9.6b.zip", "MakeUp-UltraFast"),
            ("", ""),
            ("Rethinking Voxels", "Rethinking Voxels"),
            ("_1.zip", "_1"),
        ] {
            assert_eq!(nombre_corto(titulo), corto);
        }
    }

    #[test]
    fn home_says_when_a_world_was_played() {
        let ahora = std::time::SystemTime::now();
        assert_eq!(hace(ahora), "ahora mismo");
        assert_eq!(hace(ahora - Duration::from_secs(25 * 60)), "hace 25 min");
        assert_eq!(hace(ahora - Duration::from_secs(3 * 86_400)), "hace 3 días");
    }
}

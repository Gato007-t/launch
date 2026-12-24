//! Instalaciones: cada una guarda sus propios mundos, paquetes y ajustes. La elegida juega con
//! JUGAR; aquí se ve su versión (actualizar, usar otra, borrar las viejas: `versiones`), cuánto
//! se ha jugado, su carpeta, sus paquetes y «Reparar».
use super::*;

/// Los paquetes `.zip` de una carpeta de la instalación.
fn paquetes(carpeta: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(carpeta)
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| !n.starts_with('.'))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

fn horas(d: Duration) -> String {
    let h = d.as_secs() / 3600;
    let m = (d.as_secs() % 3600) / 60;
    match (h, m) {
        (0, 0) => "aún sin jugar".into(),
        (0, m) => format!("{m} min jugados"),
        (h, _) => format!("{h} h jugadas"),
    }
}

impl Launcher {
    pub(super) fn majestic_instalaciones(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let lista = self.instances.list.clone();
        let elegida = self.selected_instance().cloned();
        let mut lateral = div().w(px(290.)).flex_none().flex().flex_col().gap(px(12.));
        for (i, inst) in lista.iter().enumerate() {
            let on = elegida.as_ref().is_some_and(|e| e.id == inst.id);
            let id = inst.id.clone();
            let base = if on { tarjeta_elegida() } else { tarjeta() };
            lateral = lateral.child(
                base.id(ElementId::named_usize("instalacion", i))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .p(px(16.))
                    .cursor_pointer()
                    .when(!on, |d| d.hover(|s| s.border_color(ca(LILA, 0.35))))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(42.))
                            .rounded(px(12.))
                            .bg(if on {
                                degradado()
                            } else {
                                degradado_suave(0.25)
                            })
                            .child(icono("cubo", 20., c(0xffffff))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w_0()
                            .child(
                                texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                    .truncate()
                                    .child(inst.name.clone()),
                            )
                            .child(texto(12.5, FontWeight::SEMIBOLD, c(SUAVE)).child(
                                if inst.java.is_some() {
                                    "Minecraft Java".to_string()
                                } else {
                                    format!(
                                        "Majestic Edition {}",
                                        horizon_platform::version::VANILLA_VERSION
                                    )
                                },
                            )),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.settings.instance = Some(id.clone());
                        this.save_settings();
                        cx.notify();
                    })),
            );
        }
        if lista.is_empty() {
            lateral = lateral.child(
                tarjeta().p(px(18.)).child(
                    texto(14., FontWeight::NORMAL, c(SUAVE))
                        .line_height(px(20.))
                        .child("Aún no hay instalaciones: se crea una sola al preparar el juego."),
                ),
            );
        }

        let Some(inst) = elegida else {
            return cuerpo("pantalla-instalaciones")
                .child(Self::majestic_cabecera(
                    "Instalaciones",
                    "Cada una guarda sus propios mundos, paquetes y ajustes.".into(),
                    None,
                ))
                .child(div().flex().gap(px(22.)).child(lateral));
        };
        let version = self
            .selected()
            .map(|t| backend::game_version(t))
            .unwrap_or_else(|| horizon_platform::version::VANILLA_VERSION.into());
        let preparada = self.selected().is_some_and(|t| backend::is_prepared(t));
        let home = inst.home.clone();
        let home_abrir = home.clone();
        let mut fila_paquetes = div().flex().flex_col().gap(px(2.));
        let mut hay_paquetes = false;
        for (carpeta, tipo) in [
            ("resourcepacks", "Paquete de recursos"),
            ("shaderpacks", "Shaders"),
        ] {
            for nombre in paquetes(&home.join(carpeta)) {
                hay_paquetes = true;
                fila_paquetes = fila_paquetes.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .py(px(10.))
                        .border_b_1()
                        .border_color(ca(0xffffff, 0.06))
                        .child(hueco_icono(
                            if carpeta == "shaderpacks" {
                                "estrella"
                            } else {
                                "paquete"
                            },
                            34.,
                            VIOLETA,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.))
                                .child(
                                    texto(14., FontWeight::BOLD, c(TINTA))
                                        .truncate()
                                        .child(nombre),
                                )
                                .child(texto(12., FontWeight::NORMAL, c(TENUE)).child(tipo)),
                        ),
                );
            }
        }
        if !hay_paquetes {
            fila_paquetes = fila_paquetes.child(
                plano().px(px(16.)).py(px(14.)).child(
                    texto(13.5, FontWeight::NORMAL, c(SUAVE))
                        .child("Esta instalación aún no tiene shaders ni paquetes de recursos."),
                ),
            );
        }
        let tag = self.selected().cloned();
        let reparar = {
            let b = boton("instalacion-reparar", Tono::Secundario, Tam::Chico)
                .child(icono("recargar", 15., c(Tono::Secundario.letra())))
                .child("Reparar archivos");
            if self.preparing || self.client.is_some() || tag.is_none() {
                apagado(b)
            } else {
                b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.prepare(backend::MinecraftFrom::Install);
                    cx.notify();
                }))
            }
        };
        let detalle = tarjeta()
            .flex_1()
            .min_w_0()
            .px(px(28.))
            .py(px(24.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(240.))
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(titular(24., c(0xffffff)).child(inst.name.clone()))
                            .child(texto(13.5, FontWeight::NORMAL, c(TENUE)).child(format!(
                                "Minecraft {version} · {} · {}",
                                if preparada {
                                    "lista para jugar"
                                } else {
                                    "falta prepararla"
                                },
                                horas(inst.played)
                            ))),
                    )
                    .child(
                        boton("instalacion-carpeta", Tono::Secundario, Tam::Chico)
                            .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                            .child("Abrir la carpeta")
                            .on_click(move |_, _, cx| cx.open_with_system(&home_abrir)),
                    )
                    .child(reparar),
            )
            .children((inst.java.is_none()).then(|| titulo("Versión del juego")))
            .children((inst.java.is_none()).then(|| self.majestic_panel_versiones(cx)))
            .child(titulo("Paquetes de esta instalación"))
            .child(fila_paquetes)
            .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(
                "Instala más en «Mods y shaders»: se guardan en la carpeta de esta instalación.",
            ));
        cuerpo("pantalla-instalaciones")
            .child(Self::majestic_cabecera(
                "Instalaciones",
                "Cada una guarda sus propios mundos, paquetes y ajustes.".into(),
                None,
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .gap(px(22.))
                    .items_start()
                    .child(lateral)
                    .child(detalle),
            )
    }
}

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
    pub(super) fn fantastic_instalaciones(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let lista = self.instances.list.clone();
        let elegida = self.selected_instance().cloned();
        let mut lateral = div().w(px(290.)).flex_none().flex().flex_col().gap(px(12.));
        for (i, inst) in lista.iter().enumerate() {
            let on = elegida.as_ref().is_some_and(|e| e.id == inst.id);
            let id = inst.id.clone();
            let base = if on { marco() } else { plano() };
            lateral = lateral.child(
                base.id(ElementId::named_usize("instalacion", i))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .p(px(16.))
                    .cursor_pointer()
                    .when(on, |d| d.bg(ca(ORO, 0.07)))
                    .hover(|s| s.bg(ca(0xffffff, 0.05)))
                    .child(imagen("bloque-hierba.png").size(px(40.)))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w_0()
                            .child(
                                texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                    .truncate()
                                    .child(nombre_instalacion(&inst.name)),
                            )
                            .child(texto(12.5, FontWeight::SEMIBOLD, c(SUAVE)).child(
                                if inst.java.is_some() {
                                    "Minecraft Java".to_string()
                                } else {
                                    "Fantastic Edition 26.3".to_string()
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
                plano().p(px(16.)).child(
                    texto(14., FontWeight::NORMAL, c(SUAVE))
                        .child("Aún no hay instalaciones: se crea una sola al preparar el juego."),
                ),
            );
        }

        let Some(inst) = elegida else {
            return cuerpo("pantalla-instalaciones")
                .child(Self::fantastic_cabecera(
                    "Instalaciones",
                    "Cada una guarda sus propios mundos, paquetes y ajustes.".into(),
                    None,
                ))
                .child(div().flex().gap(px(22.)).child(lateral));
        };
        let version = self
            .selected()
            .map(|t| backend::game_version(t))
            .unwrap_or_else(|| "26.3".into());
        let preparada = self.selected().is_some_and(|t| backend::is_prepared(t));
        let home = inst.home.clone();
        let home_abrir = home.clone();
        let mut fila_paquetes = div().flex().flex_col().gap(px(2.)).child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .py(px(12.))
                .border_b_1()
                .border_color(ca(0xffffff, 0.06))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(38.))
                        .border_1()
                        .border_color(ca(ORO, 0.4))
                        .child(icono("paquete", 18., c(ORO))),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(
                            texto(14.5, FontWeight::EXTRA_BOLD, c(TINTA))
                                .child("Paquete de Tierras Fantásticas"),
                        )
                        .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(
                            "Lo manda el servidor al entrar: objetos, menús y sonidos propios.",
                        )),
                )
                .child(sello("Siempre activo", VERDE_AGUA_TEXTO)),
        );
        for (carpeta, tipo) in [
            ("resourcepacks", "Paquete de recursos"),
            ("shaderpacks", "Shaders"),
        ] {
            for nombre in paquetes(&home.join(carpeta)) {
                fila_paquetes = fila_paquetes.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .py(px(10.))
                        .border_b_1()
                        .border_color(ca(0xffffff, 0.06))
                        .child(icono("paquete", 18., c(TENUE)))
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
        let tag = self.selected().cloned();
        let reparar = {
            let b = boton("instalacion-reparar", NOCHE, Tam::Chico)
                .child(icono("recargar", 15., c(NOCHE.letra)))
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
        let detalle = marco()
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
                    .items_center()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .child(titular(21., c(0xffffff)).child(nombre_instalacion(&inst.name)))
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
                        boton("instalacion-carpeta", NOCHE, Tam::Chico)
                            .child(icono("carpeta", 15., c(NOCHE.letra)))
                            .child("Abrir la carpeta")
                            .on_click(move |_, _, cx| cx.open_with_system(&home_abrir)),
                    )
                    .child(reparar),
            )
            .children((inst.java.is_none()).then(|| titulo("Versión del juego")))
            .children((inst.java.is_none()).then(|| self.fantastic_panel_versiones(cx)))
            .child(titulo("Paquetes de esta instalación"))
            .child(fila_paquetes)
            .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(
                "Instala más en «Mods y paquetes»: se guardan en la carpeta de esta instalación.",
            ));
        cuerpo("pantalla-instalaciones")
            .child(Self::fantastic_cabecera(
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

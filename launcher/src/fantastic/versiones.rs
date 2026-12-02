//! Las versiones del juego en Fantastic Launcher: qué versión juega la instalación elegida,
//! actualizarla, usar otra y borrar las viejas.
//!
//! El launcher guarda la carpeta de datos del de Horizon, así que quien lo usó antes tiene ahí sus
//! versiones (Nightly de Horizon, hasta el 22 de noviembre de 2026) y, a menudo, una elegida a
//! mano: la regla de siempre deja una elección a mano donde está aunque llegue una versión nueva
//! (`Settings::pick`, `following`), y la instalación se quedaba en la vieja. Aquí una versión de
//! Horizon nunca se queda elegida mientras haya una de Fantastic Edition instalada
//! ([`Launcher::fantastic_seguir_ultima`]); las de Horizon solo se pueden borrar.
use super::*;
use horizon_launcher::instances::Channel;

/// La fecha de la primera Nightly de Fantastic Edition (las de antes son de Horizon).
const PRIMERA: &str = "2026-12-01";

/// Si `tag` es una versión de Fantastic Edition: una Nightly de este repo, desde [`PRIMERA`].
pub(crate) fn es_fantastic(tag: &str) -> bool {
    horizon_launcher::nightly::date_of(tag).is_some_and(|fecha| fecha >= PRIMERA)
}

/// Cómo se nombra una versión en pantalla: «Fantastic Edition · 1 dic · ec8942f», o «Horizon
/// (vieja) · 22 nov» para las de antes.
pub(crate) fn nombre_version(tag: &str) -> String {
    let Some(fecha) = horizon_launcher::nightly::date_of(tag) else {
        return format!("Horizon (vieja) · {tag}");
    };
    let mes = match fecha.get(5..7) {
        Some("01") => "ene",
        Some("02") => "feb",
        Some("03") => "mar",
        Some("04") => "abr",
        Some("05") => "may",
        Some("06") => "jun",
        Some("07") => "jul",
        Some("08") => "ago",
        Some("09") => "sep",
        Some("10") => "oct",
        Some("11") => "nov",
        _ => "dic",
    };
    let dia = fecha.get(8..10).unwrap_or("").trim_start_matches('0');
    let commit = tag.get("nightly-2026-12-01-".len()..).unwrap_or("");
    let quien = if es_fantastic(tag) {
        "Fantastic Edition"
    } else {
        "Horizon (vieja)"
    };
    if commit.is_empty() {
        format!("{quien} · {dia} {mes}")
    } else {
        format!("{quien} · {dia} {mes} · {commit}")
    }
}

impl Launcher {
    /// La versión de Fantastic Edition más nueva que está instalada (`installed` va de la más
    /// nueva a la más vieja).
    fn fantastic_ultima(&self) -> Option<String> {
        self.installed.iter().find(|t| es_fantastic(t)).cloned()
    }

    /// Si la instalación elegida (una de Horizon, no de Java) juega una versión de Horizon y hay
    /// una de Fantastic Edition instalada: deja de fijar la suya y juega la más nueva, siguiendo
    /// las que vengan. Se llama en cada dibujo: no cambia nada si no hace falta.
    pub(super) fn fantastic_seguir_ultima(&mut self) {
        if self.fantastic.sin_seguir {
            return;
        }
        let Some(inst) = self.selected_instance().cloned() else {
            return;
        };
        if inst.java.is_some() || self.selected().is_some_and(|t| es_fantastic(t)) {
            return;
        }
        let Some(ultima) = self.fantastic_ultima() else {
            return;
        };
        if inst.version.is_some() || inst.channel == Channel::Stable {
            let hecho = horizon_launcher::instances::edit(&inst.id, |meta| {
                meta.version = None;
                meta.channel = None;
            });
            if let Err(e) = hecho {
                // Dicho una vez, sin volver a probar en cada dibujo.
                self.fantastic.sin_seguir = true;
                self.install_error = Some((ultima, e));
                return;
            }
            self.reload_instances();
        }
        self.settings.selected = Some(ultima.clone());
        self.settings.following = Some(ultima);
        self.save_settings();
    }

    /// Usar `tag`: la más nueva sigue a las que vengan, otra se queda elegida a mano.
    fn fantastic_usar_version(&mut self, tag: String) {
        if let Some(inst) = self.selected_instance().cloned() {
            if inst.version.is_some() {
                let _ = horizon_launcher::instances::edit(&inst.id, |meta| meta.version = None);
                self.reload_instances();
            }
        }
        if self.fantastic_ultima().as_ref() == Some(&tag) {
            self.settings.selected = Some(tag.clone());
            self.settings.following = Some(tag);
        } else {
            self.settings.pick(tag);
        }
        self.save_settings();
    }

    /// La versión del juego de la instalación elegida: cuál juega, actualizar, los errores y las
    /// versiones instaladas con Usar y Borrar.
    pub(super) fn fantastic_panel_versiones(&mut self, cx: &mut Context<Self>) -> Div {
        let actual = self.selected().cloned();
        let instalando = self.installing.clone();
        let nueva = self.updates.horizon.clone();
        let mut panel = div().flex().flex_col().gap(px(12.));

        // Lo que juega ahora y lo que hay que hacer.
        let (linea, color) = match (&actual, &instalando) {
            (_, Some((tag, p))) => (
                format!(
                    "Descargando {} · {:.0} %",
                    nombre_version(tag),
                    (p * 100.).min(100.)
                ),
                ORO_CLARO,
            ),
            (Some(tag), None) if es_fantastic(tag) => {
                (format!("Juega {}", nombre_version(tag)), VERDE_AGUA_TEXTO)
            }
            (Some(tag), None) => (
                format!(
                    "Juega {}: la versión vieja. Descarga la de Fantastic Edition.",
                    nombre_version(tag)
                ),
                0xff9f9a,
            ),
            (None, None) => ("Aún no hay una versión descargada.".to_string(), SUAVE),
        };
        let mut acciones = div().flex().items_center().gap(px(12.));
        if instalando.is_none() {
            if let Some(release) = nueva.clone() {
                acciones = acciones.child(
                    boton("version-actualizar", PRINCIPAL, Tam::Chico)
                        .child(icono("descargar", 15., c(PRINCIPAL.letra)))
                        .child(format!("Actualizar a {}", nombre_version(&release.tag)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.install_update();
                            cx.notify();
                        })),
                );
            }
            acciones = acciones.child(
                boton("version-buscar", NOCHE, Tam::Chico)
                    .child(icono("recargar", 15., c(NOCHE.letra)))
                    .child("Buscar actualizaciones")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.update_error = None;
                        this.fetch_startup_releases();
                        cx.notify();
                    })),
            );
        }
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    texto(14., FontWeight::BOLD, c(color))
                        .flex_1()
                        .min_w_0()
                        .child(linea),
                )
                .child(acciones),
        );
        // Lo que falló, dicho (antes no se veía nada).
        let fallo = self
            .install_error
            .as_ref()
            .map(|(tag, e)| format!("No se pudo instalar {}: {e}", nombre_version(tag)))
            .or_else(|| {
                self.update_error
                    .as_ref()
                    .map(|e| format!("No se pudo buscar la versión nueva: {e}"))
            });
        if let Some(fallo) = fallo {
            panel = panel.child(
                texto(13., FontWeight::BOLD, c(0xff9f9a))
                    .line_height(px(19.))
                    .child(fallo),
            );
        }

        // Las versiones instaladas.
        let instaladas = self.installed.clone();
        if !instaladas.is_empty() {
            let mut lista = div().flex().flex_col();
            for (i, tag) in instaladas.iter().enumerate() {
                let en_uso = actual.as_ref() == Some(tag);
                let de_fantastic = es_fantastic(tag);
                let borrable = !en_uso
                    && self.instances_using(tag).is_empty()
                    && !self.removing.contains(tag)
                    && instalando.as_ref().map(|(t, _)| t) != Some(tag);
                let mut fila = div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .py(px(10.))
                    .when(i > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.06)))
                    .child(
                        texto(
                            14.,
                            FontWeight::BOLD,
                            c(if de_fantastic { TINTA } else { TENUE }),
                        )
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(nombre_version(tag)),
                    );
                if en_uso {
                    fila = fila.child(sello("En uso", VERDE_AGUA_TEXTO));
                } else if de_fantastic {
                    let t = tag.clone();
                    fila = fila.child(
                        boton(ElementId::named_usize("version-usar", i), NOCHE, Tam::Chico)
                            .child("Usar")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.fantastic_usar_version(t.clone());
                                cx.notify();
                            })),
                    );
                }
                if self.removing.contains(tag) {
                    fila = fila.child(sello("Borrando…", ORO_CLARO));
                } else if !en_uso {
                    let t = tag.clone();
                    let b = boton(
                        ElementId::named_usize("version-borrar", i),
                        PELIGRO,
                        Tam::Chico,
                    )
                    .child(icono("papelera", 14., c(PELIGRO.letra)))
                    .child("Borrar");
                    fila = fila.child(if borrable {
                        b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.remove(&t);
                            cx.notify();
                        }))
                    } else {
                        apagado(b)
                    });
                }
                lista = lista.child(fila);
            }
            panel = panel
                .child(titulo("Versiones descargadas"))
                .child(lista)
                .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(
                "Tus mundos no se borran: están en la carpeta de la instalación, no en la versión.",
            ));
        }
        panel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_versiones_de_fantastic_son_las_nightly_desde_el_1_de_diciembre() {
        assert!(es_fantastic("nightly-2026-12-01-ec8942f"));
        assert!(es_fantastic("nightly-2027-01-15-0c02067"));
        assert!(!es_fantastic("nightly-2026-11-22-f1bb66f"));
        assert!(!es_fantastic("v0.2.81"));
        assert_eq!(
            nombre_version("nightly-2026-12-01-ec8942f"),
            "Fantastic Edition · 1 dic · ec8942f"
        );
        assert_eq!(
            nombre_version("nightly-2026-11-22-f1bb66f"),
            "Horizon (vieja) · 22 nov · f1bb66f"
        );
        assert_eq!(nombre_version("v0.2.81"), "Horizon (vieja) · v0.2.81");
    }
}

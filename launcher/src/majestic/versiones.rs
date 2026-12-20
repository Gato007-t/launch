//! Las versiones del juego en Majestic Launcher: qué versión juega la instalación elegida,
//! actualizarla, usar otra y borrar las viejas.
//!
//! Las Nightly de antes del cambio a Majestic (19 de diciembre de 2026) son de la edición anterior:
//! se ven como «Versión vieja» y solo se pueden borrar. Una vieja nunca se queda elegida mientras
//! haya una de Majestic Edition instalada ([`Launcher::majestic_seguir_ultima`]): la regla de
//! siempre deja una elección a mano donde está aunque llegue una versión nueva (`Settings::pick`,
//! `following`), y la instalación se quedaría en la vieja.
use super::*;
use horizon_launcher::instances::Channel;

/// La fecha de la primera Nightly de Majestic Edition (las de antes son de la edición anterior).
const PRIMERA: &str = "2026-12-19";

/// Si `tag` es una versión de Majestic Edition: una Nightly de este repo, desde [`PRIMERA`].
pub(crate) fn es_majestic(tag: &str) -> bool {
    horizon_launcher::nightly::date_of(tag).is_some_and(|fecha| fecha >= PRIMERA)
}

/// Cómo se nombra una versión en pantalla: «Majestic Edition · 19 dic · ec8942f», o «Versión
/// vieja · 22 nov» para las de antes.
pub(crate) fn nombre_version(tag: &str) -> String {
    let Some(fecha) = horizon_launcher::nightly::date_of(tag) else {
        return format!("Versión vieja · {tag}");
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
    let quien = if es_majestic(tag) {
        "Majestic Edition"
    } else {
        "Versión vieja"
    };
    if commit.is_empty() {
        format!("{quien} · {dia} {mes}")
    } else {
        format!("{quien} · {dia} {mes} · {commit}")
    }
}

impl Launcher {
    /// La versión de Majestic Edition más nueva que está instalada (`installed` va de la más
    /// nueva a la más vieja).
    fn majestic_ultima(&self) -> Option<String> {
        self.installed.iter().find(|t| es_majestic(t)).cloned()
    }

    /// Si la instalación elegida (una de Majestic, no de Java) juega una versión vieja y hay una de
    /// Majestic Edition instalada: deja de fijar la suya y juega la más nueva, siguiendo
    /// las que vengan. Se llama en cada dibujo: no cambia nada si no hace falta.
    pub(super) fn majestic_seguir_ultima(&mut self) {
        if self.majestic.sin_seguir {
            return;
        }
        let Some(inst) = self.selected_instance().cloned() else {
            return;
        };
        if inst.java.is_some() || self.selected().is_some_and(|t| es_majestic(t)) {
            return;
        }
        let Some(ultima) = self.majestic_ultima() else {
            return;
        };
        if inst.version.is_some() || inst.channel == Channel::Stable {
            let hecho = horizon_launcher::instances::edit(&inst.id, |meta| {
                meta.version = None;
                meta.channel = None;
            });
            if let Err(e) = hecho {
                // Dicho una vez, sin volver a probar en cada dibujo.
                self.majestic.sin_seguir = true;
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
    fn majestic_usar_version(&mut self, tag: String) {
        if let Some(inst) = self.selected_instance().cloned() {
            if inst.version.is_some() {
                let _ = horizon_launcher::instances::edit(&inst.id, |meta| meta.version = None);
                self.reload_instances();
            }
        }
        if self.majestic_ultima().as_ref() == Some(&tag) {
            self.settings.selected = Some(tag.clone());
            self.settings.following = Some(tag);
        } else {
            self.settings.selected = Some(tag);
            self.settings.following = None;
        }
        self.save_settings();
    }

    /// La versión del juego de la instalación elegida: cuál juega, actualizar, los errores y las
    /// versiones instaladas con Usar y Borrar.
    pub(super) fn majestic_panel_versiones(&mut self, cx: &mut Context<Self>) -> Div {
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
                LILA,
            ),
            (Some(tag), None) if es_majestic(tag) => {
                (format!("Juega {}", nombre_version(tag)), VERDE_TEXTO)
            }
            (Some(tag), None) => (
                format!(
                    "Juega {}. Descarga la de Majestic Edition.",
                    nombre_version(tag)
                ),
                ROJO,
            ),
            (None, None) => ("Aún no hay una versión descargada.".to_string(), SUAVE),
        };
        let mut acciones = div().flex().items_center().gap(px(12.));
        if instalando.is_none() {
            if let Some(release) = nueva.clone() {
                acciones = acciones.child(
                    boton("version-actualizar", Tono::Principal, Tam::Chico)
                        .child(icono("descargar", 15., c(Tono::Principal.letra())))
                        .child(format!("Actualizar a {}", nombre_version(&release.tag)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.install_update();
                            cx.notify();
                        })),
                );
            }
            acciones = acciones.child(
                boton("version-buscar", Tono::Secundario, Tam::Chico)
                    .child(icono("recargar", 15., c(Tono::Secundario.letra())))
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
                texto(13., FontWeight::BOLD, c(ROJO))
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
                let de_majestic = es_majestic(tag);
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
                            c(if de_majestic { TINTA } else { TENUE }),
                        )
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(nombre_version(tag)),
                    );
                if en_uso {
                    fila = fila.child(sello("En uso", VERDE_TEXTO));
                } else if de_majestic {
                    let t = tag.clone();
                    fila = fila.child(
                        boton(
                            ElementId::named_usize("version-usar", i),
                            Tono::Secundario,
                            Tam::Chico,
                        )
                        .child("Usar")
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.majestic_usar_version(t.clone());
                                cx.notify();
                            },
                        )),
                    );
                }
                if self.removing.contains(tag) {
                    fila = fila.child(sello("Borrando…", AMBAR));
                } else if !en_uso {
                    let t = tag.clone();
                    let b = boton(
                        ElementId::named_usize("version-borrar", i),
                        Tono::Peligro,
                        Tam::Chico,
                    )
                    .child(icono("papelera", 14., c(Tono::Peligro.letra())))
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
    fn las_versiones_de_majestic_son_las_nightly_desde_el_19_de_diciembre() {
        assert!(es_majestic("nightly-2026-12-19-ec8942f"));
        assert!(es_majestic("nightly-2027-01-15-0c02067"));
        assert!(!es_majestic("nightly-2026-12-03-f53b59b"));
        assert!(!es_majestic("v0.2.81"));
        assert_eq!(
            nombre_version("nightly-2026-12-19-ec8942f"),
            "Majestic Edition · 19 dic · ec8942f"
        );
        assert_eq!(
            nombre_version("nightly-2026-11-22-f1bb66f"),
            "Versión vieja · 22 nov · f1bb66f"
        );
        assert_eq!(nombre_version("v0.2.81"), "Versión vieja · v0.2.81");
    }
}

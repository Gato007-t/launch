//! Las versiones del juego en Majestic Launcher: qué versión juega la instancia elegida,
//! descargar otra (más nueva o más vieja), usarla y borrar las que sobran.
//!
//! Las Nightly de antes del cambio a Majestic (19 de diciembre de 2026) son de la edición anterior:
//! se ven como «Versión vieja» y solo se pueden borrar. Una vieja nunca se queda elegida mientras
//! haya una de Majestic Edition descargada ([`Launcher::majestic_seguir_ultima`]).
use super::*;
use horizon_launcher::backend::Release;
use horizon_launcher::instances::Channel;

/// La fecha de la primera Nightly de Majestic Edition (las de antes son de la edición anterior).
const PRIMERA: &str = "2026-12-19";

/// Si `tag` es una versión de Majestic Edition: una Nightly de este repo, desde [`PRIMERA`].
pub(crate) fn es_majestic(tag: &str) -> bool {
    horizon_launcher::nightly::date_of(tag).is_some_and(|fecha| fecha >= PRIMERA)
}

/// El día de una versión, en corto: «24 dic».
fn dia(tag: &str) -> Option<String> {
    let fecha = horizon_launcher::nightly::date_of(tag)?;
    let mes = [
        "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
    ];
    let n: usize = fecha.get(5..7)?.parse().ok()?;
    let dia = fecha.get(8..10)?.trim_start_matches('0');
    Some(format!("{dia} {}", mes.get(n.checked_sub(1)?)?))
}

/// Cómo se nombra una versión en pantalla: «Majestic 26.4.1 · 24 dic», o «Versión vieja · 22 nov»
/// para las de antes.
pub(crate) fn nombre_version(tag: &str) -> String {
    let que = if es_majestic(tag) {
        edicion::Edicion::majestic(Some(tag)).corta()
    } else {
        "Versión vieja".into()
    };
    match dia(tag) {
        Some(dia) => format!("{que} · {dia}"),
        None => format!("{que} · {tag}"),
    }
}

/// El nombre de `v` en la lista `entre`: con su hora si hay otra del mismo día.
pub(super) fn nombre_entre(v: &Version, entre: &[Version]) -> String {
    let nombre = nombre_version(&v.tag);
    let mismo_dia = |x: &&Version| dia(&x.tag) == dia(&v.tag) && dia(&v.tag).is_some();
    if entre.iter().filter(mismo_dia).count() < 2 {
        return nombre;
    }
    match v.release.as_ref().and_then(hora) {
        Some(hora) => format!("{nombre}, {hora}"),
        // Una descargada que ya no se publica no sabe su hora: su sitio entre las de ese día.
        None => {
            let antes = entre
                .iter()
                .filter(mismo_dia)
                .rev()
                .position(|x| x.tag == v.tag);
            format!("{nombre} ({})", antes.unwrap_or(0) + 1)
        }
    }
}

/// La hora a la que se publicó, en la del ordenador.
fn hora(r: &Release) -> Option<String> {
    let utc = chrono::NaiveDateTime::parse_from_str(
        &format!("{} {}", r.date.get(..10)?, r.time),
        "%Y-%m-%d %H:%M",
    )
    .ok()?
    .and_utc();
    Some(
        utc.with_timezone(&chrono::Local)
            .format("%H:%M")
            .to_string(),
    )
}

impl Launcher {
    /// Las versiones de Majestic Edition que hay: las publicadas y las descargadas que ya no se
    /// publican, de la más nueva a la más vieja.
    pub(super) fn majestic_versiones(&self) -> Vec<Version> {
        let publicadas = match &self.releases {
            Load::Ready(lista) => lista.as_slice(),
            _ => &[],
        };
        juntar(publicadas, &self.installed)
    }

    /// La versión más nueva que se puede descargar.
    pub(super) fn majestic_publicada(&self, tag: Option<&str>) -> Option<Release> {
        let Load::Ready(lista) = &self.releases else {
            return None;
        };
        lista
            .iter()
            .filter(|r| r.asset.is_some() && es_majestic(&r.tag))
            .find(|r| tag.is_none_or(|t| t == r.tag))
            .cloned()
    }

    /// Si la instancia elegida (una de Majestic, no de Java) juega una versión de la edición
    /// anterior y hay una de Majestic Edition descargada: deja de fijar la suya y juega la más
    /// nueva. Se llama en cada dibujo: no cambia nada si no hace falta, y nunca toca una versión de
    /// Majestic elegida a mano, aunque aún se esté descargando.
    pub(super) fn majestic_seguir_ultima(&mut self) {
        if self.majestic.sin_seguir {
            return;
        }
        let Some(inst) = self.selected_instance() else {
            return;
        };
        if inst.java.is_some()
            || self.selected().is_some_and(|t| es_majestic(t))
            || inst.version.as_deref().is_some_and(es_majestic)
        {
            return;
        }
        let Some(ultima) = self.installed.iter().find(|t| es_majestic(t)).cloned() else {
            return;
        };
        let inst = inst.clone();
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

    /// La instancia elegida juega `tag`, ya descargada. Una que no es la última se queda fijada en
    /// ella; la última deja la instancia siguiendo a las que se descarguen. (Antes solo cambiaba la
    /// versión elegida del launcher, que una instancia sin versión fija no mira: volvía sola a la
    /// más nueva y no se podía jugar una anterior.)
    fn majestic_usar_version(&mut self, tag: String) {
        let Some(id) = self.selected_instance().map(|i| i.id.clone()) else {
            return;
        };
        self.install_error = None;
        match horizon_launcher::instances::use_version_for(&id, &tag) {
            Ok(()) => self.reload_instances(),
            Err(e) => self.install_error = Some((tag, e)),
        }
    }

    /// La versión del juego de la instancia elegida: cuál juega, la nueva si la hay, los errores y
    /// todas las que se pueden usar, descargar o borrar.
    pub(super) fn majestic_panel_versiones(&mut self, cx: &mut Context<Self>) -> Div {
        let actual = self.selected().cloned();
        let fija = self.selected_instance().and_then(|i| i.version.clone());
        let instalando = self.installing.clone();
        let hay_nueva = self.majestic_hay_nuevo();
        let mut panel = div().flex().flex_col().gap(px(12.));

        let (linea, color) = match (&actual, &fija) {
            (Some(tag), Some(_)) => (format!("Fijada en {}", nombre_version(tag)), AMBAR),
            (Some(tag), None) => (nombre_version(tag), TINTA),
            (None, Some(tag)) => (format!("Falta {}", nombre_version(tag)), AMBAR),
            (None, None) => ("Sin descargar".to_string(), SUAVE),
        };
        let mut acciones = div().flex().flex_wrap().items_center().gap(px(10.));
        if hay_nueva {
            acciones = acciones.child(
                boton("version-nueva", Tono::Principal, Tam::Chico)
                    .child(icono("campana", 15., c(Tono::Principal.letra())))
                    .child("Ver la actualización")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic.novedades.panel = Some(novedades::Panel::Nuevo);
                        cx.notify();
                    })),
            );
        }
        let buscar = boton("version-buscar", Tono::Secundario, Tam::Chico)
            .child(icono("recargar", 15., c(Tono::Secundario.letra())))
            .child(if self.checking_updates {
                "Buscando…"
            } else {
                "Buscar versiones"
            });
        acciones = acciones.child(if self.checking_updates {
            apagado(buscar)
        } else {
            buscar.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.update_error = None;
                this.check_updates(true);
                cx.notify();
            }))
        });
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    texto(14., FontWeight::BOLD, c(color))
                        .flex_1()
                        .min_w_0()
                        .line_height(px(20.))
                        .child(linea),
                )
                .child(acciones),
        );
        // Lo que falló, dicho (antes no se veía nada).
        let fallo = self
            .install_error
            .as_ref()
            .map(|(tag, e)| format!("No se pudo con {}: {e}", nombre_version(tag)))
            .or_else(|| {
                self.update_error
                    .as_ref()
                    .map(|e| format!("No se pudo buscar versiones: {e}"))
            });
        if let Some(fallo) = fallo {
            panel = panel.child(
                texto(13., FontWeight::BOLD, c(ROJO_TEXTO))
                    .line_height(px(19.))
                    .child(fallo),
            );
        }

        let versiones = self.majestic_versiones();
        if versiones.is_empty() {
            return panel.child(texto(13.5, FontWeight::NORMAL, c(TENUE)).child(
                match &self.releases {
                    Load::Loading => "Buscando versiones…",
                    _ => "Sin internet para leer las versiones.",
                },
            ));
        }
        let nombres: Vec<String> = versiones
            .iter()
            .map(|v| nombre_entre(v, &versiones))
            .collect();
        let mut lista = div().flex().flex_col();
        for (i, (v, nombre)) in versiones.into_iter().zip(nombres).enumerate() {
            let en_uso = actual.as_ref() == Some(&v.tag);
            let de_majestic = es_majestic(&v.tag);
            let bajando = instalando
                .as_ref()
                .filter(|(t, _)| *t == v.tag)
                .map(|(_, p)| *p);
            let en_cola = self.install_queue.iter().any(|q| q.release.tag == v.tag);
            let usan: Vec<String> = self
                .instances_using(&v.tag)
                .into_iter()
                .map(str::to_owned)
                .collect();
            let mut detalle: Vec<String> = Vec::new();
            if i == 0 {
                detalle.push("la más nueva".into());
            }
            if v.instalada {
                detalle.push("descargada".into());
            } else if let Some((_, peso)) = v.release.as_ref().and_then(|r| r.asset.as_ref()) {
                detalle.push(format!("{} MB", peso.div_ceil(1_000_000)));
            }
            if !usan.is_empty() {
                detalle.push(format!("la usa {}", usan.join(", ")));
            }
            let mut fila = div()
                .flex()
                .items_center()
                .gap(px(10.))
                .py(px(10.))
                .when(i > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.06)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            texto(
                                14.,
                                FontWeight::BOLD,
                                c(if de_majestic { TINTA } else { TENUE }),
                            )
                            .truncate()
                            .child(nombre),
                        )
                        .child(
                            texto(12.5, FontWeight::NORMAL, c(TENUE))
                                .truncate()
                                .child(detalle.join(" · ")),
                        ),
                );
            if v.release.as_ref().is_some_and(|r| !r.body.is_empty()) {
                let t = v.tag.clone();
                fila = fila.child(
                    boton(
                        ElementId::named_usize("version-notas", i),
                        Tono::Secundario,
                        Tam::Chico,
                    )
                    .child("Notas")
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.majestic.novedades.panel =
                                Some(novedades::Panel::Notas(t.clone()));
                            cx.notify();
                        },
                    )),
                );
            }
            if let Some(p) = bajando {
                fila = fila
                    .child(
                        texto(13., FontWeight::BOLD, c(LILA))
                            .child(format!("{:.0} %", (p * 100.).min(100.))),
                    )
                    .child(div().w(px(120.)).child(progreso(p)));
            } else if en_cola {
                fila = fila.child(sello("En cola", AMBAR));
            } else if self.removing.contains(&v.tag) {
                fila = fila.child(sello("Borrando…", AMBAR));
            } else if v.instalada {
                if en_uso {
                    fila = fila.child(sello("En uso", VERDE_TEXTO));
                } else if de_majestic {
                    let t = v.tag.clone();
                    fila = fila.child(
                        boton(
                            ElementId::named_usize("version-usar", i),
                            Tono::Principal,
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
                // La que juega alguna instancia no se borra.
                if usan.is_empty() {
                    let t = v.tag.clone();
                    fila = fila.child(
                        boton(
                            ElementId::named_usize("version-borrar", i),
                            Tono::Secundario,
                            Tam::Chico,
                        )
                        .child(icono("papelera", 15., c(ROJO_TEXTO)))
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.remove(&t);
                                cx.notify();
                            },
                        )),
                    );
                }
            } else if let Some(release) = v.release.filter(|r| r.asset.is_some()) {
                fila = fila.child(
                    boton(
                        ElementId::named_usize("version-descargar", i),
                        Tono::Secundario,
                        Tam::Chico,
                    )
                    .child(icono("descargar", 15., c(Tono::Secundario.letra())))
                    .child("Descargar y usar")
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            this.install_error = None;
                            this.install(&release);
                            cx.notify();
                        },
                    )),
                );
            }
            lista = lista.child(fila);
        }
        panel.child(lista)
    }
}

/// Una versión del juego: publicada, descargada o las dos cosas.
pub(super) struct Version {
    pub tag: String,
    pub instalada: bool,
    pub release: Option<Release>,
}

fn juntar(publicadas: &[Release], instaladas: &[String]) -> Vec<Version> {
    let mut v: Vec<Version> = publicadas
        .iter()
        .filter(|r| es_majestic(&r.tag))
        .map(|r| Version {
            tag: r.tag.clone(),
            instalada: instaladas.contains(&r.tag),
            release: Some(r.clone()),
        })
        .collect();
    for tag in instaladas {
        if !v.iter().any(|x| x.tag == *tag) {
            v.push(Version {
                tag: tag.clone(),
                instalada: true,
                release: None,
            });
        }
    }
    // Dos del mismo día se quedan como vienen en la lista, que sabe la hora.
    v.sort_by(|a, b| backend::compare_versions(&b.tag, &a.tag));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_ven_las_publicadas_y_las_descargadas_de_la_mas_nueva_a_la_mas_vieja() {
        let r = |tag: &str| Release {
            tag: tag.into(),
            ..Default::default()
        };
        let v = juntar(
            &[
                r("nightly-2026-12-24-6dc3589"),
                r("nightly-2026-12-24-fde87b0"),
                r("nightly-2026-12-20-0f6ab4a"),
                r("nightly-2026-12-03-f53b59b"),
            ],
            &[
                "nightly-2026-12-22-aaaaaaa".into(),
                "nightly-2026-12-20-0f6ab4a".into(),
                "nightly-2026-11-22-f1bb66f".into(),
            ],
        );
        let vistas: Vec<(&str, bool)> = v.iter().map(|x| (x.tag.as_str(), x.instalada)).collect();
        assert_eq!(
            vistas,
            [
                ("nightly-2026-12-24-6dc3589", false),
                ("nightly-2026-12-24-fde87b0", false),
                ("nightly-2026-12-22-aaaaaaa", true),
                ("nightly-2026-12-20-0f6ab4a", true),
                ("nightly-2026-11-22-f1bb66f", true),
            ]
        );
    }

    #[test]
    fn las_versiones_de_majestic_son_las_nightly_desde_el_19_de_diciembre() {
        assert!(es_majestic("nightly-2026-12-19-ec8942f"));
        assert!(es_majestic("nightly-2027-01-15-0c02067"));
        assert!(!es_majestic("nightly-2026-12-03-f53b59b"));
        assert!(!es_majestic("v0.2.81"));
        assert_eq!(
            nombre_version("nightly-2026-12-19-ec8942f"),
            format!(
                "Majestic {} · 19 dic",
                horizon_platform::version::VANILLA_VERSION
            )
        );
        assert_eq!(
            nombre_version("nightly-2026-11-22-f1bb66f"),
            "Versión vieja · 22 nov"
        );
        assert_eq!(nombre_version("v0.2.81"), "Versión vieja · v0.2.81");
    }

    #[test]
    fn dos_del_mismo_dia_no_se_llaman_igual() {
        let v = |tag: &str| Version {
            tag: tag.into(),
            instalada: true,
            release: None,
        };
        let todas = [
            v("nightly-2026-12-24-6dc3589"),
            v("nightly-2026-12-24-fde87b0"),
            v("nightly-2026-12-20-0f6ab4a"),
        ];
        let nombres: Vec<String> = todas.iter().map(|x| nombre_entre(x, &todas)).collect();
        assert!(nombres[0].ends_with("24 dic (2)"), "{nombres:?}");
        assert!(nombres[1].ends_with("24 dic (1)"), "{nombres:?}");
        assert!(nombres[2].ends_with("20 dic"), "{nombres:?}");
    }
}

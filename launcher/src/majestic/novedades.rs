//! Las versiones nuevas: nada se instala solo. Cuando sale una versión del juego o del launcher,
//! Inicio lo dice, la barra de arriba enseña una campana y este panel cuenta qué trae (las notas
//! del parche) con «Actualizar ahora» y «Más tarde». Las notas de una versión cualquiera se abren
//! también desde Instancias.
use super::*;
use horizon_launcher::backend::Release;
use horizon_launcher::dist::majestic::KeptLauncher;
use horizon_launcher::majestic_update;

/// Qué enseña el panel.
#[derive(Clone, PartialEq)]
pub(crate) enum Panel {
    /// Lo nuevo que hay: juego y launcher.
    Nuevo,
    /// Las notas de una versión del juego.
    Notas(String),
}

#[derive(Default)]
pub(crate) struct Novedades {
    pub panel: Option<Panel>,
    /// El launcher publicado, si no es este.
    pub launcher: Option<KeptLauncher>,
}

/// Una línea de las notas, ya sin las marcas de Markdown.
#[derive(Debug, PartialEq)]
enum Linea {
    Titulo(String),
    Seccion(String),
    Punto(String),
    Texto(String),
}

/// `s` sin negritas, comillas de código ni direcciones de enlaces.
fn limpia(s: &str) -> String {
    let mut fuera = String::new();
    let mut resto = s;
    while let Some(i) = resto.find('[') {
        let (antes, desde) = resto.split_at(i);
        let enlace = desde[1..].split_once("](").and_then(|(nombre, r)| {
            let (_, r) = r.split_once(')')?;
            (!nombre.contains('[')).then_some((nombre, r))
        });
        fuera.push_str(antes);
        match enlace {
            Some((nombre, r)) => {
                fuera.push_str(nombre);
                resto = r;
            }
            None => {
                fuera.push('[');
                resto = &desde[1..];
            }
        }
    }
    fuera.push_str(resto);
    fuera.replace("**", "").replace('`', "").trim().to_string()
}

/// Las líneas de unas notas. Las que nombran el proyecto del que viene el motor (las hay en las
/// versiones de antes) no son para el jugador; un apartado que se queda sin nada, tampoco sale.
fn lineas(notas: &str) -> Vec<Linea> {
    let mut v = todas_las_lineas(notas);
    v.retain(|l| match l {
        Linea::Titulo(t) | Linea::Seccion(t) | Linea::Punto(t) | Linea::Texto(t) => {
            !t.contains(super::avisos::ORIGEN)
        }
    });
    let vacio = |v: &[Linea], i: usize| {
        matches!(v[i], Linea::Seccion(_)) && matches!(v.get(i + 1), None | Some(Linea::Seccion(_)))
    };
    for i in (0..v.len()).rev() {
        if vacio(&v, i) {
            v.remove(i);
        }
    }
    v
}

fn todas_las_lineas(notas: &str) -> Vec<Linea> {
    let mut v: Vec<Linea> = Vec::new();
    // Una línea que sigue a otra es del mismo párrafo o del mismo punto.
    let mut sigue = false;
    for linea in notas.lines() {
        let l = linea.trim();
        if l.is_empty() {
            sigue = false;
            continue;
        }
        let nueva = if let Some(t) = l.strip_prefix("# ") {
            Linea::Titulo(limpia(t))
        } else if l.starts_with("##") {
            Linea::Seccion(limpia(l.trim_start_matches('#')))
        } else if let Some(t) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")) {
            Linea::Punto(limpia(t))
        } else {
            let texto = limpia(l);
            if sigue {
                if let Some(Linea::Punto(t) | Linea::Texto(t)) = v.last_mut() {
                    t.push(' ');
                    t.push_str(&texto);
                    continue;
                }
            }
            Linea::Texto(texto)
        };
        sigue = matches!(nueva, Linea::Punto(_) | Linea::Texto(_));
        v.push(nueva);
    }
    v
}

/// Las notas de un parche, dibujadas.
fn notas(texto_notas: &str) -> Div {
    let mut d = div().flex().flex_col().gap(px(8.));
    let v = lineas(texto_notas);
    if v.is_empty() {
        return d.child(
            texto(14., FontWeight::NORMAL, c(TENUE)).child("Esta versión no trae notas escritas."),
        );
    }
    for l in v {
        let parrafo = |t: String| {
            texto(14., FontWeight::NORMAL, c(SUAVE))
                .min_w_0()
                .line_height(px(21.))
                .child(t)
        };
        d = d.child(match l {
            Linea::Titulo(t) => titular(18., c(TINTA)).child(t),
            Linea::Seccion(t) => texto(14.5, FontWeight::BOLD, c(LILA)).mt(px(8.)).child(t),
            Linea::Punto(t) => div()
                .flex()
                .items_start()
                .gap(px(12.))
                .child(div().flex_none().mt(px(8.)).size(px(5.)).bg(c(VIOLETA)))
                .child(parrafo(t).flex_1()),
            Linea::Texto(t) => parrafo(t),
        });
    }
    d
}

impl Launcher {
    /// Si hay un launcher nuevo, por la lista que se acaba de leer.
    pub(crate) fn majestic_mirar_launcher(&mut self) {
        self.majestic.novedades.launcher = majestic_update::nueva();
    }

    /// La versión del juego que ofrece el aviso: la nueva que aún no se ha descargado.
    fn majestic_juego_nuevo(&self) -> Option<&Release> {
        self.updates
            .horizon
            .as_ref()
            .filter(|r| versiones::es_majestic(&r.tag))
    }

    /// Cómo se llama lo nuevo que hay ahora, para recordar que se dejó para más tarde.
    fn majestic_nuevo_id(&self) -> Option<String> {
        let juego = self.majestic_juego_nuevo().map(|r| r.tag.as_str());
        let launcher = (self.majestic.novedades.launcher.as_ref()).map(|l| l.commit.as_str());
        match (juego, launcher) {
            (None, None) => None,
            (j, l) => Some(format!("{} {}", j.unwrap_or("-"), l.unwrap_or("-"))),
        }
    }

    /// Hay algo nuevo (la campana de la barra).
    pub(super) fn majestic_hay_nuevo(&self) -> bool {
        self.majestic_nuevo_id().is_some()
    }

    /// Descarga la versión nueva del juego para la instancia elegida: la que sigue a la última
    /// pasa a la nueva, y la que tenía otra elegida a mano también, porque se ha pedido.
    pub(super) fn majestic_actualizar_juego(&mut self) {
        let Some(release) = self.majestic_juego_nuevo().cloned() else {
            return;
        };
        let fija = self
            .selected_instance()
            .is_some_and(|i| i.java.is_none() && i.version.is_some());
        if fija {
            self.install(&release);
        } else {
            self.install_update();
        }
    }

    /// Baja el launcher nuevo, lo comprueba y lo pone en su sitio; luego solo falta reiniciar.
    fn majestic_actualizar_launcher(&mut self, cx: &mut Context<Self>) {
        let Some(nuevo) = self.majestic.novedades.launcher.clone() else {
            return;
        };
        if matches!(
            self.self_update,
            SelfUpdate::Downloading(..) | SelfUpdate::Ready(_)
        ) {
            return;
        }
        self.self_update = SelfUpdate::Downloading(nuevo.commit.clone(), 0.);
        let tx = self.tx.clone();
        let version = nuevo.commit.clone();
        cx.spawn(async move |this, cx| {
            let hecho = cx
                .background_spawn(async move {
                    let bajado = majestic_update::bajar(&nuevo, |p| {
                        let _ = tx.send(Msg::LauncherProgress(p));
                    })?;
                    majestic_update::poner(&bajado)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.self_update = match hecho {
                    Ok(()) => SelfUpdate::Ready(version),
                    Err(e) => SelfUpdate::Failed(e),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn majestic_reiniciar(&mut self, cx: &mut Context<Self>) {
        let tx = self.tx.clone();
        let fallo = move |por_que| {
            let _ = tx.send(Msg::LauncherRestartFailed(por_que));
        };
        internet::restart(false, fallo, cx)
    }

    /// El aviso de Inicio: qué hay nuevo, con «Ver qué trae» y «Más tarde».
    pub(super) fn majestic_aviso_nuevo(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let id = self.majestic_nuevo_id()?;
        if self.settings.majestic_dismissed.as_ref() == Some(&id) {
            return None;
        }
        let juego = self.majestic_juego_nuevo().map(|r| r.tag.clone());
        let nombre = match &juego {
            Some(tag) => versiones::nombre_version(tag),
            None => "Majestic Launcher".into(),
        };
        let bajando = self.installing.as_ref().map(|(_, p)| *p);
        Some(
            div()
                .w(px(330.))
                .p(px(18.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .bg(ca(FONDO, 0.88))
                .border_1()
                .border_color(ca(VIOLETA, 0.45))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(icono("campana", 17., c(VIOLETA)))
                        .child(
                            texto(15., FontWeight::SEMIBOLD, c(0xffffff))
                                .child("Actualización disponible"),
                        ),
                )
                .child(texto(13.5, FontWeight::NORMAL, c(SUAVE)).child(nombre))
                .child(match bajando {
                    Some(p) => progreso(p),
                    None => div()
                        .flex()
                        .gap(px(10.))
                        .child(
                            boton("nuevo-ver", Tono::Principal, Tam::Chico)
                                .child("Ver qué trae")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.majestic.novedades.panel = Some(Panel::Nuevo);
                                    cx.notify();
                                })),
                        )
                        .child(
                            boton("nuevo-tarde", Tono::Secundario, Tam::Chico)
                                .child("Más tarde")
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.settings.majestic_dismissed = Some(id.clone());
                                    this.save_settings();
                                    cx.notify();
                                })),
                        ),
                }),
        )
    }

    /// El panel de las novedades, encima de todo, si está abierto.
    pub(super) fn majestic_novedades(
        &mut self,
        ancho: f32,
        alto: f32,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let panel = self.majestic.novedades.panel.clone()?;
        let mut cuerpo_notas = div()
            .id("novedades-notas")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(22.))
            .pr(px(10.));
        let cabecera = match &panel {
            Panel::Nuevo => "Actualización disponible",
            Panel::Notas(_) => "Notas del parche",
        };
        match &panel {
            Panel::Nuevo => {
                let mut algo = false;
                if let Some(release) = self.majestic_juego_nuevo().cloned() {
                    algo = true;
                    let peso = release.asset.as_ref().map(|(_, n)| *n);
                    let accion = match &self.installing {
                        Some((_, p)) => div().w(px(190.)).child(progreso(*p)),
                        None => div().child(
                            boton("novedades-juego", Tono::Principal, Tam::Normal)
                                .child("Actualizar ahora")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.majestic_actualizar_juego();
                                    cx.notify();
                                })),
                        ),
                    };
                    cuerpo_notas = cuerpo_notas.child(novedad(
                        &versiones::nombre_version(&release.tag),
                        peso,
                        accion,
                        &release.body,
                    ));
                }
                if let Some(nuevo) = self.majestic.novedades.launcher.clone() {
                    algo = true;
                    let accion = match &self.self_update {
                        SelfUpdate::Downloading(_, p) => div().w(px(190.)).child(progreso(*p)),
                        SelfUpdate::Ready(_) => div().child(
                            boton("novedades-reiniciar", Tono::Principal, Tam::Normal)
                                .child("Reiniciar el launcher")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.majestic_reiniciar(cx);
                                })),
                        ),
                        _ => div().child(
                            boton("novedades-launcher", Tono::Principal, Tam::Normal)
                                .child("Actualizar ahora")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.majestic_actualizar_launcher(cx);
                                    cx.notify();
                                })),
                        ),
                    };
                    cuerpo_notas = cuerpo_notas.child(novedad(
                        &nuevo.title,
                        Some(nuevo.size),
                        accion,
                        &nuevo.notes,
                    ));
                    if let SelfUpdate::Failed(e) = &self.self_update {
                        cuerpo_notas = cuerpo_notas.child(
                            texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                                .line_height(px(20.))
                                .child(format!("No se pudo actualizar el launcher: {e}")),
                        );
                    }
                }
                if let Some((tag, e)) = &self.install_error {
                    cuerpo_notas = cuerpo_notas.child(
                        texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                            .line_height(px(20.))
                            .child(format!(
                                "No se pudo descargar {}: {e}",
                                versiones::nombre_version(tag)
                            )),
                    );
                }
                if !algo {
                    cuerpo_notas = cuerpo_notas.child(
                        texto(15., FontWeight::NORMAL, c(SUAVE))
                            .child("Ya tienes la última versión del juego y del launcher."),
                    );
                }
            }
            Panel::Notas(tag) => {
                let release = match &self.releases {
                    Load::Ready(lista) => lista.iter().find(|r| &r.tag == tag),
                    _ => None,
                };
                cuerpo_notas = cuerpo_notas.child(novedad(
                    &versiones::nombre_version(tag),
                    None,
                    div(),
                    release.map(|r| r.body.as_str()).unwrap_or_default(),
                ));
            }
        }
        let cerrar = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.majestic.novedades.panel = None;
            cx.notify();
        });
        Some(
            ventana_encima("novedades").child(
                caja_encima((ancho - 80.).min(680.))
                    .max_h(px((alto - 80.).max(320.)))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(14.))
                            .child(icono("campana", 22., c(VIOLETA)))
                            .child(titular(24., c(TINTA)).flex_1().child(cabecera)),
                    )
                    .child(cuerpo_notas)
                    .child(
                        div().flex().flex_none().justify_end().child(
                            boton("novedades-cerrar", Tono::Secundario, Tam::Normal)
                                .child("Cerrar")
                                .on_click(cerrar),
                        ),
                    ),
            ),
        )
    }
}

/// Una versión nueva: su nombre, lo que pesa, su botón y sus notas.
fn novedad(nombre: &str, peso: Option<u64>, accion: Div, notas_md: &str) -> Div {
    div()
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(16.))
                .px(px(20.))
                .py(px(16.))
                .bg(ca(0xffffff, 0.05))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            texto(16., FontWeight::SEMIBOLD, c(0xffffff))
                                .truncate()
                                .child(nombre.to_string()),
                        )
                        .children(peso.map(|n| {
                            texto(13., FontWeight::NORMAL, c(TENUE))
                                .child(format!("{} MB", n.div_ceil(1_000_000)))
                        })),
                )
                .child(accion),
        )
        .child(notas(notas_md))
}

/// Lo de detrás de una ventana encima de la pantalla: la oscurece y para el ratón.
pub(super) fn ventana_encima(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(FONDO, 0.78))
}

/// La caja de una ventana encima de la pantalla.
pub(super) fn caja_encima(ancho: f32) -> Div {
    div()
        .w(px(ancho))
        .p(px(30.))
        .flex()
        .flex_col()
        .gap(px(20.))
        .bg(c(PANEL))
        .border_1()
        .border_color(ca(0xffffff, 0.12))
        .shadow(vec![sombra(0., 18., 60., ca(0x000000, 0.6))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_notas_se_leen_sin_las_marcas() {
        let md = "# Majestic 1.2\n\nUn parche de **rendimiento**.\nSigue aquí.\n\n## Launcher\n\
                  - Ya no se `congela` al\n  preparar\n- Mira [la guía](https://x.y/z)\n";
        assert_eq!(
            lineas(&md),
            [
                Linea::Titulo("Majestic 1.2".into()),
                Linea::Texto("Un parche de rendimiento. Sigue aquí.".into()),
                Linea::Seccion("Launcher".into()),
                Linea::Punto("Ya no se congela al preparar".into()),
                Linea::Punto("Mira la guía".into()),
            ]
        );
        assert_eq!(limpia("lista [x] y [y"), "lista [x] y [y");
    }

    #[test]
    fn las_notas_no_nombran_el_proyecto_de_origen() {
        let md = format!(
            "## Juego\n- Va mejor\n\n## Al día\n\n- 107 parches nuevos de {}: fallos\n",
            crate::majestic::avisos::ORIGEN
        );
        assert_eq!(
            lineas(&md),
            [Linea::Seccion("Juego".into()), Linea::Punto("Va mejor".into())]
        );
        for notas in [
            include_str!("../../NOVEDADES.md"),
            include_str!("../../../tools/majestic/novedades-juego.md"),
        ] {
            assert!(!notas.contains(crate::majestic::avisos::ORIGEN));
            // Para el jugador: lo importante y en corto.
            assert!(todas_las_lineas(notas).len() <= 10, "{notas}");
        }
    }
}

//! Ajustes: general, la cuenta, descargas y versiones, y «acerca de» (qué es Minecraft Rust y por
//! qué la versión se numera así). Cada interruptor cambia el ajuste de verdad y se guarda solo.
use super::*;
use horizon_launcher::backend::WhilePlaying;

const SECCIONES: [(&str, &str, &str); 4] = [
    ("filtro", "General", "Cómo se comporta el launcher."),
    ("usuario", "Cuenta", "Tu cuenta de Minecraft."),
    (
        "descargar",
        "Descargas y versiones",
        "Actualizaciones y la carpeta del juego.",
    ),
    ("info", "Acerca de", "Qué juego abre y de dónde viene."),
];

/// Una fila de ajuste: nombre, explicación y lo que va a la derecha.
fn fila(nombre: &str, detalle: &str, derecha: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(18.))
        .py(px(14.))
        .border_b_1()
        .border_color(ca(0xffffff, 0.06))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(texto(15., FontWeight::EXTRA_BOLD, c(TINTA)).child(nombre.to_string()))
                .child(
                    texto(13., FontWeight::NORMAL, c(TENUE))
                        .line_height(px(19.))
                        .child(detalle.to_string()),
                ),
        )
        .child(derecha)
}

fn explica(icono_nombre: &str, color: u32, titulo_texto: &str, cuerpo_texto: &str) -> Div {
    plano()
        .flex()
        .gap(px(16.))
        .px(px(20.))
        .py(px(18.))
        .child(hueco_icono(icono_nombre, 44., color))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    texto(15.5, FontWeight::EXTRA_BOLD, c(TINTA)).child(titulo_texto.to_string()),
                )
                .child(
                    texto(13.5, FontWeight::NORMAL, c(SUAVE))
                        .line_height(px(21.))
                        .child(cuerpo_texto.to_string()),
                ),
        )
}

/// Por qué la versión del juego (`26.4.1`) se llama así y no 1.21: desde 2026 Mojang numera las
/// versiones por año. Sale de la versión que juega el juego, para no quedarse atrás al
/// sincronizar con Horizon.
fn por_que_version(version: &str) -> (String, String) {
    const ORDEN: [&str; 6] = ["primera", "segunda", "tercera", "cuarta", "quinta", "sexta"];
    let mut partes = version.split('.');
    let (anio, gran, arreglo) = (partes.next(), partes.next(), partes.next());
    let gran_n = gran.and_then(|g| g.parse::<usize>().ok());
    let titulo = format!("¿Por qué {version} y no 1.21?");
    let Some((anio, gran_n)) = anio.zip(gran_n) else {
        return (
            titulo,
            format!(
                "Desde 2026, Mojang numera las versiones por año. {version} viene después de la 1.21: es la más nueva."
            ),
        );
    };
    let gran_texto = match ORDEN.get(gran_n.wrapping_sub(1)) {
        Some(orden) => format!("el {gran_n} es la {orden} gran actualización del año"),
        None => format!("el {gran_n} es su gran actualización número {gran_n}"),
    };
    let arreglo_texto = match arreglo {
        Some(a) => format!(" y el .{a}, su arreglo número {a}"),
        None => String::new(),
    };
    (
        titulo,
        format!(
            "Desde 2026, Mojang numera las versiones por año: {anio} es 20{anio}, {gran_texto}{arreglo_texto}. {version} viene después de la 1.21: es la más nueva."
        ),
    )
}

impl Launcher {
    pub(super) fn majestic_ajustes(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let seccion = (self.majestic.ajustes as usize).min(SECCIONES.len() - 1);
        let mut lateral = div().w(px(250.)).flex_none().flex().flex_col().gap(px(6.));
        for (i, (icono_nombre, nombre, _)) in SECCIONES.iter().enumerate() {
            let on = i == seccion;
            lateral = lateral.child(
                div()
                    .id(ElementId::named_usize("ajustes-seccion", i))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(48.))
                    .px(px(18.))
                    .rounded(px(12.))
                    .cursor_pointer()
                    .when(on, |d| {
                        d.bg(degradado_suave(0.22))
                            .border_1()
                            .border_color(ca(VIOLETA, 0.5))
                    })
                    .when(!on, |d| d.hover(|s| s.bg(ca(0xffffff, 0.03))))
                    .child(icono(
                        icono_nombre,
                        18.,
                        if on { c(LILA) } else { c(TENUE) },
                    ))
                    .child(
                        texto(
                            14.5,
                            FontWeight::BOLD,
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .flex_1()
                        .child(*nombre),
                    )
                    .when(on, |d| d.child(punto(VIOLETA)))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic.ajustes = i as u8;
                        cx.notify();
                    })),
            );
        }
        lateral = lateral.child(div().flex_1()).child(
            plano()
                .px(px(16.))
                .py(px(14.))
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(texto(13., FontWeight::EXTRA_BOLD, c(TINTA)).child("Majestic Launcher"))
                .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(format!(
                    "Versión {} · hecho en Rust",
                    env!("CARGO_PKG_VERSION")
                ))),
        );

        let (_, nombre, sub) = SECCIONES[seccion];
        let mut panel = tarjeta()
            .flex_1()
            .min_w_0()
            .px(px(30.))
            .py(px(24.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.))
                    .mb(px(6.))
                    .child(titular(20., c(0xffffff)).child(nombre))
                    .child(texto(13.5, FontWeight::NORMAL, c(TENUE)).child(sub)),
            );
        panel = match seccion {
            0 => {
                let minimiza = self.settings.while_playing != WhilePlaying::Stay;
                let animaciones = !self.settings.reduce_motion.unwrap_or(false);
                let rendimiento = self.settings.performance.unwrap_or(false);
                panel
                    .child(fila(
                        "Idioma",
                        "El del launcher.",
                        sello("Español", LILA),
                    ))
                    .child(fila(
                        "Minimizar el launcher al jugar",
                        "Se aparta mientras juegas y vuelve al cerrar el juego.",
                        interruptor("ajuste-minimiza", minimiza).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.settings.while_playing = if minimiza {
                                    WhilePlaying::Stay
                                } else {
                                    WhilePlaying::Minimize
                                };
                                this.save_settings();
                                cx.notify();
                            },
                        )),
                    ))
                    .child(fila(
                        "Animaciones",
                        "Los movimientos de la interfaz.",
                        interruptor("ajuste-animaciones", animaciones).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.settings.reduce_motion = Some(animaciones);
                                this.save_settings();
                                cx.notify();
                            },
                        )),
                    ))
                    .child(fila(
                        "Modo rendimiento",
                        "Para PCs flojos: menos efectos en el launcher.",
                        interruptor("ajuste-rendimiento", rendimiento).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.settings.performance = Some(!rendimiento);
                                if !rendimiento {
                                    this.settings.reduce_motion = Some(true);
                                }
                                this.save_settings();
                                cx.notify();
                            },
                        )),
                    ))
            }
            1 => {
                let cuenta = self.majestic_cuenta();
                let tarjeta = plano()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .px(px(20.))
                    .py(px(18.))
                    .child(div().size(px(52.)).child(self.majestic_cabeza(52.)))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                texto(16., FontWeight::EXTRA_BOLD, c(TINTA)).child(
                                    cuenta
                                        .as_ref()
                                        .map(|(n, _)| n.clone())
                                        .unwrap_or_else(|| "Sin cuenta".into()),
                                ),
                            )
                            .child(texto(13., FontWeight::NORMAL, c(TENUE)).child(
                                if cuenta.is_some() {
                                    "Cuenta de Microsoft con Minecraft: Java Edition"
                                } else {
                                    "Inicia sesión para jugar en el servidor"
                                },
                            )),
                    )
                    .child(
                        boton("ajuste-cambiar", Tono::Secundario, Tam::Chico)
                            .child(if cuenta.is_some() { "Cambiar de cuenta" } else { "Iniciar sesión" })
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.start_sign_in();
                                cx.notify();
                            })),
                    )
                    .children(cuenta.map(|(_, uuid)| {
                        boton("ajuste-salir", Tono::Peligro, Tam::Chico)
                            .child("Cerrar sesión")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.majestic_cerrar_sesion(uuid.clone());
                                cx.notify();
                            }))
                    }));
                // Sin la app de Microsoft propia, una sesión guardada no se renueva (dura 24 h).
                let sin_app = horizon_launcher::account::client_id().is_none();
                let aviso = sin_app.then(|| {
                    plano().px(px(20.)).py(px(16.)).child(
                        texto(13.5, FontWeight::BOLD, c(LILA))
                            .line_height(px(20.))
                            .child(
                                "Esta versión aún no tiene la app de Microsoft de Majestic Launcher, así \
                                 que no puede renovar tu sesión: el token de Minecraft dura 24 horas y, \
                                 cuando caduca, el juego abre sin sesión (tus mundos sí; los servidores \
                                 online, no). Se arregla cuando la app esté aprobada por Mojang y su ID \
                                 en launcher/majestic-msa-client-id.txt; entonces inicia sesión otra vez.",
                            ),
                    )
                });
                panel.child(tarjeta).children(aviso).child(fila(
                    "Jugar sin conexión",
                    "Sin internet, el launcher abre el juego con tu sesión guardada para tus mundos de un jugador.",
                    sello("Disponible", VERDE_TEXTO),
                ))
            }
            2 => {
                let nuevas = self.settings.install_new_versions.unwrap_or(true);
                let carpeta = backend::game_home();
                panel
                    .child(
                        plano()
                            .flex()
                            .items_center()
                            .gap(px(18.))
                            .px(px(20.))
                            .py(px(18.))
                            .child(hueco_icono("actualizar", 44., VIOLETA))
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(texto(15., FontWeight::EXTRA_BOLD, c(TINTA)).child(format!(
                                        "Majestic Launcher {}",
                                        env!("CARGO_PKG_VERSION")
                                    )))
                                    .child(
                                        texto(13., FontWeight::NORMAL, c(TENUE))
                                            .line_height(px(19.))
                                            .child("Se actualiza solo: baja la versión nueva en segundo plano y la instala al reiniciar, sin volver a instalar nada."),
                                    ),
                            )
                            .child(
                                boton("ajuste-buscar", Tono::Secundario, Tam::Chico)
                                    .child("Buscar ahora")
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.check_updates(true);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(fila(
                        "Instalar solas las versiones nuevas del juego",
                        "Cuando sale una versión nueva, se descarga sola.",
                        interruptor("ajuste-nuevas", nuevas).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.settings.install_new_versions = Some(!nuevas);
                                this.save_settings();
                                cx.notify();
                            },
                        )),
                    ))
                    .child(fila(
                        "Carpeta del juego",
                        &carpeta.display().to_string(),
                        boton("ajuste-carpeta", Tono::Secundario, Tam::Chico)
                            .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                            .child("Abrir")
                            .on_click(move |_, _, cx| cx.open_with_system(&carpeta)),
                    ))
            }
            _ => panel
                .child(explica(
                    "rayo",
                    VIOLETA,
                    "¿Qué es Majestic Edition?",
                    "Es Minecraft: Java Edition reescrito entero en el lenguaje Rust, sin Java. Mismas reglas y mismos mundos; cambia el motor que lo mueve. Hace falta tu cuenta de Minecraft: la primera vez, el launcher prepara el juego con tus archivos de Minecraft.",
                ))
                .child({
                    let (titulo, cuerpo) =
                        por_que_version(horizon_platform::version::VANILLA_VERSION);
                    explica("calendario", LILA, &titulo, &cuerpo)
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .pt(px(6.))
                        .child(
                            texto(12.5, FontWeight::NORMAL, c(TENUE))
                                .flex_1()
                                .min_w_0()
                                .line_height(px(19.))
                                .child("Majestic está basado en Horizon y es de código abierto, con licencia LGPL-3.0. Minecraft es una marca de Mojang y Microsoft; este launcher no es oficial."),
                        )
                        .child(
                            boton("ajuste-licencias", Tono::Secundario, Tam::Chico)
                                .child("Licencias y código fuente")
                                .on_click(abrir("https://github.com/Gato007-t/launch".into())),
                        ),
                ),
        };
        cuerpo("pantalla-ajustes")
            .child(Self::majestic_cabecera(
                "Ajustes",
                "Los cambios se guardan solos.".into(),
                None,
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .gap(px(22.))
                    .items_start()
                    .child(lateral)
                    .child(panel),
            )
    }

    /// Cerrar la sesión de una cuenta (como el «Sign out» de siempre, en un hilo aparte).
    fn majestic_cerrar_sesion(&mut self, uuid: String) {
        let Some(generation) = self.begin_auth_job(&uuid) else {
            return;
        };
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let mut accounts = Accounts::load();
            let _ = tx.send(Msg::AccountProgress(
                uuid.clone(),
                generation,
                account::session::Phase::SigningOut,
            ));
            let result = accounts
                .remove(account::store(), &uuid)
                .and_then(|()| accounts.save())
                .map(|()| accounts.has_owner(account::store()));
            let _ = tx.send(Msg::AccountRemoved(uuid, generation, result));
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn la_version_se_explica_desde_la_del_juego() {
        let (titulo, cuerpo) = super::por_que_version("26.4.1");
        assert_eq!(titulo, "¿Por qué 26.4.1 y no 1.21?");
        assert_eq!(
            cuerpo,
            "Desde 2026, Mojang numera las versiones por año: 26 es 2026, el 4 es la cuarta gran \
             actualización del año y el .1, su arreglo número 1. 26.4.1 viene después de la 1.21: \
             es la más nueva."
        );
        let (_, cuerpo) = super::por_que_version("26.3");
        assert!(cuerpo.contains("el 3 es la tercera gran actualización del año. 26.3 viene"));
    }
}

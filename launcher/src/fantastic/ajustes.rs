//! Ajustes: general, la cuenta, descargas y versiones, y «acerca de» (qué es Minecraft Rust y por
//! qué la versión es 26.3). Cada interruptor cambia el ajuste de verdad y se guarda solo.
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
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(44.))
                .border_1()
                .border_color(ca(color, 0.4))
                .child(icono(icono_nombre, 20., c(color))),
        )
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

impl Launcher {
    pub(super) fn fantastic_ajustes(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let seccion = (self.fantastic.ajustes as usize).min(SECCIONES.len() - 1);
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
                    .rounded_full()
                    .cursor_pointer()
                    .when(on, |d| {
                        d.bg(vertical(ca(ORO_CLARO, 0.16), ca(ORO_CLARO, 0.07)))
                            .border_1()
                            .border_color(ca(ORO_CLARO, 0.38))
                    })
                    .when(!on, |d| d.hover(|s| s.bg(ca(0xffffff, 0.03))))
                    .child(icono(
                        icono_nombre,
                        18.,
                        if on { c(ORO) } else { c(0x7f8899) },
                    ))
                    .child(
                        texto(
                            14.5,
                            FontWeight::BOLD,
                            if on { c(0xffffff) } else { c(0xa3adbd) },
                        )
                        .flex_1()
                        .child(*nombre),
                    )
                    .when(on, |d| d.child(rombo(7., c(ORO))))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.fantastic.ajustes = i as u8;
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
                .child(texto(13., FontWeight::EXTRA_BOLD, c(TINTA)).child("Fantastic Launcher"))
                .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(format!(
                    "Versión {} · hecho en Rust",
                    env!("CARGO_PKG_VERSION")
                ))),
        );

        let (_, nombre, sub) = SECCIONES[seccion];
        let mut panel = marco()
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
                let nieve = !self.settings.reduce_motion.unwrap_or(false);
                let rendimiento = self.settings.performance.unwrap_or(false);
                panel
                    .child(fila(
                        "Idioma",
                        "El del launcher.",
                        sello("Español", ORO),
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
                        "Nieve y animaciones",
                        "La nieve del fondo y los movimientos de la interfaz.",
                        interruptor("ajuste-nieve", nieve).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.settings.reduce_motion = Some(nieve);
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
                let cuenta = self.fantastic_cuenta();
                let tarjeta = plano()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .px(px(20.))
                    .py(px(18.))
                    .child(div().size(px(52.)).child(self.fantastic_cabeza(52.)))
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
                        boton("ajuste-cambiar", NOCHE, Tam::Chico)
                            .child(if cuenta.is_some() { "Cambiar de cuenta" } else { "Iniciar sesión" })
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.start_sign_in();
                                cx.notify();
                            })),
                    )
                    .children(cuenta.map(|(_, uuid)| {
                        boton("ajuste-salir", PELIGRO, Tam::Chico)
                            .child("Cerrar sesión")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.fantastic_cerrar_sesion(uuid.clone());
                                cx.notify();
                            }))
                    }));
                // Sin la app de Microsoft propia, una sesión guardada no se renueva (dura 24 h).
                let sin_app = horizon_launcher::account::client_id().is_none();
                let aviso = sin_app.then(|| {
                    plano().px(px(20.)).py(px(16.)).child(
                        texto(13.5, FontWeight::BOLD, c(ORO_CLARO))
                            .line_height(px(20.))
                            .child(
                                "Esta versión aún no tiene la app de Microsoft de Fantastic Launcher, así \
                                 que no puede renovar tu sesión: el token de Minecraft dura 24 horas y, \
                                 cuando caduca, el juego abre sin sesión (tus mundos sí; los servidores \
                                 online, no). Se arregla cuando la app esté aprobada por Mojang y su ID \
                                 en launcher/fantastic-msa-client-id.txt; entonces inicia sesión otra vez.",
                            ),
                    )
                });
                panel.child(tarjeta).children(aviso).child(fila(
                    "Jugar sin conexión",
                    "Sin internet, el launcher abre el juego con tu sesión guardada para tus mundos de un jugador.",
                    sello("Disponible", VERDE_AGUA_TEXTO),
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
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .items_center()
                                    .justify_center()
                                    .size(px(44.))
                                    .border_1()
                                    .border_color(ca(ORO, 0.4))
                                    .child(icono("recargar", 20., c(ORO))),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.))
                                    .child(texto(15., FontWeight::EXTRA_BOLD, c(TINTA)).child(format!(
                                        "Fantastic Launcher {}",
                                        env!("CARGO_PKG_VERSION")
                                    )))
                                    .child(
                                        texto(13., FontWeight::NORMAL, c(TENUE))
                                            .line_height(px(19.))
                                            .child("Se actualiza solo: baja la versión nueva en segundo plano y la instala al reiniciar, sin volver a instalar nada."),
                                    ),
                            )
                            .child(
                                boton("ajuste-buscar", NOCHE, Tam::Chico)
                                    .child("Buscar ahora")
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.check_updates();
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
                        boton("ajuste-carpeta", NOCHE, Tam::Chico)
                            .child(icono("carpeta", 15., c(NOCHE.letra)))
                            .child("Abrir")
                            .on_click(move |_, _, cx| cx.open_with_system(&carpeta)),
                    ))
            }
            _ => panel
                .child(explica(
                    "engrane-rust",
                    0xffb066,
                    "¿Qué es Minecraft Rust?",
                    "Es Minecraft: Java Edition reescrito entero en el lenguaje Rust, sin Java. Mismas reglas y mismos mundos; cambia el motor que lo mueve. Hace falta tu cuenta de Minecraft: la primera vez, el launcher prepara el juego con tus archivos de Minecraft.",
                ))
                .child(explica(
                    "calendario",
                    0x8fc3ff,
                    "¿Por qué 26.3 y no 1.21?",
                    "Desde 2026, Mojang numera las versiones por año: 26 es 2026 y el 3 es la tercera gran actualización del año. 26.3 viene después de la 1.21: es la más nueva.",
                ))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .pt(px(6.))
                        .child(
                            texto(12.5, FontWeight::NORMAL, c(0x7d8798))
                                .flex_1()
                                .min_w_0()
                                .line_height(px(19.))
                                .child("Motor de código abierto con licencia LGPL-3.0. Minecraft es una marca de Mojang y Microsoft; este launcher no es oficial."),
                        )
                        .child(
                            boton("ajuste-licencias", NOCHE, Tam::Chico)
                                .child("Licencias y código fuente")
                                .on_click(abrir("https://github.com/Gato007-t/launch".into())),
                        ),
                ),
        };
        cuerpo("pantalla-ajustes")
            .child(Self::fantastic_cabecera(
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
    fn fantastic_cerrar_sesion(&mut self, uuid: String) {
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

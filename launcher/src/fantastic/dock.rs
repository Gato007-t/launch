//! La barra de juego de abajo, en todas las pantallas: tu jugador, la instalación, el estado del
//! servidor y JUGAR. JUGAR hace lo mismo que el Play de siempre: prepara el juego la primera vez
//! (con la barra de progreso por dentro), lo inicia, y mientras juegas se vuelve verde.
use super::*;

/// En qué está JUGAR ahora.
enum Fase {
    /// Se puede pulsar; `accion` dice qué hace.
    Listo(Accion),
    /// Descargando, preparando o iniciando: el texto y el progreso (0-1) si se sabe.
    Cargando(String, Option<f32>),
    Jugando,
}

#[derive(Clone, Copy, PartialEq)]
enum Accion {
    Jugar,
    PrepararYJugar,
    /// Sin cuenta que tenga el juego: lleva a iniciar sesión.
    IniciarSesion,
    /// Nada que hacer todavía (no hay versión del juego).
    Nada,
}

impl Launcher {
    fn fantastic_fase(&self) -> Fase {
        if self.client.is_some() {
            return Fase::Jugando;
        }
        if let Some((_, p)) = &self.installing {
            return Fase::Cargando(format!("DESCARGANDO {:.0}%", p * 100.), Some(*p));
        }
        if self.preparing {
            return match horizon_launcher::mojang::progress() {
                Some((hecho, total)) if total > 0 => {
                    let p = hecho as f32 / total as f32;
                    Fase::Cargando(format!("PREPARANDO {:.0}%", p * 100.), Some(p))
                }
                _ => Fase::Cargando("PREPARANDO…".into(), None),
            };
        }
        if self.starting_client.is_some() {
            return Fase::Cargando("INICIANDO…".into(), None);
        }
        let java = self.selected_instance().is_some_and(|i| i.java.is_some());
        let owner = if horizon_launcher::developer_offline::selected() {
            Some(true)
        } else {
            self.owner
        };
        let accion = match self.selected() {
            None if !java => Accion::Nada,
            tag => {
                let listo = java || tag.is_some_and(|t| backend::is_prepared(t));
                match play_press(listo, owner, false) {
                    PlayPress::Play => Accion::Jugar,
                    PlayPress::PrepareThenPlay => Accion::PrepararYJugar,
                    PlayPress::Nothing if owner == Some(false) => Accion::IniciarSesion,
                    PlayPress::Nothing => Accion::Nada,
                }
            }
        };
        Fase::Listo(accion)
    }

    fn fantastic_jugar(&mut self, accion: Accion) {
        match accion {
            Accion::Jugar => self.play(),
            Accion::PrepararYJugar => {
                self.play_when_prepared = self
                    .selected()
                    .cloned()
                    .zip(self.selected_instance().map(|i| i.id.clone()));
                self.prepare(backend::MinecraftFrom::Install);
            }
            Accion::IniciarSesion => self.start_sign_in(),
            Accion::Nada => {}
        }
    }

    pub(super) fn fantastic_dock(&mut self, cx: &mut Context<Self>) -> Div {
        let fase = self.fantastic_fase();
        let jugando = matches!(fase, Fase::Jugando);
        let cuenta = self.fantastic_cuenta();
        let servidor = self.fantastic.servidor.dato.clone();
        let en_linea = servidor.as_ref().and_then(|s| s.en_linea);

        // Tu jugador. Sin la app de Microsoft de Fantastic Launcher, una cuenta guardada (por el
        // launcher de Horizon) no puede renovar su sesión, que dura 24 horas: se dice, en vez de
        // «En línea», porque el juego entonces abre sin sesión y no entra a servidores online.
        let sin_app = horizon_launcher::account::client_id().is_none();
        let (nombre, estado, color_estado) = match (&cuenta, jugando) {
            (Some((n, _)), true) => (n.clone(), "Jugando ahora", VERDE_AGUA_TEXTO),
            (Some((n, _)), false) if sin_app => (n.clone(), "Sesión sin renovar", ORO_CLARO),
            (Some((n, _)), false) => (n.clone(), "En línea", VERDE_AGUA_TEXTO),
            (None, _) => ("Sin cuenta".to_string(), "Juega sin conexión", TENUE),
        };
        let jugador = div()
            .id("dock-jugador")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .w(px(230.))
            .cursor_pointer()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(44.))
                    .border_1()
                    .border_color(ca(0xffffff, 0.14))
                    .child(self.fantastic_cabeza(42.))
                    .child(
                        div()
                            .absolute()
                            .right(px(-4.))
                            .bottom(px(-4.))
                            .size(px(12.))
                            .rounded_full()
                            .bg(c(if cuenta.is_some() {
                                VERDE_AGUA
                            } else {
                                0x6b7385
                            }))
                            .border_2()
                            .border_color(c(0x0a0e17)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .min_w_0()
                    .child(
                        texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                            .truncate()
                            .child(nombre),
                    )
                    .child(texto(12.5, FontWeight::BOLD, c(color_estado)).child(estado)),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.fantastic_ir(Pagina::Skins);
                cx.notify();
            }));

        // La instalación.
        let version = self
            .selected()
            .map(|t| backend::game_version(t))
            .unwrap_or_else(|| "26.3".into());
        let lista = match &fase {
            Fase::Listo(Accion::Nada) => "sin descargar",
            Fase::Listo(Accion::PrepararYJugar) => "falta prepararla",
            Fase::Cargando(..) => "preparándose",
            _ => "lista",
        };
        let instancia = div()
            .id("dock-instancia")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(14.))
            .h(px(58.))
            .pl(px(10.))
            .pr(px(14.))
            .rounded(px(12.))
            .cursor_pointer()
            .hover(|s| s.bg(ca(0xffffff, 0.05)))
            .child(imagen("bloque-hierba.png").size(px(34.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        texto(15., FontWeight::EXTRA_BOLD, c(TINTA)).child("Tierras Fantásticas"),
                    )
                    .child(
                        texto(12.5, FontWeight::SEMIBOLD, c(TENUE))
                            .child(format!("Minecraft {version} · {lista}")),
                    ),
            )
            .child(icono("abajo", 16., c(TENUE)))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.fantastic_ir(Pagina::Instalaciones);
                cx.notify();
            }));

        // El servidor.
        let estado_servidor = match (&servidor, en_linea) {
            (Some(s), Some(n)) => format!(
                "{n} jugando{}",
                s.maximo.map(|m| format!(" · de {m}")).unwrap_or_default()
            ),
            (Some(_), None) => "Servidor sin conexión".into(),
            (None, _) if self.fantastic.servidor.error.is_some() => "Sin internet".into(),
            (None, _) => "Mirando el servidor…".into(),
        };
        let punto_servidor = if en_linea.is_some() {
            VERDE_AGUA
        } else {
            0x6b7385
        };

        // JUGAR.
        let jugar = self.fantastic_boton_jugar(&fase, cx);
        let aparte = match &fase {
            Fase::Cargando(..) if self.pre_launch_stoppable() || self.preparing => Some(
                div()
                    .id("dock-cancelar")
                    .cursor_pointer()
                    .px(px(4.))
                    .child(texto(13., FontWeight::BOLD, c(TENUE)).child("Cancelar"))
                    .hover(|s| s.text_color(c(0xffffff)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if this.preparing {
                            horizon_launcher::mojang::CANCEL.store(true, Ordering::Relaxed);
                        } else {
                            this.stop_pre_launch();
                        }
                        cx.notify();
                    })),
            ),
            Fase::Jugando => Some(
                div()
                    .id("dock-cerrar")
                    .cursor_pointer()
                    .px(px(4.))
                    .child(texto(13., FontWeight::BOLD, c(TENUE)).child("Cerrar el juego"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(client) = &this.client {
                            client.kill();
                        }
                        cx.notify();
                    })),
            ),
            _ => None,
        };

        div()
            .relative()
            .flex()
            .items_center()
            .gap(px(22.))
            .h(px(ALTO_DOCK))
            .pl(px(28.))
            .pr(px(30.))
            .bg(vertical(c(0x0b101b), c(0x070a12)))
            .border_t_1()
            .border_color(ca(ORO, 0.22))
            .child(
                div()
                    .absolute()
                    .top(px(-7.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(icono("rombo-hueco", 13., ca(ORO, 0.7))),
            )
            .child(jugador)
            .child(separador(40.))
            .child(instancia)
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .child(punto(punto_servidor))
                    .child(texto(13., FontWeight::BOLD, c(SUAVE)).child(estado_servidor)),
            )
            .children(aparte)
            .child(jugar)
    }

    fn fantastic_boton_jugar(&mut self, fase: &Fase, cx: &mut Context<Self>) -> Stateful<Div> {
        let (tono, etiqueta, progreso) = match fase {
            Fase::Listo(Accion::IniciarSesion) => (PRINCIPAL, "INICIAR SESIÓN".to_string(), None),
            Fase::Listo(Accion::PrepararYJugar) => {
                (PRINCIPAL, "PREPARAR Y JUGAR".to_string(), None)
            }
            Fase::Listo(_) => (PRINCIPAL, espaciado("JUGAR"), None),
            Fase::Cargando(texto_fase, p) => (NOCHE, texto_fase.clone(), Some(p.unwrap_or(0.))),
            Fase::Jugando => (JUGANDO, espaciado("JUGANDO"), None),
        };
        let mut boton = boton("dock-jugar", tono, Tam::Grande)
            .w(px(262.))
            .h(px(60.))
            .text_size(px(if progreso.is_some() { 14. } else { 18. }));
        if let Some(p) = progreso {
            // La barra de progreso por dentro: un relleno dorado que avanza.
            boton = boton.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(relative(p.clamp(0., 1.)))
                    .rounded_full()
                    .bg(vertical(c(PRINCIPAL.luz), c(PRINCIPAL.sombra)))
                    .opacity(0.9),
            );
        }
        if matches!(fase, Fase::Listo(Accion::Jugar | Accion::PrepararYJugar)) {
            boton = boton.child(icono("jugar", 16., c(tono.letra)));
        }
        boton = boton.child(div().relative().child(etiqueta));
        match fase {
            Fase::Listo(Accion::Nada) => apagado(boton),
            Fase::Listo(accion) => {
                let accion = *accion;
                boton.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic_jugar(accion);
                    cx.notify();
                }))
            }
            _ => boton.cursor_default(),
        }
    }
}

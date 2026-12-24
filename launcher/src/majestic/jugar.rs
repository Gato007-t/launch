//! JUGAR: hace lo mismo que el Play de siempre. Prepara el juego la primera vez (con su barra de
//! progreso), lo inicia, y mientras juegas se vuelve verde. Está en la barra lateral, en todas
//! las pantallas, y en grande en Inicio.
use super::*;

/// En qué está JUGAR ahora.
pub(super) enum Fase {
    /// Se puede pulsar; `accion` dice qué hace.
    Listo(Accion),
    /// Descargando, preparando o iniciando: el texto y el progreso (0-1) si se sabe.
    Cargando(String, Option<f32>),
    Jugando,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Accion {
    Jugar,
    PrepararYJugar,
    /// Hay mods nativos encendidos sin compilar para esta versión: se compilan y luego se juega.
    CompilarYJugar,
    /// Sin cuenta que tenga el juego: lleva a iniciar sesión.
    IniciarSesion,
    /// Nada que hacer todavía (no hay versión del juego).
    Nada,
}

impl Launcher {
    pub(super) fn majestic_fase(&self) -> Fase {
        if self.client.is_some() {
            return Fase::Jugando;
        }
        if let Some((_, p)) = &self.installing {
            return Fase::Cargando(format!("Descargando {:.0} %", p * 100.), Some(*p));
        }
        if self.preparing {
            return match horizon_launcher::mojang::progress() {
                Some((hecho, total)) if total > 0 => {
                    let p = hecho as f32 / total as f32;
                    Fase::Cargando(format!("Preparando {:.0} %", p * 100.), Some(p))
                }
                _ => Fase::Cargando("Preparando…".into(), None),
            };
        }
        if self.starting_client.is_some() {
            return Fase::Cargando("Iniciando…".into(), None);
        }
        if let Some((texto_fase, p)) = self.majestic_compilando() {
            return Fase::Cargando(texto_fase, p);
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
                    PlayPress::Play if self.majestic.nativos_por_compilar && !java => {
                        Accion::CompilarYJugar
                    }
                    PlayPress::Play => Accion::Jugar,
                    PlayPress::PrepareThenPlay => Accion::PrepararYJugar,
                    PlayPress::Nothing if owner == Some(false) => Accion::IniciarSesion,
                    PlayPress::Nothing => Accion::Nada,
                }
            }
        };
        Fase::Listo(accion)
    }

    fn majestic_jugar(&mut self, accion: Accion) {
        match accion {
            Accion::Jugar => self.play(),
            Accion::PrepararYJugar => {
                self.play_when_prepared = self
                    .selected()
                    .cloned()
                    .zip(self.selected_instance().map(|i| i.id.clone()));
                self.prepare(backend::MinecraftFrom::Install);
            }
            Accion::CompilarYJugar => self.majestic_compilar_y_jugar(),
            Accion::IniciarSesion => self.start_sign_in(),
            Accion::Nada => {}
        }
    }

    /// El botón JUGAR (`id` distinto en cada sitio donde va), con la barra de progreso dentro
    /// mientras carga.
    pub(super) fn majestic_boton_jugar(
        &mut self,
        id: &'static str,
        alto: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        self.majestic.nativos_por_compilar = self.majestic_nativos_por_compilar(cx);
        let fase = self.majestic_fase();
        let (tono, etiqueta, progreso) = match &fase {
            Fase::Listo(Accion::IniciarSesion) => {
                (Tono::Principal, "Iniciar sesión".to_string(), None)
            }
            Fase::Listo(Accion::PrepararYJugar) => {
                (Tono::Principal, "Preparar y jugar".to_string(), None)
            }
            Fase::Listo(Accion::CompilarYJugar) => {
                (Tono::Principal, "Compilar y jugar".to_string(), None)
            }
            Fase::Listo(_) => (Tono::Principal, espaciado("JUGAR"), None),
            Fase::Cargando(texto_fase, p) => {
                (Tono::Secundario, texto_fase.clone(), Some(p.unwrap_or(0.)))
            }
            Fase::Jugando => (Tono::Jugando, espaciado("JUGANDO"), None),
        };
        let grande = alto >= 56.;
        let mut b = boton(id, tono, Tam::Grande)
            .w_full()
            .h(px(alto))
            .rounded(px(14.))
            .font_family(TITULOS)
            .text_size(px(match (grande, progreso.is_some()) {
                (_, true) => 14.,
                (true, false) => 21.,
                (false, false) => 17.,
            }));
        if let Some(p) = progreso {
            // La barra de progreso por dentro: el degradado que avanza.
            b = b.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(relative(p.clamp(0., 1.)))
                    .bg(degradado())
                    .opacity(0.85),
            );
        }
        if matches!(
            fase,
            Fase::Listo(Accion::Jugar | Accion::PrepararYJugar | Accion::CompilarYJugar)
        ) {
            b = b.child(icono(
                "jugar",
                if grande { 20. } else { 16. },
                c(tono.letra()),
            ));
        }
        b = b.child(div().relative().child(etiqueta));
        match fase {
            Fase::Listo(Accion::Nada) => apagado(b),
            Fase::Listo(accion) => b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.majestic_jugar(accion);
                cx.notify();
            })),
            _ => b.cursor_default(),
        }
    }

    /// Lo de debajo de JUGAR mientras carga o juegas: Cancelar o Cerrar el juego.
    pub(super) fn majestic_debajo_jugar(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let enlace = |id: &'static str, nombre: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .child(texto(12.5, FontWeight::SEMIBOLD, c(TENUE)).child(nombre))
                .hover(|s| s.text_color(c(0xffffff)))
        };
        match self.majestic_fase() {
            Fase::Cargando(..) if self.native_step.is_some() => {
                (!self.native_stopping).then(|| {
                    enlace("jugar-cancelar", "Cancelar").on_click(cx.listener(
                        |this, _: &ClickEvent, _, cx| {
                            if !this.native_stopping {
                                this.stop_native_build();
                            }
                            cx.notify();
                        },
                    ))
                })
            }
            Fase::Cargando(..) if self.pre_launch_stoppable() || self.preparing => {
                Some(enlace("jugar-cancelar", "Cancelar").on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        if this.preparing {
                            horizon_launcher::mojang::CANCEL.store(true, Ordering::Relaxed);
                        } else {
                            this.stop_pre_launch();
                        }
                        cx.notify();
                    },
                )))
            }
            Fase::Jugando => Some(
                enlace("jugar-cerrar", "Cerrar el juego").on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        if let Some(client) = &this.client {
                            client.kill();
                        }
                        cx.notify();
                    },
                )),
            ),
            _ => None,
        }
    }

    /// La versión que se juega y en qué está, para debajo de JUGAR.
    pub(super) fn majestic_version_actual(&self) -> (String, String) {
        let version = self
            .selected()
            .map(|t| backend::game_version(t))
            .unwrap_or_else(|| horizon_platform::version::VANILLA_VERSION.into());
        let estado = match self.majestic_fase() {
            Fase::Listo(Accion::Nada) => "sin descargar",
            Fase::Listo(Accion::PrepararYJugar) => "falta prepararla",
            Fase::Listo(Accion::IniciarSesion) => "inicia sesión",
            Fase::Listo(Accion::CompilarYJugar) => "falta compilar sus mods nativos",
            Fase::Cargando(..) => "preparándose",
            Fase::Jugando => "jugando",
            Fase::Listo(Accion::Jugar) => "lista para jugar",
        };
        (format!("Majestic Edition {version}"), estado.to_string())
    }
}

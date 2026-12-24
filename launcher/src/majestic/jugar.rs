//! JUGAR: hace lo mismo que el Play de siempre. Descarga el juego si aún no hay ninguno, lo prepara
//! la primera vez (diciendo por dónde va), lo inicia, y mientras juegas se vuelve verde. Está en grande en Inicio y en la barra
//! de arriba en las demás pantallas.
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
    /// No hay ninguna versión del juego, o falta la de la instancia: se descarga y luego se juega.
    DescargarYJugar,
    PrepararYJugar,
    /// Hay mods nativos encendidos sin compilar para esta versión: se compilan y luego se juega.
    CompilarYJugar,
    /// Sin cuenta que tenga el juego: lleva a iniciar sesión.
    IniciarSesion,
    /// Nada que hacer todavía (no hay versión del juego).
    Nada,
}

/// Un paso de la preparación, en corto.
fn paso(p: backend::PrepareStep) -> &'static str {
    use backend::PrepareStep::*;
    match p {
        Files => "Buscando Minecraft…",
        Java => "Preparando Java…",
        Sounds => "Copiando sonidos…",
        Prepare => "Preparando…",
    }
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
            // Cancelada: el trabajo suelta sus archivos aparte y la ventana sigue viva.
            if self.prepare_job.as_ref().is_some_and(|job| job.cancelled()) {
                return Fase::Cargando("Cancelando…".into(), None);
            }
            return match horizon_launcher::mojang::progress() {
                Some((hecho, total)) if total > 0 => {
                    let p = hecho as f32 / total as f32;
                    Fase::Cargando(format!("Minecraft {:.0} %", p * 100.), Some(p))
                }
                _ => Fase::Cargando(paso(backend::prepare_step()).into(), None),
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
            None if !java => match self.majestic_por_descargar() {
                Some(_) => Accion::DescargarYJugar,
                None if self.checking_updates || matches!(self.releases, Load::Loading) => {
                    return Fase::Cargando("Buscando el juego…".into(), None);
                }
                None => Accion::Nada,
            },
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

    /// La versión que le falta a la instancia elegida: la suya si la tiene fijada, o la última.
    fn majestic_por_descargar(&self) -> Option<backend::Release> {
        let fija = self.selected_instance().and_then(|i| i.version.clone());
        self.majestic_publicada(fija.as_deref())
    }

    /// Terminó una descarga: si era para jugar, sigue preparándola y abre el juego.
    pub(crate) fn majestic_descargada(&mut self, bajada: &Result<String, String>) {
        let (Ok(tag) | Err(tag)) = bajada;
        if self.majestic.tras_descargar.as_ref() != Some(tag) {
            return;
        }
        self.majestic.tras_descargar = None;
        if bajada.is_ok() && self.selected() == Some(tag) {
            self.prepare_and_play();
        }
    }

    fn majestic_jugar(&mut self, accion: Accion) {
        match accion {
            Accion::Jugar => self.play(),
            Accion::DescargarYJugar => {
                if let Some(release) = self.majestic_por_descargar() {
                    self.install_error = None;
                    self.majestic.tras_descargar = Some(release.tag.clone());
                    self.install(&release);
                }
            }
            Accion::PrepararYJugar => self.prepare_and_play(),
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
            // La primera vez se prepara sola: es el mismo botón.
            Fase::Listo(Accion::DescargarYJugar) => {
                (Tono::Principal, "Descargar y jugar".to_string(), None)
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
        let grande = alto >= 70.;
        let mut b = boton(id, tono, Tam::Grande)
            .w_full()
            .h(px(alto))
            .font_family(TITULOS)
            .text_size(px(match (grande, progreso.is_some()) {
                (true, true) => 19.,
                (false, true) => 13.5,
                (true, false) => 27.,
                (false, false) => 15.,
            }));
        if let Some(p) = progreso {
            // La barra de progreso por dentro, que avanza.
            b = b.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(relative(p.clamp(0., 1.)))
                    .opacity(0.5)
                    .child(cortada(alto * 0.2, c(VIOLETA_VIVO).into())),
            );
        }
        if matches!(
            fase,
            Fase::Listo(
                Accion::Jugar
                    | Accion::PrepararYJugar
                    | Accion::DescargarYJugar
                    | Accion::CompilarYJugar
            )
        ) {
            b = b.child(icono(
                "jugar",
                if grande { 25. } else { 15. },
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
                            // El trabajo entero: la descarga, Java, los sonidos y preparar. (Antes
                            // marcaba la descarga del Minecraft de Java, que es otra: no paraba
                            // nada y dejaba canceladas las siguientes hasta reabrir el launcher.)
                            this.cancel_preparation();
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

    /// Si toca dibujar otra vez porque el tiempo que lleva preparándose cambió de segundo.
    pub(crate) fn majestic_reloj(&mut self) -> bool {
        let segundo = (self.preparing && activo())
            .then(|| self.prepare_started.map(|t| t.elapsed().as_secs()))
            .flatten();
        std::mem::replace(&mut self.majestic.segundo, segundo) != segundo
    }

    /// Por dónde va la preparación: cuánto lleva y lo último que dijo.
    fn majestic_preparando(&self) -> String {
        let lleva = self.prepare_started.map_or(0, |t| t.elapsed().as_secs());
        let ultima = self
            .prepare_log
            .iter()
            .rev()
            .map(|l| l.trim())
            .find(|l| !l.is_empty())
            .unwrap_or_default();
        let mut linea: String = ultima.chars().take(90).collect();
        if linea.len() < ultima.len() {
            linea.push('…');
        }
        format!(
            "Preparando el juego con tu Minecraft, {}:{:02}. {linea}",
            lleva / 60,
            lleva % 60
        )
    }

    /// La versión que se juega y en qué está, para debajo de JUGAR.
    pub(super) fn majestic_version_actual(&self) -> (String, String) {
        let version = self
            .selected()
            .map(|t| backend::game_version(t))
            .unwrap_or_else(|| horizon_platform::version::VANILLA_VERSION.into());
        let estado = match self.majestic_fase() {
            Fase::Listo(Accion::Nada) => "sin internet para descargar el juego",
            Fase::Listo(Accion::DescargarYJugar) => "falta descargarla",
            Fase::Listo(Accion::PrepararYJugar) => {
                "la primera vez se prepara con tu Minecraft: tarda unos minutos"
            }
            Fase::Listo(Accion::IniciarSesion) => "inicia sesión",
            Fase::Listo(Accion::CompilarYJugar) => "falta compilar sus mods nativos",
            Fase::Cargando(..) if self.preparing => {
                return (
                    format!("Majestic Edition {version}"),
                    self.majestic_preparando(),
                )
            }
            Fase::Cargando(..) => "un momento",
            Fase::Jugando => "jugando",
            Fase::Listo(Accion::Jugar) => "lista para jugar",
        };
        (format!("Majestic Edition {version}"), estado.to_string())
    }
}

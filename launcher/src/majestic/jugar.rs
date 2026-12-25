//! JUGAR: abre la instancia elegida. Sus archivos se bajan antes, solos (`archivos`): mientras, el
//! botón dice por dónde van; si algo falló, los vuelve a pedir. Mientras juegas se vuelve verde. Está en
//! grande en Inicio y en la barra de arriba en las demás pantallas.
use super::*;
use archivos::Estan;
use edicion::Edicion;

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
    /// Falta la versión de Majestic de la instancia (la descarga falló o se paró).
    Descargar,
    /// La versión está descargada y su preparación falló o se paró.
    Preparar,
    /// Faltan los archivos de una instancia de Java: fallaron o se pararon.
    Archivos,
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
        if let Some(estan) = self
            .selected_instance()
            .and_then(|i| self.majestic_archivos_de(i))
        {
            if self.starting_client.is_some() {
                return Fase::Cargando("Iniciando…".into(), None);
            }
            return match estan {
                Estan::Listos => Fase::Listo(Accion::Jugar),
                Estan::Bajando(que, p) => Fase::Cargando(con_tanto(&que, p), p),
                Estan::EnCola => Fase::Cargando("En cola…".into(), None),
                Estan::Faltan(_) => Fase::Listo(Accion::Archivos),
                Estan::SinCuenta => Fase::Listo(Accion::IniciarSesion),
            };
        }
        if let Some((_, p)) = &self.installing {
            return Fase::Cargando(con_tanto("Descargando", Some(*p)), Some(*p));
        }
        if self.preparing {
            // Cancelada: el trabajo suelta sus archivos aparte y la ventana sigue viva.
            if self.prepare_job.as_ref().is_some_and(|job| job.cancelled()) {
                return Fase::Cargando("Cancelando…".into(), None);
            }
            return match horizon_launcher::mojang::progress() {
                Some((hecho, total)) if total > 0 => {
                    let p = hecho as f32 / total as f32;
                    Fase::Cargando(con_tanto("Minecraft", Some(p)), Some(p))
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
        let owner = if horizon_launcher::developer_offline::selected() {
            Some(true)
        } else {
            self.owner
        };
        let accion = match self.selected() {
            None => match self.majestic_por_descargar() {
                Some(_) => Accion::Descargar,
                None if self.checking_updates || matches!(self.releases, Load::Loading) => {
                    return Fase::Cargando("Buscando el juego…".into(), None);
                }
                None => Accion::Nada,
            },
            Some(tag) => match play_press(backend::is_prepared(tag), owner, false) {
                PlayPress::Play if self.majestic.nativos_por_compilar => Accion::CompilarYJugar,
                PlayPress::Play => Accion::Jugar,
                PlayPress::PrepareThenPlay => Accion::Preparar,
                PlayPress::Nothing if owner == Some(false) => Accion::IniciarSesion,
                PlayPress::Nothing => Accion::Nada,
            },
        };
        Fase::Listo(accion)
    }

    /// La versión que le falta a la instancia elegida: la suya si la tiene fijada, o la última.
    pub(super) fn majestic_por_descargar(&self) -> Option<backend::Release> {
        let fija = self.selected_instance().and_then(|i| i.version.clone());
        self.majestic_publicada(fija.as_deref())
    }

    /// Terminó una descarga: la versión se prepara ya, para que JUGAR solo abra el juego.
    pub(crate) fn majestic_descargada(&mut self, bajada: &Result<String, String>) {
        if let (Ok(tag), true, true) = (bajada, activo(), self.owner == Some(true)) {
            self.majestic_preparar_version(tag.clone());
        }
    }

    fn majestic_jugar(&mut self, accion: Accion, cx: &mut Context<Self>) {
        match accion {
            Accion::Jugar => self.play(),
            Accion::Descargar => {
                if let Some(release) = self.majestic_por_descargar() {
                    self.install_error = None;
                    self.install(&release);
                }
            }
            Accion::Preparar => self.prepare(backend::MinecraftFrom::Install),
            Accion::Archivos => {
                if let Some(id) = self.selected_instance().map(|i| i.id.clone()) {
                    self.majestic_bajar_archivos(id, cx);
                }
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
            Fase::Listo(Accion::Descargar | Accion::Archivos) => {
                (Tono::Principal, "Descargar".to_string(), None)
            }
            Fase::Listo(Accion::Preparar) => (Tono::Principal, "Preparar".to_string(), None),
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
        let dibujo = match fase {
            Fase::Listo(Accion::Jugar | Accion::CompilarYJugar) => Some("jugar"),
            Fase::Listo(Accion::Descargar | Accion::Preparar | Accion::Archivos) => {
                Some("descargar")
            }
            _ => None,
        };
        if let Some(dibujo) = dibujo {
            b = b.child(icono(
                dibujo,
                if grande { 25. } else { 15. },
                c(tono.letra()),
            ));
        }
        b = b.child(div().relative().child(etiqueta));
        match fase {
            Fase::Listo(Accion::Nada) => apagado(b),
            Fase::Listo(accion) => b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.majestic_jugar(accion, cx);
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
            Fase::Cargando(..) if self.majestic_bajando_esta() => {
                Some(enlace("jugar-cancelar", "Cancelar").on_click(cx.listener(
                    |this, _: &ClickEvent, _, cx| {
                        this.majestic_parar_archivos();
                        cx.notify();
                    },
                )))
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

    /// La descarga en marcha es la de la instancia elegida.
    fn majestic_bajando_esta(&self) -> bool {
        self.selected_instance()
            .and_then(|i| self.majestic_archivos_de(i))
            .is_some_and(|e| matches!(e, Estan::Bajando(..)))
    }

    /// Si toca dibujar otra vez: cambió el segundo de la preparación o avanzó una descarga.
    pub(crate) fn majestic_reloj(&mut self) -> bool {
        let segundo = (self.preparing && activo())
            .then(|| self.prepare_started.map(|t| t.elapsed().as_secs()))
            .flatten();
        let cambia = std::mem::replace(&mut self.majestic.segundo, segundo) != segundo;
        self.majestic_archivos_avanzan() || cambia
    }

    /// Lo que juega la instancia elegida.
    pub(super) fn majestic_edicion(&self) -> Edicion {
        let tag = self.selected().map(|t| t.as_str());
        match self.selected_instance() {
            Some(inst) => Edicion::de(inst, tag),
            None => Edicion::majestic(tag),
        }
    }

    /// Lo que hay que saber de la instancia elegida si aún no se puede jugar; nada si se puede.
    pub(super) fn majestic_estado(&self) -> Option<String> {
        if let Some(Estan::Faltan(Some(e))) = self
            .selected_instance()
            .and_then(|i| self.majestic_archivos_de(i))
        {
            return Some(format!("No se pudo descargar: {e}"));
        }
        match self.majestic_fase() {
            Fase::Listo(Accion::Nada) if self.owner.is_none() => None,
            Fase::Listo(Accion::Nada) => Some("Sin internet para descargar el juego.".into()),
            Fase::Listo(Accion::IniciarSesion) => {
                Some("Inicia sesión con tu cuenta de Minecraft.".into())
            }
            Fase::Listo(Accion::CompilarYJugar) => Some("Falta compilar sus mods nativos.".into()),
            Fase::Cargando(..) if self.preparing => {
                let lleva = self.prepare_started.map_or(0, |t| t.elapsed().as_secs());
                Some(format!(
                    "Preparando el juego por primera vez, {}:{:02}.",
                    lleva / 60,
                    lleva % 60
                ))
            }
            _ => None,
        }
    }
}

/// «Descargando 43 %», o «Descargando…» si no se sabe por dónde va.
pub(super) fn con_tanto(que: &str, p: Option<f32>) -> String {
    match p {
        Some(p) => format!("{que} {:.0} %", (p * 100.).min(100.)),
        None => format!("{que}…"),
    }
}

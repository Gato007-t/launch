//! Instancias: cada una guarda sus propios mundos, paquetes y versión del juego. La elegida juega
//! con JUGAR; aquí se crean (`crear`), se duplican, se les cambia el nombre, se borran, se abre su
//! configuración y se elige su versión (`versiones`).
use super::*;
use archivos::Estan;
use crear::nombre_libre;
use edicion::Edicion;
use horizon_launcher::instances::{self, Instance};
use servers_page::Field;
use std::path::PathBuf;

/// Lo que se está haciendo con las instancias.
#[derive(Default)]
pub(crate) struct Instancias {
    /// La que cambia de nombre y la que espera el sí para borrarse.
    renombrar: Option<String>,
    borrar: Option<String>,
    /// Un trabajo en marcha: qué es (se hace aparte; copiar mundos puede tardar).
    pub(super) ocupada: Option<&'static str>,
    pub(super) error: Option<String>,
    /// Los paquetes de la carpeta de la elegida, leídos aparte cada pocos segundos.
    paquetes: Pedido<(PathBuf, Vec<(&'static str, String)>)>,
}

impl Instancias {
    /// Sin nada a medias ni el error de antes.
    pub(super) fn empezar_de_cero(&mut self) {
        self.renombrar = None;
        self.borrar = None;
        self.error = None;
    }
}

/// Los paquetes `.zip` de una carpeta de la instancia.
fn paquetes(home: &std::path::Path) -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    for carpeta in ["resourcepacks", "shaderpacks"] {
        let mut de: Vec<String> = std::fs::read_dir(home.join(carpeta))
            .map(|d| {
                d.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default();
        de.sort();
        v.extend(de.into_iter().map(|n| (carpeta, n)));
    }
    v
}

fn horas(d: Duration) -> String {
    let h = d.as_secs() / 3600;
    let m = (d.as_secs() % 3600) / 60;
    match (h, m) {
        (0, 0) => "aún sin jugar".into(),
        (0, m) => format!("{m} min jugados"),
        (h, _) => format!("{h} h jugadas"),
    }
}

impl Launcher {
    /// Hace `trabajo` aparte (copia, borra o cambia una instancia) y luego `despues` con lo que dio.
    pub(super) fn instancias_hacer<T: Send + 'static>(
        &mut self,
        que: &'static str,
        trabajo: impl FnOnce() -> Result<T, String> + Send + 'static,
        despues: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.majestic.instancias.ocupada.is_some() {
            return;
        }
        self.majestic.instancias.ocupada = Some(que);
        self.majestic.instancias.error = None;
        cx.spawn(async move |this, cx| {
            let hecho = cx.background_spawn(async move { trabajo() }).await;
            let _ = this.update(cx, |this, cx| {
                this.majestic.instancias.ocupada = None;
                this.reload_instances();
                match hecho {
                    Ok(t) => despues(this, t, cx),
                    Err(e) => this.majestic.instancias.error = Some(e),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Intro en el nombre: crea la instancia o guarda su nombre nuevo.
    pub(crate) fn majestic_nombre_listo(&mut self, cx: &mut Context<Self>) {
        if self.majestic.crear.abierta() {
            self.majestic_crear_ya(cx);
        } else if self.majestic.instancias.renombrar.is_some() {
            self.instancias_renombrar(cx);
        }
    }

    // --- Cambiar -------------------------------------------------------------------------------

    fn instancias_renombrar(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.majestic.instancias.renombrar.clone() else {
            return;
        };
        let nombre = self.servers.value(Field::InstanceName).trim().to_string();
        if nombre.is_empty() {
            return;
        }
        self.instancias_hacer(
            "Guardando el nombre…",
            move || instances::edit_id(&id, |m| m.name = Some(nombre)),
            |this, _, _| this.majestic.instancias.renombrar = None,
            cx,
        );
    }

    fn instancias_duplicar(&mut self, inst: &Instance, cx: &mut Context<Self>) {
        let nombre = nombre_libre(
            &format!("{} (copia)", inst.name),
            &self.instancias_nombres(),
        );
        let (de, original) = (inst.id.clone(), inst.id.clone());
        self.instancias_hacer(
            "Copiando mundos y ajustes…",
            move || instances::create(&nombre, Some(&instances::find_id(&de)?)),
            move |this, hecha, _| {
                // Con la misma configuración del juego, si la original tenía la suya.
                let _ =
                    horizon_launcher::ajustes_juego::cambiar(|g| g.copiar(&original, &hecha.id));
                this.select_instance(&hecha);
            },
            cx,
        );
    }

    fn instancias_borrar(&mut self, id: String, cx: &mut Context<Self>) {
        if self.client.is_some() || self.starting_client.is_some() {
            self.majestic.instancias.error = Some("Cierra el juego antes de borrarla.".into());
            return;
        }
        let quien = id.clone();
        self.instancias_hacer(
            "Borrando la instancia…",
            move || instances::delete_id_with_selection(&quien),
            move |this, (_, guardado, _), _| {
                this.majestic.instancias.borrar = None;
                this.majestic_archivos_borrada(&id);
                let _ = horizon_launcher::ajustes_juego::cambiar(|g| g.olvidar(&id));
                if this.settings.instance.as_ref() == Some(&id) || this.settings.instance.is_none()
                {
                    if let Some(otra) = this.instances.list.first().cloned() {
                        this.select_instance(&otra);
                    }
                }
                if let Err(e) = guardado {
                    this.settings_save_error = Some(e);
                }
            },
            cx,
        );
    }

    /// Los paquetes de `home`, leídos aparte (se veían leyendo la carpeta en cada dibujo).
    fn instancias_paquetes(
        &mut self,
        home: PathBuf,
        cx: &mut Context<Self>,
    ) -> Option<Vec<(&'static str, String)>> {
        let p = &mut self.majestic.instancias.paquetes;
        if p.dato.as_ref().is_some_and(|(h, _)| *h != home) {
            *p = Pedido::default();
        }
        if p.toca(Duration::from_secs(5)) {
            p.cargando = true;
            cx.spawn(async move |this, cx| {
                let leidos = cx
                    .background_spawn(async move {
                        let v = paquetes(&home);
                        (home, v)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let p = &mut this.majestic.instancias.paquetes;
                    p.cargando = false;
                    p.cuando = Some(Instant::now());
                    if p.dato.as_ref() != Some(&leidos) {
                        p.dato = Some(leidos);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        let dato = self.majestic.instancias.paquetes.dato.as_ref()?;
        Some(dato.1.clone())
    }

    // --- La pantalla ---------------------------------------------------------------------------

    pub(super) fn majestic_instalaciones(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let lista = self.instances.list.clone();
        let elegida = self.selected_instance().cloned();
        let cabecera = Self::majestic_cabecera(
            "Instancias",
            String::new(),
            Some(
                div().child(
                    boton("instancia-nueva", Tono::Principal, Tam::Normal)
                        .child(icono("mas", 16., c(Tono::Principal.letra())))
                        .child("Nueva instancia")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.majestic_nueva_instancia(cx);
                        })),
                ),
            ),
        );
        let tag = self.selected().cloned();
        let mut lateral = div().w(px(290.)).flex_none().flex().flex_col().gap(px(12.));
        for (i, inst) in lista.iter().enumerate() {
            let on = elegida.as_ref().is_some_and(|e| e.id == inst.id);
            let esta = inst.clone();
            // Lo que juega, o por dónde va su descarga.
            let juega = match self.majestic_archivos_de(inst) {
                Some(Estan::Bajando(que, p)) => jugar::con_tanto(&que, p),
                Some(Estan::Faltan(Some(_))) => "No se pudo descargar".into(),
                _ => Edicion::de(inst, inst.version.as_deref().or(tag.as_deref())).larga(),
            };
            let base = if on { tarjeta_elegida() } else { tarjeta() };
            lateral = lateral.child(
                base.id(ElementId::named_usize("instalacion", i))
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .p(px(16.))
                    .cursor_pointer()
                    .when(!on, |d| d.hover(|s| s.border_color(ca(LILA, 0.35))))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .size(px(42.))
                            .rounded(px(4.))
                            .bg(if on {
                                degradado()
                            } else {
                                degradado_suave(0.25)
                            })
                            .child(icono("cubo", 20., c(0xffffff))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w_0()
                            .child(
                                texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                    .truncate()
                                    .child(inst.name.clone()),
                            )
                            .child(
                                texto(12.5, FontWeight::SEMIBOLD, c(SUAVE))
                                    .truncate()
                                    .child(juega),
                            ),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.select_instance(&esta);
                        this.majestic.instancias.renombrar = None;
                        this.majestic.instancias.borrar = None;
                        this.majestic.instancias.error = None;
                        cx.notify();
                    })),
            );
        }
        let Some(inst) = elegida else {
            return cuerpo("pantalla-instalaciones").child(cabecera).child(
                tarjeta().p(px(22.)).child(
                    texto(14.5, FontWeight::NORMAL, c(SUAVE))
                        .line_height(px(21.))
                        .child("No hay instancias."),
                ),
            );
        };
        let detalle = self.instancias_detalle(&inst, cx);
        cuerpo("pantalla-instalaciones").child(cabecera).child(
            div()
                .flex_shrink_0()
                .flex()
                .gap(px(22.))
                .items_start()
                .child(lateral)
                .child(detalle),
        )
    }

    /// El cargador de una instancia de Java y el menú para cambiar su versión.
    fn instancias_cargador(
        &mut self,
        inst: &Instance,
        cx: &mut Context<Self>,
    ) -> Option<(&'static str, Div)> {
        let java = inst.java.as_ref()?;
        let cargador = java.loader.as_ref()?;
        let clave = (cargador.kind, java.minecraft.clone());
        self.crear_pedir_cargador(clave.clone(), cx);
        let versiones = self.crear_versiones_de(&clave).unwrap_or_default();
        let opciones = versiones
            .iter()
            .map(|v| (v.version.clone(), v.version == cargador.version))
            .collect();
        let menu = self.explorar_menu(
            "instancia-cargador",
            cargador.version.clone(),
            opciones,
            false,
            Launcher::instancias_cambiar_cargador,
            cx,
        );
        Some((cargador.kind.name(), div().flex().child(menu)))
    }

    /// Cambia la versión del cargador de la instancia elegida por la `i` de la lista; sus archivos
    /// se descargan solos (`archivos`).
    fn instancias_cambiar_cargador(&mut self, i: usize) {
        let Some((id, java)) = self
            .selected_instance()
            .and_then(|x| Some((x.id.clone(), x.java.clone()?)))
        else {
            return;
        };
        let Some(actual) = java.loader else {
            return;
        };
        let Some(nueva) = self
            .crear_versiones_de(&(actual.kind, java.minecraft))
            .and_then(|v| Some(v.get(i)?.version.clone()))
            .filter(|v| *v != actual.version)
        else {
            return;
        };
        if self.client.is_some() {
            self.majestic.instancias.error = Some("Cierra el juego antes de cambiarla.".into());
            return;
        }
        let r = instances::edit_id(&id, |m| {
            m.java.get_or_insert_default().loader = Some(horizon_launcher::loaders::Loader {
                kind: actual.kind,
                version: nueva,
            });
        });
        self.majestic.instancias.error = r.err();
        self.majestic_archivos_borrada(&id);
        self.reload_instances();
    }

    fn instancias_detalle(&mut self, inst: &Instance, cx: &mut Context<Self>) -> Div {
        let de_java = inst.java.is_some();
        let ocupada = self.majestic.instancias.ocupada;
        let estan = self.majestic_archivos_de(inst);
        let edicion = Edicion::de(inst, self.selected().map(|t| t.as_str()));
        let cambia_nombre = self.majestic.instancias.renombrar.as_ref() == Some(&inst.id);
        let nombre = if cambia_nombre {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(self.majestic_campo(Field::InstanceName, "Nombre", 300., cx))
                .child(
                    boton("instancia-nombre", Tono::Principal, Tam::Chico)
                        .child("Guardar")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.instancias_renombrar(cx);
                            cx.notify();
                        })),
                )
                .child(
                    boton("instancia-nombre-no", Tono::Secundario, Tam::Chico)
                        .child("Cancelar")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.majestic.instancias.renombrar = None;
                            cx.notify();
                        })),
                )
        } else {
            titular(24., c(0xffffff)).child(inst.name.clone())
        };

        let mut acciones = div().flex().flex_wrap().gap(px(10.));
        acciones = acciones.child(
            boton("instancia-configurar", Tono::Secundario, Tam::Chico)
                .child(icono("barras", 15., c(Tono::Secundario.letra())))
                .child("Configurar")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.majestic_ir(Pagina::Juego);
                    this.majestic.juego.solo_esta();
                    cx.notify();
                })),
        );
        let home = inst.home.clone();
        acciones = acciones.child(
            boton("instalacion-carpeta", Tono::Secundario, Tam::Chico)
                .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                .child("Abrir la carpeta")
                .on_click(move |_, _, cx| {
                    let _ = std::fs::create_dir_all(&home);
                    cx.open_with_system(&home);
                }),
        );
        let (id, actual) = (inst.id.clone(), inst.name.clone());
        acciones = acciones.child(
            boton("instancia-renombrar", Tono::Secundario, Tam::Chico)
                .child("Renombrar")
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.servers.text(Field::InstanceName).set(actual.clone());
                    this.servers.focus_soon = Some(Field::InstanceName);
                    this.majestic.instancias.renombrar = Some(id.clone());
                    cx.notify();
                })),
        );
        let esta = inst.clone();
        let duplicar = boton("instancia-duplicar", Tono::Secundario, Tam::Chico)
            .child(icono("copiar", 15., c(Tono::Secundario.letra())))
            .child("Duplicar");
        acciones = acciones.child(if ocupada.is_some() {
            apagado(duplicar)
        } else {
            duplicar.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.instancias_duplicar(&esta, cx);
                cx.notify();
            }))
        });
        let reparar = boton("instalacion-reparar", Tono::Secundario, Tam::Chico)
            .child(icono("recargar", 15., c(Tono::Secundario.letra())))
            .child("Reparar archivos");
        if de_java {
            let esta = inst.clone();
            let ocupados = matches!(estan, Some(Estan::Bajando(..) | Estan::EnCola));
            acciones = acciones.child(
                if ocupados || self.client.is_some() || self.owner != Some(true) {
                    apagado(reparar)
                } else {
                    reparar.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic_reparar_archivos(&esta, cx);
                        cx.notify();
                    }))
                },
            );
        } else {
            acciones = acciones.child(
                if self.preparing || self.client.is_some() || self.selected().is_none() {
                    apagado(reparar)
                } else {
                    reparar.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.prepare(backend::MinecraftFrom::Install);
                        cx.notify();
                    }))
                },
            );
        }
        let id = inst.id.clone();
        acciones = acciones.child(
            boton("instancia-borrar", Tono::Secundario, Tam::Chico)
                .child(icono("papelera", 15., c(ROJO_TEXTO)))
                .child("Borrar")
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.instancias.borrar = Some(id.clone());
                    this.majestic.instancias.error = None;
                    cx.notify();
                })),
        );

        let mut detalle = tarjeta()
            .flex_1()
            .min_w_0()
            .px(px(28.))
            .py(px(24.))
            .flex()
            .flex_col()
            .gap(px(18.))
            .child(div().flex().flex_col().gap(px(5.)).child(nombre).child(
                texto(13.5, FontWeight::NORMAL, c(TENUE)).child(format!(
                    "{} · {}",
                    edicion.larga(),
                    horas(inst.played)
                )),
            ))
            .child(acciones);
        match estan {
            Some(Estan::Bajando(que, p)) => {
                detalle = detalle.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(
                            texto(13.5, FontWeight::BOLD, c(LILA))
                                .flex_none()
                                .child(jugar::con_tanto(&que, p)),
                        )
                        .child(div().flex_1().child(progreso(p.unwrap_or(0.))))
                        .child(
                            boton("instancia-parar", Tono::Secundario, Tam::Chico)
                                .child("Cancelar")
                                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                    this.majestic_parar_archivos();
                                    cx.notify();
                                })),
                        ),
                );
            }
            Some(Estan::Faltan(motivo)) => {
                let id = inst.id.clone();
                detalle = detalle.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(
                            texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                                .flex_1()
                                .min_w_0()
                                .line_height(px(19.))
                                .child(match motivo {
                                    Some(e) => format!("No se pudo descargar: {e}"),
                                    None => "Descarga cancelada.".into(),
                                }),
                        )
                        .child(
                            boton("instancia-reintentar", Tono::Principal, Tam::Chico)
                                .child("Descargar")
                                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                    this.majestic_bajar_archivos(id.clone(), cx);
                                    cx.notify();
                                })),
                        ),
                );
            }
            Some(Estan::EnCola) => {
                detalle =
                    detalle.child(texto(13.5, FontWeight::BOLD, c(LILA)).child("En cola…"));
            }
            _ => {}
        }
        if let Some(que) = ocupada {
            detalle = detalle.child(texto(14., FontWeight::BOLD, c(LILA)).child(que));
        }
        if !self.majestic.crear.abierta() {
            if let Some(e) = &self.majestic.instancias.error {
                detalle = detalle.child(
                    texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                        .line_height(px(19.))
                        .child(e.clone()),
                );
            }
        }
        if self.majestic.instancias.borrar.as_ref() == Some(&inst.id) && ocupada.is_none() {
            let id = inst.id.clone();
            detalle = detalle.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .px(px(18.))
                    .py(px(14.))
                    .bg(ca(ROJO, 0.12))
                    .border_1()
                    .border_color(ca(ROJO, 0.45))
                    .child(
                        texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                            .flex_1()
                            .min_w_0()
                            .line_height(px(19.))
                            .child(if inst.kind == instances::Kind::Default {
                                format!(
                                    "¿Quitar «{}»? Sus mundos se quedan y se puede recuperar.",
                                    inst.name
                                )
                            } else {
                                format!(
                                    "¿Borrar «{}» con sus mundos? Va a la papelera.",
                                    inst.name
                                )
                            }),
                    )
                    .child(
                        boton("instancia-borrar-si", Tono::Peligro, Tam::Chico)
                            .child("Borrar")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.instancias_borrar(id.clone(), cx);
                                cx.notify();
                            })),
                    )
                    .child(
                        boton("instancia-borrar-no", Tono::Secundario, Tam::Chico)
                            .child("Cancelar")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.majestic.instancias.borrar = None;
                                cx.notify();
                            })),
                    ),
            );
        }
        if let Some((nombre, menu)) = self.instancias_cargador(inst, cx) {
            detalle = detalle
                .child(titulo(&format!("Versión de {nombre}")))
                .child(menu);
        }
        if !de_java {
            detalle = detalle
                .child(titulo("Versión del juego"))
                .child(self.majestic_panel_versiones(cx));
        }
        detalle = detalle.child(titulo("Shaders y paquetes de recursos"));
        let leidos = self.instancias_paquetes(inst.home.clone(), cx);
        let mut filas = div().flex().flex_col().gap(px(2.));
        match &leidos {
            None => {}
            Some(v) if v.is_empty() => {
                filas = filas.child(
                    texto(13.5, FontWeight::NORMAL, c(SUAVE))
                        .child("Ninguno todavía."),
                );
            }
            Some(v) => {
                for (carpeta, nombre) in v {
                    let shader = *carpeta == "shaderpacks";
                    filas = filas.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .py(px(10.))
                            .border_b_1()
                            .border_color(ca(0xffffff, 0.06))
                            .child(hueco_icono(
                                if shader { "estrella" } else { "paquete" },
                                34.,
                                VIOLETA,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.))
                                    .child(
                                        texto(14., FontWeight::BOLD, c(TINTA))
                                            .truncate()
                                            .child(nombre.clone()),
                                    )
                                    .child(texto(12., FontWeight::NORMAL, c(TENUE)).child(
                                        if shader {
                                            "Shaders"
                                        } else {
                                            "Paquete de recursos"
                                        },
                                    )),
                            ),
                    );
                }
            }
        }
        detalle.child(filas)
    }
}

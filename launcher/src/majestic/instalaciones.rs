//! Instancias: cada una guarda sus propios mundos, paquetes y versión del juego. La elegida juega
//! con JUGAR; aquí se crean (de Majestic Edition, de Minecraft o con mods de Java), se duplican, se
//! les cambia el nombre, se borran, se abre su configuración y se elige su versión (`versiones`).
use super::*;
use crate::new_instance::{JavaChoice, NewKind, VersionList};
use horizon_launcher::instances::{self, Channel, Instance};
use horizon_launcher::loaders::Kind as Cargador;
use horizon_launcher::minecraft_versions::Kind as Clase;
use novedades::{caja_encima, ventana_encima};
use servers_page::Field;
use std::path::PathBuf;

/// Las versiones de Minecraft que se enseñan de una vez al crear una: las demás, buscándolas.
const FILAS: usize = 60;

/// Lo que se está haciendo con las instancias.
#[derive(Default)]
pub(crate) struct Instancias {
    crear: Option<Crear>,
    /// La que cambia de nombre y la que espera el sí para borrarse.
    renombrar: Option<String>,
    borrar: Option<String>,
    /// Un trabajo en marcha: qué es (se hace aparte; copiar mundos puede tardar).
    ocupada: Option<&'static str>,
    error: Option<String>,
    /// Los paquetes de la carpeta de la elegida, leídos aparte cada pocos segundos.
    paquetes: Pedido<(PathBuf, Vec<(&'static str, String)>)>,
}

/// La ventana de una instancia nueva. Su nombre es `Field::InstanceName`.
struct Crear {
    java: JavaChoice,
    /// La versión de Majestic Edition en la que se queda; `None`, siempre la última.
    version: Option<String>,
    /// El nombre que se propuso: si el jugador no lo cambia, sigue a lo que elige.
    propuesto: String,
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

/// `base`, o «base 2», «base 3»… si ya hay una que se llama así.
fn nombre_libre(base: &str, usados: &[&str]) -> String {
    let libre = |n: &str| !usados.iter().any(|u| u.eq_ignore_ascii_case(n));
    if libre(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|n| libre(n))
        .unwrap_or_else(|| base.to_string())
}

/// Lo que juega una instancia, en una línea.
fn que_juega(inst: &Instance) -> String {
    match &inst.java {
        Some(j) => match &j.loader {
            Some(l) => format!("Minecraft {} con {}", j.minecraft, l.kind.name()),
            None => format!("Minecraft {}", j.minecraft),
        },
        None => match &inst.version {
            Some(tag) => versiones::nombre_version(tag),
            None => format!(
                "Majestic Edition {}",
                horizon_platform::version::VANILLA_VERSION
            ),
        },
    }
}

/// Una fila de una lista en la que se elige una.
fn elegible(id: ElementId, on: bool, nombre: String, detalle: String) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .h(px(40.))
        .px(px(14.))
        .cursor_pointer()
        .bg(ca(VIOLETA, if on { 0.22 } else { 0. }))
        .hover(|s| s.bg(ca(0xffffff, 0.08)))
        .child(
            texto(
                14.,
                FontWeight::SEMIBOLD,
                c(if on { 0xffffff } else { TINTA }),
            )
            .flex_1()
            .min_w_0()
            .truncate()
            .child(nombre),
        )
        .child(texto(12.5, FontWeight::NORMAL, c(TENUE)).child(detalle))
        .children(on.then(|| icono("check", 15., c(VIOLETA))))
}

impl Launcher {
    fn instancias_nombres(&self) -> Vec<&str> {
        self.instances
            .list
            .iter()
            .map(|i| i.name.as_str())
            .chain(self.instances.removed.as_deref())
            .collect()
    }

    /// Hace `trabajo` aparte (copia, borra o cambia una instancia) y luego `despues` con lo que dio.
    fn instancias_hacer<T: Send + 'static>(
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

    // --- Crear ---------------------------------------------------------------------------------

    fn instancias_propuesta(&self, java: &JavaChoice) -> String {
        let base = match java.kind {
            NewKind::Horizon => "Mi Majestic".to_string(),
            _ => {
                let versiones = match &self.instances.versions {
                    VersionList::Ready(v) => Some(v),
                    _ => None,
                };
                match java.minecraft(versiones) {
                    Some(mc) => java.default_name(&mc),
                    None => "Minecraft".to_string(),
                }
            }
        };
        nombre_libre(&base, &self.instancias_nombres())
    }

    pub(super) fn majestic_nueva_instancia(&mut self, cx: &mut Context<Self>) {
        let java = JavaChoice::default();
        let propuesto = self.instancias_propuesta(&java);
        self.servers
            .text(Field::InstanceName)
            .set(propuesto.clone());
        self.servers.text(Field::InstanceVersion).set(String::new());
        self.servers.focus_soon = Some(Field::InstanceName);
        self.majestic.instancias.renombrar = None;
        self.majestic.instancias.error = None;
        self.majestic.instancias.crear = Some(Crear {
            java,
            version: None,
            propuesto,
        });
        self.load_versions(cx);
        cx.notify();
    }

    /// Cambia lo que se elige en la ventana, y el nombre propuesto si no lo ha escrito el jugador.
    fn instancias_elegir(&mut self, f: impl FnOnce(&mut Crear)) {
        let Some(mut crear) = self.majestic.instancias.crear.take() else {
            return;
        };
        f(&mut crear);
        let escrito = self.servers.value(Field::InstanceName).trim().to_string();
        if escrito.is_empty() || escrito == crear.propuesto {
            crear.propuesto = self.instancias_propuesta(&crear.java);
            self.servers
                .text(Field::InstanceName)
                .set(crear.propuesto.clone());
        }
        self.majestic.instancias.crear = Some(crear);
    }

    /// Intro en el nombre: crea la instancia o guarda su nombre nuevo.
    pub(crate) fn majestic_nombre_listo(&mut self, cx: &mut Context<Self>) {
        if self.majestic.instancias.crear.is_some() {
            self.instancias_crear(cx);
        } else if self.majestic.instancias.renombrar.is_some() {
            self.instancias_renombrar(cx);
        }
    }

    fn instancias_crear(&mut self, cx: &mut Context<Self>) {
        let Some(crear) = &self.majestic.instancias.crear else {
            return;
        };
        let (java, version, propuesto) = (
            crear.java.clone(),
            crear.version.clone(),
            crear.propuesto.clone(),
        );
        let nombre = self.servers.value(Field::InstanceName).trim().to_string();
        let nombre = if nombre.is_empty() { propuesto } else { nombre };
        if java.kind == NewKind::Horizon {
            // La versión que le falta se descarga después de crearla.
            let falta = match &version {
                Some(tag) if !self.installed.contains(tag) => self.majestic_publicada(Some(tag)),
                None if self.installed.is_empty() => self.majestic_publicada(None),
                _ => None,
            };
            let bajando = falta.as_ref().map(|r| r.tag.clone());
            // La última no se fija: sigue a las que vengan.
            let ultima = self
                .installed
                .first()
                .cloned()
                .into_iter()
                .chain(bajando.clone());
            let ultima = ultima.max_by(|a, b| backend::compare_versions(a, b));
            let fija = version.filter(|v| Some(v) != ultima.as_ref());
            self.instancias_hacer(
                "Creando la instancia…",
                move || {
                    instances::create_with_installation(
                        &nombre,
                        None,
                        fija,
                        Channel::Nightly,
                        bajando.as_deref(),
                    )
                },
                move |this, hecha, _| {
                    this.majestic.instancias.crear = None;
                    this.select_instance(&hecha);
                    if let Some(release) = falta {
                        this.install_for_instance(release);
                    }
                },
                cx,
            );
            return;
        }
        let versiones = match &self.instances.versions {
            VersionList::Ready(v) => Some(v),
            _ => None,
        };
        let Some(mc) = java.minecraft(versiones) else {
            self.majestic.instancias.error =
                Some("Aún no ha llegado la lista de versiones de Mojang.".into());
            return;
        };
        self.instancias_hacer(
            "Creando la instancia…",
            move || crate::new_instance::create_java(&java, &nombre, &mc),
            |this, hecha, _| {
                this.majestic.instancias.crear = None;
                this.select_instance(&hecha);
            },
            cx,
        );
    }

    /// La ventana de una instancia nueva.
    pub(super) fn majestic_crear(
        &mut self,
        alto: f32,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let crear = self.majestic.instancias.crear.as_ref()?;
        let (java, version) = (crear.java.clone(), crear.version.clone());
        let ocupada = self.majestic.instancias.ocupada;
        let mut caja = caja_encima(620.)
            .max_h(px((alto - 60.).max(360.)))
            .child(titular(26., c(TINTA)).flex_none().child("Nueva instancia"))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(texto(13., FontWeight::SEMIBOLD, c(SUAVE)).child("Nombre"))
                    .child(self.majestic_campo(Field::InstanceName, "Nombre", 558., cx)),
            );

        let mut clases = pestanas().flex_none();
        for (i, (clase, nombre)) in [
            (NewKind::Horizon, "Majestic Edition"),
            (NewKind::Vanilla, "Minecraft (Java)"),
            (NewKind::Modded, "Con mods de Java"),
        ]
        .into_iter()
        .enumerate()
        {
            clases = clases.child(
                pestana(
                    ElementId::named_usize("crear-clase", i),
                    nombre,
                    None,
                    java.kind == clase,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.instancias_elegir(|x| x.java.kind = clase);
                    cx.notify();
                })),
            );
        }
        caja = caja.child(clases);
        let lista = |id: &'static str| {
            div()
                .id(id)
                .flex_1()
                .min_h(px(120.))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .bg(ca(0x000000, 0.22))
        };

        if java.kind == NewKind::Horizon {
            let mut filas = lista("crear-versiones").child(
                elegible(
                    "crear-ultima".into(),
                    version.is_none(),
                    "Siempre la última que descargues".into(),
                    "recomendado".into(),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.instancias_elegir(|x| x.version = None);
                    cx.notify();
                })),
            );
            for (i, v) in self
                .majestic_versiones()
                .into_iter()
                .filter(|v| versiones::es_majestic(&v.tag))
                .enumerate()
            {
                let tag = v.tag.clone();
                filas = filas.child(
                    elegible(
                        ElementId::named_usize("crear-version", i),
                        version.as_ref() == Some(&v.tag),
                        versiones::nombre_version(&v.tag),
                        if v.instalada {
                            "descargada".into()
                        } else {
                            "se descarga al crearla".into()
                        },
                    )
                    .on_click(cx.listener(
                        move |this, _: &ClickEvent, _, cx| {
                            let tag = tag.clone();
                            this.instancias_elegir(|x| x.version = Some(tag));
                            cx.notify();
                        },
                    )),
                );
            }
            caja = caja.child(filas);
        } else {
            if java.kind == NewKind::Modded {
                let mut cargadores = pestanas().flex_none();
                for (i, cargador) in Cargador::ALL.into_iter().enumerate() {
                    cargadores = cargadores.child(
                        pestana(
                            ElementId::named_usize("crear-cargador", i),
                            cargador.name(),
                            None,
                            java.loader == cargador,
                        )
                        .on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.instancias_elegir(|x| x.java.loader = cargador);
                                cx.notify();
                            },
                        )),
                    );
                }
                caja = caja.child(cargadores);
            }
            let snapshots = java.snapshots;
            caja = caja.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(14.))
                    .child(self.majestic_campo(
                        Field::InstanceVersion,
                        "Buscar una versión: 1.21.4",
                        300.,
                        cx,
                    ))
                    .child(div().flex_1())
                    .child(texto(13.5, FontWeight::NORMAL, c(SUAVE)).child("Snapshots"))
                    .child(
                        interruptor("crear-snapshots", snapshots).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.instancias_elegir(|x| x.java.snapshots = !snapshots);
                                cx.notify();
                            },
                        )),
                    ),
            );
            let busca = self
                .servers
                .value(Field::InstanceVersion)
                .trim()
                .to_lowercase();
            let mut filas = lista("crear-minecraft");
            filas = match &self.instances.versions {
                VersionList::Ready(v) => {
                    let elegida = java.minecraft(Some(v));
                    for (i, mc) in v
                        .all
                        .iter()
                        .filter(|x| {
                            (x.kind == Clase::Release || snapshots && x.kind == Clase::Snapshot)
                                && x.id.to_lowercase().contains(&busca)
                        })
                        .take(FILAS)
                        .enumerate()
                    {
                        let id = mc.id.clone();
                        filas = filas.child(
                            elegible(
                                ElementId::named_usize("crear-mc", i),
                                elegida.as_ref() == Some(&mc.id),
                                mc.id.clone(),
                                mc.released.get(..10).unwrap_or_default().to_string(),
                            )
                            .on_click(cx.listener(
                                move |this, _: &ClickEvent, _, cx| {
                                    let id = id.clone();
                                    this.instancias_elegir(|x| x.java.version = Some(id));
                                    cx.notify();
                                },
                            )),
                        );
                    }
                    filas
                }
                VersionList::Failed(e) => filas.p(px(16.)).child(
                    texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                        .child(format!("No se pudo leer la lista de Mojang: {e}")),
                ),
                _ => filas.p(px(16.)).child(
                    texto(13.5, FontWeight::NORMAL, c(SUAVE)).child("Leyendo la lista de Mojang…"),
                ),
            };
            caja = caja.child(filas).child(
                texto(12.5, FontWeight::NORMAL, c(TENUE))
                    .flex_none()
                    .line_height(px(18.))
                    .child(
                        "Es el Minecraft de Mojang, con Java: sin el motor de Majestic. La primera \
                         vez que juegas se descarga con tu cuenta.",
                    ),
            );
        }
        if let Some(e) = &self.majestic.instancias.error {
            caja = caja.child(
                texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                    .flex_none()
                    .line_height(px(19.))
                    .child(e.clone()),
            );
        }
        let mut botones = div().flex().flex_none().justify_end().gap(px(12.));
        if let Some(nombre) = self.instances.removed.clone() {
            botones = botones
                .child(
                    boton("crear-recuperar", Tono::Secundario, Tam::Normal)
                        .child(format!("Recuperar «{nombre}»"))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            match instances::restore_default() {
                                Ok(vuelta) => {
                                    this.majestic.instancias.crear = None;
                                    this.reload_instances();
                                    this.select_instance(&vuelta);
                                }
                                Err(e) => this.majestic.instancias.error = Some(e),
                            }
                            cx.notify();
                        })),
                )
                .child(div().flex_1());
        }
        let hacer =
            boton("crear-crear", Tono::Principal, Tam::Normal).child(ocupada.unwrap_or("Crear"));
        botones = botones
            .child(
                boton("crear-cancelar", Tono::Secundario, Tam::Normal)
                    .child("Cancelar")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic.instancias.crear = None;
                        this.majestic.instancias.error = None;
                        cx.notify();
                    })),
            )
            .child(if ocupada.is_some() {
                apagado(hacer)
            } else {
                hacer.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.instancias_crear(cx);
                    cx.notify();
                }))
            });
        Some(ventana_encima("crear-instancia").child(caja.child(botones)))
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
            "Cada una guarda sus propios mundos, paquetes, versión y configuración.".into(),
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
        let mut lateral = div().w(px(290.)).flex_none().flex().flex_col().gap(px(12.));
        for (i, inst) in lista.iter().enumerate() {
            let on = elegida.as_ref().is_some_and(|e| e.id == inst.id);
            let esta = inst.clone();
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
                                    .child(que_juega(inst)),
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
                        .child("Aún no hay instancias: crea la primera."),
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

    fn instancias_detalle(&mut self, inst: &Instance, cx: &mut Context<Self>) -> Div {
        let de_java = inst.java.is_some();
        let ocupada = self.majestic.instancias.ocupada;
        let version = match &inst.java {
            Some(j) => j.minecraft.clone(),
            None => self
                .selected()
                .map(|t| backend::game_version(t))
                .unwrap_or_else(|| horizon_platform::version::VANILLA_VERSION.into()),
        };
        let estado = if de_java {
            "lista para jugar"
        } else {
            match self.selected() {
                None => "falta descargarla",
                Some(t) if backend::is_prepared(t) => "lista para jugar",
                Some(_) => "se prepara la primera vez que juegues",
            }
        };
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
        if !de_java {
            let reparar = boton("instalacion-reparar", Tono::Secundario, Tam::Chico)
                .child(icono("recargar", 15., c(Tono::Secundario.letra())))
                .child("Reparar archivos");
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
                    "Minecraft {version} · {estado} · {}",
                    horas(inst.played)
                )),
            ))
            .child(acciones);
        if let Some(que) = ocupada {
            detalle = detalle.child(texto(14., FontWeight::BOLD, c(LILA)).child(que));
        }
        if self.majestic.instancias.crear.is_none() {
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
                                    "¿Quitar «{}»? Sus mundos se quedan en la carpeta del juego y \
                                     se puede recuperar en «Nueva instancia».",
                                    inst.name
                                )
                            } else {
                                format!(
                                    "¿Borrar «{}»? Sus mundos, paquetes y ajustes van a la papelera.",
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
        if !de_java {
            detalle = detalle
                .child(titulo("Versión del juego"))
                .child(self.majestic_panel_versiones(cx));
        }
        detalle = detalle.child(titulo("Paquetes de esta instancia"));
        let leidos = self.instancias_paquetes(inst.home.clone(), cx);
        let mut filas = div().flex().flex_col().gap(px(2.));
        match &leidos {
            None => {}
            Some(v) if v.is_empty() => {
                filas = filas.child(
                    texto(13.5, FontWeight::NORMAL, c(SUAVE))
                        .child("Aún no tiene shaders ni paquetes de recursos."),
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
        detalle.child(filas).child(
            texto(12.5, FontWeight::NORMAL, c(TENUE)).child(
                "Instala más en «Mods y shaders»: se guardan en la carpeta de esta instancia.",
            ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_instancia_nueva_no_repite_nombre() {
        assert_eq!(nombre_libre("Mi Majestic", &["Majestic"]), "Mi Majestic");
        assert_eq!(
            nombre_libre("Mi Majestic", &["mi majestic", "Mi Majestic 2"]),
            "Mi Majestic 3"
        );
    }
}

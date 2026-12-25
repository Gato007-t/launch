//! La ventana de una instancia nueva: qué juega (Majestic, Minecraft o uno de los cargadores de
//! mods), la versión de Minecraft y, si lleva cargador, la suya. Solo salen las versiones para las
//! que ese cargador existe. Al crearla empieza a bajarse sola (`archivos`).
use super::*;
use crate::new_instance::{JavaChoice, NewKind, VersionList};
use horizon_launcher::instances::{self, Channel};
use horizon_launcher::loaders::{self, Kind as Cargador, Listed};
use horizon_launcher::minecraft_versions::{Kind as Clase, Versions};
use novedades::{caja_encima, ventana_encima};
use servers_page::Field;
use std::collections::HashSet;
use std::sync::Arc;

/// Las versiones que se enseñan de una vez en una lista: las demás, buscándolas.
const FILAS: usize = 80;

/// Lo que puede jugar una instancia, en el orden de las pestañas.
const CLASES: [(&str, NewKind, Cargador); 6] = [
    ("Majestic", NewKind::Horizon, Cargador::Fabric),
    ("Minecraft", NewKind::Vanilla, Cargador::Fabric),
    ("Forge", NewKind::Modded, Cargador::Forge),
    ("Fabric", NewKind::Modded, Cargador::Fabric),
    ("NeoForge", NewKind::Modded, Cargador::NeoForge),
    ("Quilt", NewKind::Modded, Cargador::Quilt),
];

#[derive(Default)]
pub(crate) struct Creacion {
    ventana: Option<Ventana>,
    /// Las versiones de Minecraft de cada cargador, y las suyas para cada una: se piden una vez.
    minecrafts: Vec<(Cargador, Pedido<Arc<HashSet<String>>>)>,
    versiones: Vec<((Cargador, String), Pedido<Arc<Vec<Listed>>>)>,
}

impl Creacion {
    pub fn abierta(&self) -> bool {
        self.ventana.is_some()
    }

    pub fn cerrar(&mut self) {
        self.ventana = None;
    }
}

/// Lo elegido. Su nombre es `Field::InstanceName`.
#[derive(Clone)]
struct Ventana {
    java: JavaChoice,
    /// La versión de Majestic en la que se queda; `None`, siempre la última.
    version: Option<String>,
    /// El nombre que se propuso: si el jugador no lo cambia, sigue a lo que elige.
    propuesto: String,
}

/// La versión de Minecraft que se crea: la elegida o, sin elegir, la más nueva que existe para el
/// cargador (`admite`: con todas las de Mojang si no lleva).
fn elegida(
    escogida: Option<&String>,
    todas: &Versions,
    admite: Option<&HashSet<String>>,
) -> Option<String> {
    let vale = |id: &String| admite.is_none_or(|a| a.contains(id));
    if let Some(id) = escogida.filter(|id| vale(id)) {
        return Some(id.clone());
    }
    if vale(&todas.latest_release) {
        return Some(todas.latest_release.clone());
    }
    todas
        .all
        .iter()
        .find(|v| v.kind == Clase::Release && vale(&v.id))
        .map(|v| v.id.clone())
}

/// `base`, o «base 2», «base 3»… si ya hay una que se llama así.
pub(super) fn nombre_libre(base: &str, usados: &[&str]) -> String {
    let libre = |n: &str| !usados.iter().any(|u| u.eq_ignore_ascii_case(n));
    if libre(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|n| libre(n))
        .unwrap_or_else(|| base.to_string())
}

/// Una fila de una lista en la que se elige una.
fn elegible(id: ElementId, on: bool, nombre: String, detalle: String) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .h(px(38.))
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

fn lista(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_1()
        .min_h(px(120.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .bg(ca(0x000000, 0.22))
}

/// Una columna con su nombre encima.
fn columna(nombre: &str, dentro: impl IntoElement) -> Div {
    div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            texto(13., FontWeight::SEMIBOLD, c(SUAVE))
                .flex_none()
                .child(nombre.to_string()),
        )
        .child(dentro)
}

/// Lo que se dice en una lista sin filas.
fn aviso(d: Stateful<Div>, malo: bool, que: String) -> Stateful<Div> {
    d.p(px(16.)).child(
        texto(
            13.5,
            if malo {
                FontWeight::BOLD
            } else {
                FontWeight::NORMAL
            },
            c(if malo { ROJO_TEXTO } else { SUAVE }),
        )
        .line_height(px(20.))
        .child(que),
    )
}

impl Launcher {
    pub(super) fn instancias_nombres(&self) -> Vec<&str> {
        self.instances
            .list
            .iter()
            .map(|i| i.name.as_str())
            .chain(self.instances.removed.as_deref())
            .collect()
    }

    /// La versión de Minecraft elegida en la ventana, cuando se sabe.
    fn crear_minecraft(&self, java: &JavaChoice) -> Option<String> {
        let VersionList::Ready(todas) = &self.instances.versions else {
            return None;
        };
        let admite = match java.kind {
            NewKind::Modded => {
                Some(pedido(&self.majestic.crear.minecrafts, &java.loader)?.dato.as_ref()?)
            }
            _ => None,
        };
        elegida(java.version.as_ref(), todas, admite.map(|a| a.as_ref()))
    }

    fn crear_propuesta(&self, java: &JavaChoice) -> String {
        let quien = match java.kind {
            NewKind::Horizon => "Majestic",
            NewKind::Vanilla => "Minecraft",
            NewKind::Modded => java.loader.name(),
        };
        let base = match java.kind {
            NewKind::Horizon => quien.to_string(),
            _ => match self.crear_minecraft(java) {
                Some(mc) => format!("{quien} {mc}"),
                None => quien.to_string(),
            },
        };
        nombre_libre(&base, &self.instancias_nombres())
    }

    pub(super) fn majestic_nueva_instancia(&mut self, cx: &mut Context<Self>) {
        let java = JavaChoice::default();
        let propuesto = self.crear_propuesta(&java);
        self.servers
            .text(Field::InstanceName)
            .set(propuesto.clone());
        self.servers.text(Field::InstanceVersion).set(String::new());
        self.servers.focus_soon = Some(Field::InstanceName);
        self.majestic.instancias.empezar_de_cero();
        self.majestic.crear.ventana = Some(Ventana {
            java,
            version: None,
            propuesto,
        });
        // Si la lista de Mojang no llegó la otra vez, se pide de nuevo.
        if matches!(self.instances.versions, VersionList::Failed(_)) {
            self.instances.versions = VersionList::NotAsked;
        }
        self.load_versions(cx);
        cx.notify();
    }

    /// Para las capturas: la ventana abierta en la pestaña `clase`.
    pub(super) fn majestic_crear_en(&mut self, clase: usize, cx: &mut Context<Self>) {
        self.majestic_nueva_instancia(cx);
        if let Some((_, kind, loader)) = CLASES.get(clase).copied() {
            self.crear_elegir(|v| {
                v.java.kind = kind;
                v.java.loader = loader;
            });
        }
    }

    /// Cambia lo elegido, y el nombre propuesto si no lo ha escrito el jugador.
    fn crear_elegir(&mut self, f: impl FnOnce(&mut Ventana)) {
        let Some(mut ventana) = self.majestic.crear.ventana.take() else {
            return;
        };
        f(&mut ventana);
        self.crear_renombrar(&mut ventana);
        self.majestic.crear.ventana = Some(ventana);
    }

    fn crear_renombrar(&mut self, ventana: &mut Ventana) {
        let escrito = self.servers.value(Field::InstanceName).trim().to_string();
        if escrito.is_empty() || escrito == ventana.propuesto {
            let propuesto = self.crear_propuesta(&ventana.java);
            if propuesto != ventana.propuesto {
                self.servers
                    .text(Field::InstanceName)
                    .set(propuesto.clone());
                ventana.propuesto = propuesto;
            }
        }
    }

    /// Pide lo que la ventana necesita: las versiones de Minecraft del cargador elegido y las del
    /// cargador para la elegida.
    fn crear_pedir(&mut self, cx: &mut Context<Self>) {
        let Some(java) = self.majestic.crear.ventana.as_ref().map(|v| v.java.clone()) else {
            return;
        };
        if java.kind != NewKind::Modded {
            return;
        }
        let cargador = java.loader;
        if pedido(&self.majestic.crear.minecrafts, &cargador).is_none()
            && pedir(&mut self.majestic.crear.minecrafts, cargador)
        {
            cx.spawn(async move |this, cx| {
                let r = cx
                    .background_spawn(async move {
                        loaders::minecrafts(cargador, &backend::get_bytes).map(Arc::new)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    llego(&mut this.majestic.crear.minecrafts, &cargador, r);
                    // Ya se sabe qué versión se propone: su nombre también.
                    this.crear_elegir(|_| {});
                    cx.notify();
                });
            })
            .detach();
        }
        let Some(mc) = self.crear_minecraft(&java) else {
            return;
        };
        self.crear_pedir_cargador((cargador, mc), cx);
    }

    /// Pide las versiones de un cargador para una de Minecraft, si no se pidieron ya.
    pub(super) fn crear_pedir_cargador(
        &mut self,
        clave: (Cargador, String),
        cx: &mut Context<Self>,
    ) {
        if pedido(&self.majestic.crear.versiones, &clave).is_none()
            && pedir(&mut self.majestic.crear.versiones, clave.clone())
        {
            cx.spawn(async move |this, cx| {
                let de = clave.clone();
                let r = cx
                    .background_spawn(async move {
                        loaders::versions(de.0, &de.1, &backend::get_bytes).map(Arc::new)
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    llego(&mut this.majestic.crear.versiones, &clave, r);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub(super) fn majestic_crear_ya(&mut self, cx: &mut Context<Self>) {
        let Some(Ventana {
            java,
            version,
            propuesto,
        }) = self.majestic.crear.ventana.clone()
        else {
            return;
        };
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
                    this.majestic.crear.cerrar();
                    this.select_instance(&hecha);
                    if let Some(release) = falta {
                        this.install_for_instance(release);
                    }
                },
                cx,
            );
            return;
        }
        let Some(mc) = self.crear_minecraft(&java) else {
            return;
        };
        self.instancias_hacer(
            "Creando la instancia…",
            move || crate::new_instance::create_java(&java, &nombre, &mc),
            |this, hecha, cx| {
                this.majestic.crear.cerrar();
                this.select_instance(&hecha);
                if this.owner != Some(false) {
                    this.majestic_bajar_archivos(hecha.id.clone(), cx);
                }
            },
            cx,
        );
    }

    /// Las versiones de Majestic, para quedarse en una.
    fn crear_majestic(&self, version: &Option<String>, cx: &mut Context<Self>) -> Div {
        let mut filas = lista("crear-versiones").child(
            elegible(
                "crear-ultima".into(),
                version.is_none(),
                "La última".into(),
                "recomendada".into(),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.crear_elegir(|x| x.version = None);
                cx.notify();
            })),
        );
        let versiones = self.majestic_versiones();
        for (i, v) in versiones
            .iter()
            .filter(|v| versiones::es_majestic(&v.tag))
            .enumerate()
        {
            let tag = v.tag.clone();
            filas = filas.child(
                elegible(
                    ElementId::named_usize("crear-version", i),
                    version.as_ref() == Some(&v.tag),
                    versiones::nombre_entre(v, &versiones),
                    if v.instalada {
                        "descargada".into()
                    } else {
                        String::new()
                    },
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let tag = tag.clone();
                    this.crear_elegir(|x| x.version = Some(tag));
                    cx.notify();
                })),
            );
        }
        columna("Versión", filas)
    }

    /// Las versiones de Minecraft que se pueden elegir.
    fn crear_minecrafts(
        &self,
        java: &JavaChoice,
        busca: &str,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let filas = lista("crear-minecraft");
        let todas = match &self.instances.versions {
            VersionList::Ready(v) => v,
            VersionList::Failed(e) => {
                return aviso(filas, true, format!("No se pudo leer la lista: {}", super::avisos::en_espanol(e)))
            }
            _ => return aviso(filas, false, "Buscando versiones…".into()),
        };
        let admite = match java.kind {
            NewKind::Modded => match pedido(&self.majestic.crear.minecrafts, &java.loader) {
                Some(Pedido { dato: Some(a), .. }) => Some(a.clone()),
                Some(Pedido { error: Some(e), .. }) => {
                    return aviso(filas, true, format!("No se pudo leer la lista: {}", super::avisos::en_espanol(e)))
                }
                _ => return aviso(filas, false, "Buscando versiones…".into()),
            },
            _ => None,
        };
        let actual = self.crear_minecraft(java);
        let snapshots = java.snapshots;
        let mut filas = filas;
        for (i, mc) in todas
            .all
            .iter()
            .filter(|x| {
                (x.kind == Clase::Release || snapshots && x.kind == Clase::Snapshot)
                    && admite.as_ref().is_none_or(|a| a.contains(&x.id))
                    && x.id.to_lowercase().contains(busca)
            })
            .take(FILAS)
            .enumerate()
        {
            let id = mc.id.clone();
            filas = filas.child(
                elegible(
                    ElementId::named_usize("crear-mc", i),
                    actual.as_ref() == Some(&mc.id),
                    mc.id.clone(),
                    mc.released.get(..10).unwrap_or_default().to_string(),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let id = id.clone();
                    this.crear_elegir(|x| {
                        x.java.version = Some(id);
                        x.java.loader_version = None;
                    });
                    cx.notify();
                })),
            );
        }
        filas
    }

    /// Las versiones del cargador `clave`, si ya se leyeron.
    pub(super) fn crear_versiones_de(
        &self,
        clave: &(Cargador, String),
    ) -> Option<Arc<Vec<loaders::Listed>>> {
        pedido(&self.majestic.crear.versiones, clave)?.dato.clone()
    }

    /// Las versiones del cargador para el Minecraft elegido.
    fn crear_cargadores(&self, java: &JavaChoice, cx: &mut Context<Self>) -> Stateful<Div> {
        let filas = lista("crear-cargador-version");
        let Some(mc) = self.crear_minecraft(java) else {
            return aviso(filas, false, "Buscando versiones…".into());
        };
        let versiones = match pedido(&self.majestic.crear.versiones, &(java.loader, mc)) {
            Some(Pedido { dato: Some(v), .. }) => v.clone(),
            Some(Pedido { error: Some(e), .. }) => {
                return aviso(filas, true, format!("No se pudo leer la lista: {}", super::avisos::en_espanol(e)))
            }
            _ => return aviso(filas, false, "Buscando versiones…".into()),
        };
        // Sin elegir, la que se instala: la estable más nueva.
        let recomendada = loaders::pick(java.loader, &versiones, None).ok();
        let actual = java.loader_version.clone().or_else(|| recomendada.clone());
        let mut filas = filas;
        for (i, l) in versiones.iter().take(FILAS * 4).enumerate() {
            let version = l.version.clone();
            filas = filas.child(
                elegible(
                    ElementId::named_usize("crear-cargador-v", i),
                    actual.as_ref() == Some(&l.version),
                    l.version.clone(),
                    if recomendada.as_ref() == Some(&l.version) {
                        "recomendada".into()
                    } else if !l.stable && java.loader != Cargador::Forge {
                        "beta".into()
                    } else {
                        String::new()
                    },
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let version = version.clone();
                    this.crear_elegir(|x| x.java.loader_version = Some(version));
                    cx.notify();
                })),
            );
        }
        filas
    }

    /// La ventana de una instancia nueva, si está abierta.
    pub(super) fn majestic_crear(
        &mut self,
        ancho: f32,
        alto: f32,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        self.crear_pedir(cx);
        let Ventana { java, version, .. } = self.majestic.crear.ventana.clone()?;
        let ocupada = self.majestic.instancias.ocupada;
        let ancho = (ancho - 80.).min(780.);
        let mut caja = caja_encima(ancho)
            .h(px((alto - 60.).clamp(360., 680.)))
            .child(titular(26., c(TINTA)).flex_none().child("Nueva instancia"))
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(texto(13., FontWeight::SEMIBOLD, c(SUAVE)).child("Nombre"))
                    .child(self.majestic_campo(Field::InstanceName, "Nombre", ancho - 62., cx)),
            );

        let mut clases = pestanas().flex_none();
        for (i, (nombre, kind, loader)) in CLASES.into_iter().enumerate() {
            let on = java.kind == kind && (kind != NewKind::Modded || java.loader == loader);
            clases = clases.child(
                pestana(ElementId::named_usize("crear-clase", i), nombre, None, on).on_click(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.crear_elegir(|x| {
                            x.java.kind = kind;
                            x.java.loader = loader;
                            x.java.loader_version = None;
                        });
                        cx.notify();
                    }),
                ),
            );
        }
        caja = caja.child(clases);

        if java.kind == NewKind::Horizon {
            caja = caja.child(self.crear_majestic(&version, cx).flex_1().min_h_0());
        } else {
            let snapshots = java.snapshots;
            caja = caja.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(14.))
                    .child(self.majestic_campo(
                        Field::InstanceVersion,
                        "Buscar versión de Minecraft",
                        300.,
                        cx,
                    ))
                    .child(div().flex_1())
                    .child(texto(13.5, FontWeight::NORMAL, c(SUAVE)).child("Snapshots"))
                    .child(
                        interruptor("crear-snapshots", snapshots).on_click(cx.listener(
                            move |this, _: &ClickEvent, _, cx| {
                                this.crear_elegir(|x| x.java.snapshots = !snapshots);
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
            let mut columnas = div()
                .flex_1()
                .min_h_0()
                .flex()
                .gap(px(16.))
                .child(columna(
                    "Versión de Minecraft",
                    self.crear_minecrafts(&java, &busca, cx),
                ));
            if java.kind == NewKind::Modded {
                columnas = columnas.child(columna(
                    &format!("Versión de {}", java.loader.name()),
                    self.crear_cargadores(&java, cx),
                ));
            }
            caja = caja.child(columnas);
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
                                    this.majestic.crear.cerrar();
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
        // Hasta que se sepa qué versión sería, no hay nada que crear.
        let sabe = match java.kind {
            NewKind::Horizon => true,
            NewKind::Vanilla => self.crear_minecraft(&java).is_some(),
            NewKind::Modded => self.crear_minecraft(&java).is_some_and(|mc| {
                pedido(&self.majestic.crear.versiones, &(java.loader, mc))
                    .is_some_and(|p| p.dato.is_some())
            }),
        };
        let hacer =
            boton("crear-crear", Tono::Principal, Tam::Normal).child(ocupada.unwrap_or("Crear"));
        botones = botones
            .child(
                boton("crear-cancelar", Tono::Secundario, Tam::Normal)
                    .child("Cancelar")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic.crear.cerrar();
                        this.majestic.instancias.error = None;
                        cx.notify();
                    })),
            )
            .child(if ocupada.is_some() || !sabe {
                apagado(hacer)
            } else {
                hacer.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.majestic_crear_ya(cx);
                    cx.notify();
                }))
            });
        Some(ventana_encima("crear-instancia").child(caja.child(botones)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_launcher::minecraft_versions::Version;

    #[test]
    fn una_instancia_nueva_no_repite_nombre() {
        assert_eq!(nombre_libre("Forge 1.20.1", &["Majestic"]), "Forge 1.20.1");
        assert_eq!(
            nombre_libre("Majestic", &["majestic", "Majestic 2"]),
            "Majestic 3"
        );
    }

    #[test]
    fn sin_elegir_se_propone_la_mas_nueva_que_admite_el_cargador() {
        let v = |id: &str, kind| Version {
            id: id.into(),
            kind,
            url: String::new(),
            sha1: String::new(),
            released: String::new(),
        };
        let todas = Versions {
            latest_release: "26.4.1".into(),
            latest_snapshot: "26.5-snapshot-1".into(),
            all: vec![
                v("26.5-snapshot-1", Clase::Snapshot),
                v("26.4.1", Clase::Release),
                v("26.3", Clase::Release),
                v("1.20.1", Clase::Release),
            ],
        };
        let forge: HashSet<String> = ["26.3".to_string(), "1.20.1".into()].into();
        assert_eq!(elegida(None, &todas, None).as_deref(), Some("26.4.1"));
        assert_eq!(elegida(None, &todas, Some(&forge)).as_deref(), Some("26.3"));
        let vieja = "1.20.1".to_string();
        assert_eq!(
            elegida(Some(&vieja), &todas, Some(&forge)).as_deref(),
            Some("1.20.1")
        );
        // Una que el cargador elegido no tiene deja de estar elegida.
        let nueva = "26.4.1".to_string();
        assert_eq!(
            elegida(Some(&nueva), &todas, Some(&forge)).as_deref(),
            Some("26.3")
        );
    }
}

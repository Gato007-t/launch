//! El catálogo de Modrinth y de CurseForge para la instancia elegida: se busca, se filtra y se
//! instala aquí mismo, y solo sale lo que funciona en su versión de Minecraft y su cargador. En una
//! instancia de Majestic, los shaders y los paquetes de recursos; sus mods son los suyos
//! (`comunidad`). Lo que se instala va con lo que necesita, comprobado por su suma.
use super::*;
use horizon_launcher::browser::details::{self, Sort, Tag};
use horizon_launcher::browser::{
    self, curseforge, images, installed, java_instance, Kind, Project, SourceId, Version,
};
use servers_page::Field;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::Arc;

/// Resultados que se piden de una vez.
const TANDA: usize = 30;
/// Lo que se espera a que el jugador deje de escribir antes de buscar.
const ESPERA: Duration = Duration::from_millis(300);

/// Los shaders probados en Majestic, primero en la lista mientras no se busca otra cosa.
const PROBADOS: [&str; 12] = [
    "complementary-reimagined",
    "complementary-unbound",
    "photon-shader",
    "bsl-shaders",
    "super-duper-vanilla",
    "nostalgia-shader",
    "kappa-shader",
    "solas-shader",
    "bliss-shader",
    "rethinking-voxels",
    "makeup-ultra-fast-shaders",
    "sildurs-vibrant-shaders",
];

/// Sin elegir otro, los más descargados y, al buscar, los que más se parecen.
const ORDENES: [(Option<Sort>, &str); 4] = [
    (None, "Relevancia"),
    (Some(Sort::Downloads), "Más descargados"),
    (Some(Sort::Updated), "Actualizados"),
    (Some(Sort::Newest), "Nuevos"),
];

/// Lo que se está viendo: si cambia, se vuelve a buscar.
#[derive(Clone, PartialEq)]
struct Clave {
    home: PathBuf,
    /// La versión y el cargador; `None`, Majestic.
    destino: Option<java_instance::Target>,
    tipo: Kind,
    fuente: SourceId,
    texto: String,
    orden: usize,
    categoria: Option<String>,
}

/// Algo que instalar.
#[derive(Clone)]
struct Pendiente {
    home: PathBuf,
    destino: Option<java_instance::Target>,
    fuente: SourceId,
    proyecto: String,
    nombre: String,
    /// Una versión concreta; sin ella, la más nueva que funciona.
    version: Option<String>,
}

/// Lo que dijo la última instalación, y la página donde bajarlo a mano si no se pudo.
type Aviso = (Result<String, String>, Option<String>);

/// La lista de versiones abierta bajo un resultado.
struct Abierto {
    proyecto: String,
    versiones: Pedido<Vec<Version>>,
}

#[derive(Default)]
pub(crate) struct Explorar {
    /// Se ve lo instalado en vez del catálogo.
    pub instalados: bool,
    curseforge: bool,
    orden: usize,
    categoria: Option<String>,
    /// El menú abierto: el orden o las categorías.
    menu: Option<&'static str>,
    clave: Option<Clave>,
    resultados: Pedido<Vec<Project>>,
    /// Desde dónde sigue la búsqueda, si hay más.
    siguiente: Option<usize>,
    escrito: Option<(String, Instant)>,
    imagenes: HashMap<String, Option<Arc<gpui::Image>>>,
    categorias: Vec<((SourceId, Kind), Pedido<Vec<Tag>>)>,
    abierto: Option<Abierto>,
    cola: Vec<Pendiente>,
    instalando: Option<Pendiente>,
    pub aviso: Option<Aviso>,
    /// Lo que el launcher instaló en la carpeta, leído hace un momento.
    puestos: Option<(PathBuf, Instant, Vec<installed::Entry>)>,
    /// Las versiones nuevas de lo instalado, por proyecto.
    pub nuevas: Pedido<(PathBuf, HashMap<(SourceId, String), Version>)>,
}

/// Cuánto lleva la instalación en marcha, en milésimas.
static LLEVA: AtomicU32 = AtomicU32::new(0);

pub(super) fn lleva() -> u32 {
    LLEVA.load(Relaxed)
}

impl Explorar {
    /// Lo instalado cambió: se vuelve a leer en el próximo dibujo.
    pub fn olvidar_puestos(&mut self) {
        self.puestos = None;
    }

    /// Otra pestaña: sus categorías son otras, y lo que se dijo de la de antes ya no va aquí.
    pub fn cambiar_de_tipo(&mut self) {
        self.categoria = None;
        self.menu = None;
        self.aviso = None;
    }

    pub fn instalando_algo(&self) -> bool {
        self.instalando.is_some()
    }
}

/// Descargas en corto: «1,2 M», «340 mil», «87».
pub(super) fn descargas(n: u64) -> String {
    match n {
        1_000_000.. => format!("{:.1} M", n as f64 / 1e6).replace('.', ","),
        1_000.. => format!("{} mil", n / 1_000),
        _ => n.to_string(),
    }
}

/// El nombre de una categoría en español; las que no tienen, como las llama su página.
fn categoria(nombre: &str) -> String {
    let es = match nombre {
        "adventure" => "Aventura",
        "atmosphere" => "Atmósfera",
        "audio" => "Sonido",
        "blocks" => "Bloques",
        "bloom" => "Resplandor",
        "cartoon" => "Dibujos animados",
        "colored-lighting" => "Luz de colores",
        "combat" => "Combate",
        "core-shaders" => "Shaders del juego",
        "cursed" => "Raros",
        "decoration" => "Decoración",
        "economy" => "Economía",
        "entities" => "Criaturas y objetos",
        "environment" => "Entorno",
        "equipment" => "Equipo",
        "fantasy" => "Fantasía",
        "foliage" => "Vegetación",
        "fonts" => "Letras",
        "food" => "Comida",
        "game-mechanics" => "Mecánicas",
        "gui" => "Interfaz",
        "high" => "PC potente",
        "items" => "Objetos",
        "library" => "Bibliotecas",
        "locale" => "Idiomas",
        "low" => "PC flojo",
        "magic" => "Magia",
        "management" => "Organización",
        "medium" => "PC medio",
        "minigame" => "Minijuegos",
        "mobs" => "Mobs",
        "modded" => "Para mods",
        "models" => "Modelos",
        "optimization" => "Rendimiento",
        "path-tracing" => "Path tracing",
        "pbr" => "PBR",
        "potato" => "PC muy flojo",
        "realistic" => "Realistas",
        "reflections" => "Reflejos",
        "screenshot" => "Para capturas",
        "semi-realistic" => "Semirrealistas",
        "shadows" => "Sombras",
        "simplistic" => "Sencillos",
        "social" => "Social",
        "storage" => "Almacenamiento",
        "technology" => "Tecnología",
        "themed" => "Temáticos",
        "transportation" => "Transporte",
        "tweaks" => "Retoques",
        "utility" => "Utilidad",
        "vanilla-like" => "Estilo vanilla",
        "worldgen" => "Generación del mundo",
        otra => return details::category_label(otra),
    };
    es.into()
}

/// Busca `clave` desde el resultado `desde`.
fn buscar(clave: &Clave, desde: usize) -> Result<browser::SearchPage, String> {
    let fuente = browser::source(clave.fuente).ok_or(SIN_CLAVE)?;
    let filtros = details::Filters {
        categories: clave.categoria.clone().into_iter().collect(),
        sort: ORDENES[clave.orden].0,
        ..Default::default()
    };
    let mut consulta = match &clave.destino {
        Some(destino) => destino.search(&clave.texto, clave.tipo, &filtros),
        None => browser::Query {
            // Un shader o unos recursos de otra versión también se ven en Majestic.
            everything: true,
            filters: filtros,
            ..browser::Query::new(&clave.texto, clave.tipo)
        },
    };
    consulta.offset = desde;
    let probados = clave.destino.is_none()
        && clave.tipo == Kind::Shader
        && clave.texto.is_empty()
        && clave.categoria.is_none()
        && clave.orden == 0;
    // Con los probados delante, los de la primera tanda salen de una más larga.
    consulta.limit = if probados && desde == 0 { 90 } else { TANDA };
    let mut pagina = fuente.search_page(&consulta)?;
    if probados && desde == 0 {
        pagina.projects.sort_by_key(|p| probado(p).unwrap_or(PROBADOS.len()));
    }
    Ok(pagina)
}

/// El puesto de un shader entre los probados en Majestic.
fn probado(p: &Project) -> Option<usize> {
    (p.kind == Kind::Shader && p.source == SourceId::Modrinth)
        .then(|| PROBADOS.iter().position(|s| *s == p.slug))
        .flatten()
}

const SIN_CLAVE: &str = "Falta la clave de CurseForge.";

/// Instala `que` y lo que necesita. Dice cómo se llama y, si no se pudo, dónde está su página.
fn instalar(que: &Pendiente) -> Result<String, (String, Option<String>)> {
    let sin_pagina = |e: String| (e, None);
    let fuente = browser::source(que.fuente).ok_or_else(|| sin_pagina(SIN_CLAVE.into()))?;
    let proyecto = fuente.project(&que.proyecto).map_err(sin_pagina)?;
    let con_pagina = |e: String| (e, Some(proyecto.page.clone()).filter(|p| !p.is_empty()));
    let avance = |_: &str, p: f32| LLEVA.store((p.clamp(0., 1.) * 1000.) as u32, Relaxed);
    let fuente = fuente.as_ref();
    match (&que.destino, &que.version) {
        (Some(d), Some(v)) => {
            java_instance::install_version(fuente, d, &proyecto, v, &que.home, &avance)
        }
        (Some(d), None) => java_instance::install(fuente, d, &proyecto, &que.home, &avance),
        (None, _) => installed::install(fuente, &proyecto, true, &que.home, &avance),
    }
    .and_then(|puestos| {
        // El shader queda puesto: solo corre uno a la vez.
        let archivo = puestos
            .iter()
            .find(|e| e.project == proyecto.id)
            .and_then(|e| e.file.strip_prefix("shaderpacks/"));
        match (archivo, &que.destino) {
            (Some(archivo), None) => mods::activar_shader(&que.home, archivo),
            (Some(archivo), Some(_)) => {
                mods_instalados::elegir_shader_java(&que.home, Some(archivo)).map(drop)
            }
            (None, _) => Ok(()),
        }
    })
    .map_err(con_pagina)?;
    Ok(proyecto.title)
}

/// Las imágenes de `urls`, unas pocas a la vez, de la caché en disco o de su página.
fn bajar_imagenes(urls: &[String]) -> Vec<(String, Option<Arc<gpui::Image>>)> {
    let home = backend::data_dir();
    std::thread::scope(|hilos| {
        let v: Vec<_> = urls
            .iter()
            .map(|url| {
                let home = &home;
                hilos.spawn(move || {
                    let png = images::fetch(home, url, images::ICON)
                        .ok()
                        .and_then(|f| std::fs::read(f).ok());
                    let imagen =
                        png.map(|b| Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, b)));
                    (url.clone(), imagen)
                })
            })
            .collect();
        v.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}

/// El mod que pone los shaders en una instancia de Java, según su cargador.
fn mod_de_shaders(cargador: &str) -> (&'static str, &'static str) {
    match cargador {
        "forge" => ("oculus", "Oculus"),
        _ => ("iris", "Iris"),
    }
}

/// Si entre los mods de `archivos` hay uno que lee shaders.
fn lee_shaders(archivos: &[String]) -> bool {
    archivos.iter().any(|f| {
        let f = f.to_lowercase();
        ["iris", "oculus", "optifine"].iter().any(|m| f.contains(m))
    })
}

impl Launcher {
    fn explorar_clave(&self) -> Option<Clave> {
        let inst = self.selected_instance()?;
        let e = &self.majestic.explorar;
        Some(Clave {
            home: inst.home.clone(),
            destino: inst.java.as_ref().map(|j| j.target()),
            tipo: self.majestic_tipo().clase(),
            fuente: if e.curseforge {
                SourceId::CurseForge
            } else {
                SourceId::Modrinth
            },
            texto: self.servers.value(Field::ModsBuscar).trim().to_string(),
            orden: e.orden,
            categoria: e.categoria.clone(),
        })
    }

    /// Busca lo que toque: al momento si cambió un filtro, y cuando se deja de escribir si cambió
    /// el texto.
    fn explorar_pedir(&mut self, cx: &mut Context<Self>) {
        let Some(clave) = self.explorar_clave() else {
            return;
        };
        let e = &mut self.majestic.explorar;
        if e.clave.as_ref() == Some(&clave) {
            e.escrito = None;
            return;
        }
        let solo_texto = e.clave.as_ref().is_some_and(|c| {
            *c == Clave {
                texto: c.texto.clone(),
                ..clave.clone()
            }
        });
        if solo_texto {
            match &e.escrito {
                Some((t, cuando)) if *t == clave.texto => {
                    if cuando.elapsed() < ESPERA {
                        return;
                    }
                }
                _ => {
                    e.escrito = Some((clave.texto.clone(), Instant::now()));
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(ESPERA + Duration::from_millis(15))
                            .await;
                        let _ = this.update(cx, |_, cx| cx.notify());
                    })
                    .detach();
                    return;
                }
            }
        } else {
            // De otra cosa: lo de antes no vale ni mientras llega.
            e.resultados = Pedido::default();
        }
        e.escrito = None;
        e.siguiente = None;
        e.abierto = None;
        e.clave = Some(clave);
        self.explorar_buscar(0, cx);
    }

    fn explorar_buscar(&mut self, desde: usize, cx: &mut Context<Self>) {
        let e = &mut self.majestic.explorar;
        let Some(clave) = e.clave.clone() else {
            return;
        };
        e.resultados.cargando = true;
        e.resultados.error = None;
        cx.spawn(async move |this, cx| {
            let pedida = clave.clone();
            let r = cx
                .background_spawn(async move { buscar(&pedida, desde) })
                .await;
            let faltan = this
                .update(cx, |this, cx| {
                    let e = &mut this.majestic.explorar;
                    // Ya se busca otra cosa.
                    if e.clave.as_ref() != Some(&clave) {
                        return Vec::new();
                    }
                    e.resultados.cargando = false;
                    cx.notify();
                    let pagina = match r {
                        Ok(pagina) => pagina,
                        Err(error) => {
                            e.resultados.error = Some(avisos::en_espanol(&error));
                            return Vec::new();
                        }
                    };
                    e.siguiente = pagina.next_offset;
                    let lista = e.resultados.dato.get_or_insert_with(Vec::new);
                    if desde == 0 {
                        lista.clear();
                    }
                    for p in pagina.projects {
                        if !lista.iter().any(|q| q.id == p.id) {
                            lista.push(p);
                        }
                    }
                    lista
                        .iter()
                        .filter_map(|p| p.icon.clone())
                        .filter(|url| {
                            !e.imagenes.contains_key(url) && images::refuse(url).is_none()
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            for tanda in faltan.chunks(8) {
                let tanda = tanda.to_vec();
                let llegadas = cx
                    .background_spawn(async move { bajar_imagenes(&tanda) })
                    .await;
                let sigue = this.update(cx, |this, cx| {
                    this.majestic.explorar.imagenes.extend(llegadas);
                    cx.notify();
                });
                if sigue.is_err() {
                    return;
                }
            }
        })
        .detach();
    }

    /// Lo que el launcher instaló en la instancia elegida.
    pub(super) fn explorar_puestos(&mut self) -> Vec<installed::Entry> {
        let home = self.majestic_carpeta_juego();
        let e = &mut self.majestic.explorar;
        if let Some((de, cuando, v)) = &e.puestos {
            if *de == home && cuando.elapsed() < Duration::from_secs(2) {
                return v.clone();
            }
        }
        let v = installed::Installed::load(&home)
            .map(|i| i.entries)
            .unwrap_or_default();
        e.puestos = Some((home, Instant::now(), v.clone()));
        v
    }

    // --- Instalar ------------------------------------------------------------------------------

    /// Pone `proyecto` en la cola de instalar para la instancia elegida.
    pub(super) fn explorar_instalar(
        &mut self,
        fuente: SourceId,
        proyecto: String,
        nombre: String,
        version: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(inst) = self.selected_instance() else {
            return;
        };
        let que = Pendiente {
            home: inst.home.clone(),
            destino: inst.java.as_ref().map(|j| j.target()),
            fuente,
            proyecto,
            nombre,
            version,
        };
        let e = &mut self.majestic.explorar;
        let misma = |p: &Pendiente| p.proyecto == que.proyecto && p.home == que.home;
        if e.cola.iter().any(misma) || e.instalando.as_ref().is_some_and(misma) {
            return;
        }
        e.aviso = None;
        e.cola.push(que);
        self.explorar_siguiente(cx);
    }

    /// Si `proyecto` se está instalando en la instancia elegida, o espera su turno.
    pub(super) fn explorar_en_marcha(&self, proyecto: &str) -> bool {
        let home = self.majestic_carpeta_juego();
        let e = &self.majestic.explorar;
        e.instalando
            .iter()
            .chain(&e.cola)
            .any(|p| p.proyecto == proyecto && p.home == home)
    }

    fn explorar_siguiente(&mut self, cx: &mut Context<Self>) {
        let e = &mut self.majestic.explorar;
        if e.instalando.is_some() || e.cola.is_empty() {
            return;
        }
        let que = e.cola.remove(0);
        LLEVA.store(0, Relaxed);
        e.instalando = Some(que.clone());
        cx.spawn(async move |this, cx| {
            let pedido = que.clone();
            let r = cx
                .background_spawn(async move { instalar(&pedido) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let e = &mut this.majestic.explorar;
                e.instalando = None;
                e.olvidar_puestos();
                match r {
                    Ok(nombre) => {
                        if let Some((_, nuevas)) = &mut e.nuevas.dato {
                            nuevas.remove(&(que.fuente, que.proyecto.clone()));
                        }
                        // Un fallo de antes se queda a la vista.
                        if !matches!(e.aviso, Some((Err(_), _))) {
                            e.aviso = Some((Ok(format!("Instalado: {nombre}")), None));
                        }
                    }
                    Err((por_que, pagina)) => {
                        let por_que = avisos::en_espanol(&por_que);
                        e.aviso = Some((Err(format!("{}: {por_que}", que.nombre)), pagina));
                    }
                }
                this.majestic.paquetes.releer();
                this.instance_mods_changed();
                this.explorar_siguiente(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Enseña o esconde las versiones de `p` que funcionan en la instancia.
    fn explorar_versiones(&mut self, p: Project, cx: &mut Context<Self>) {
        let Some(destino) = self.explorar_clave().and_then(|c| c.destino) else {
            return;
        };
        let e = &mut self.majestic.explorar;
        if e.abierto.as_ref().is_some_and(|a| a.proyecto == p.id) {
            e.abierto = None;
            return;
        }
        e.abierto = Some(Abierto {
            proyecto: p.id.clone(),
            versiones: Pedido {
                cargando: true,
                ..Default::default()
            },
        });
        cx.spawn(async move |this, cx| {
            let id = p.id.clone();
            let r = cx
                .background_spawn(async move {
                    let fuente = browser::source(p.source).ok_or(SIN_CLAVE)?;
                    let v = fuente.versions_for(
                        &p,
                        &destino.minecraft,
                        &destino.loaders(p.kind),
                    )?;
                    Ok::<Vec<Version>, String>(
                        destino.usable(p.kind, &v).into_iter().cloned().collect(),
                    )
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(a) = &mut this.majestic.explorar.abierto {
                    if a.proyecto == id {
                        a.versiones.cargando = false;
                        match r {
                            Ok(v) => a.versiones.dato = Some(v),
                            Err(e) => a.versiones.error = Some(avisos::en_espanol(&e)),
                        }
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Mira si lo instalado en la instancia de Java elegida tiene versiones nuevas.
    pub(super) fn explorar_actualizaciones(&mut self, otra_vez: bool, cx: &mut Context<Self>) {
        let Some((home, destino)) = self
            .selected_instance()
            .and_then(|i| Some((i.home.clone(), i.java.as_ref()?.target())))
        else {
            return;
        };
        let n = &mut self.majestic.explorar.nuevas;
        let de_esta = n.dato.as_ref().is_some_and(|(h, _)| *h == home);
        if n.cargando || (de_esta && !otra_vez && !n.toca(Duration::from_secs(1800))) {
            return;
        }
        if !de_esta {
            n.dato = None;
        }
        n.cargando = true;
        n.error = None;
        let puestos = self.explorar_puestos();
        cx.spawn(async move |this, cx| {
            let de = home.clone();
            let r = cx
                .background_spawn(async move { versiones_nuevas(&destino, &de, &puestos) })
                .await;
            let _ = this.update(cx, |this, cx| {
                let n = &mut this.majestic.explorar.nuevas;
                n.cargando = false;
                n.cuando = Some(Instant::now());
                match r {
                    Ok(v) => n.dato = Some((home, v)),
                    Err(e) => {
                        n.dato = Some((home, HashMap::new()));
                        n.error = Some(e);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Guarda la clave de CurseForge escrita y busca ya en su catálogo.
    pub(crate) fn explorar_guardar_clave(&mut self) {
        let clave = self.servers.value(Field::CurseForgeKey).trim().to_string();
        self.settings.curseforge_key = Some(clave).filter(|c| !c.is_empty());
        curseforge::use_key(self.settings.curseforge_key.as_deref());
        self.save_settings();
        self.majestic.explorar.clave = None;
    }

    // --- La pantalla ---------------------------------------------------------------------------

    /// Un menú que se abre bajo su botón, por su lado derecho si está a la derecha de la página.
    pub(super) fn explorar_menu(
        &self,
        id: &'static str,
        actual: String,
        opciones: Vec<(String, bool)>,
        a_la_derecha: bool,
        elegir: fn(&mut Launcher, usize),
        cx: &mut Context<Self>,
    ) -> Div {
        let abierto = self.majestic.explorar.menu == Some(id);
        let boton_menu = boton(id, Tono::Secundario, Tam::Chico)
            .h(px(40.))
            .child(actual)
            .child(icono("abajo", 13., c(SUAVE)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let m = &mut this.majestic.explorar.menu;
                *m = if *m == Some(id) { None } else { Some(id) };
                cx.notify();
            }));
        let lista = abierto.then(|| {
            let mut lista = div()
                .id(SharedString::from(format!("{id}-lista")))
                .occlude()
                .absolute()
                .top(px(46.))
                .map(|d| if a_la_derecha { d.right_0() } else { d.left_0() })
                .min_w(px(220.))
                .max_w(px(380.))
                .max_h(px(if a_la_derecha { 320. } else { 264. }))
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .py(px(6.))
                .bg(c(PANEL))
                .border_1()
                .border_color(ca(0xffffff, 0.12))
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    this.majestic.explorar.menu = None;
                    cx.notify();
                }));
            for (i, (nombre, on)) in opciones.into_iter().enumerate() {
                lista = lista.child(
                    div()
                        .id(ElementId::named_usize(id, i))
                        .flex()
                        .flex_none()
                        .items_center()
                        .h(px(36.))
                        .px(px(16.))
                        .cursor_pointer()
                        .hover(|s| s.bg(ca(0xffffff, 0.08)))
                        .child(
                            texto(14., FontWeight::NORMAL, c(if on { VIOLETA } else { TINTA }))
                                .truncate()
                                .child(nombre),
                        )
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.majestic.explorar.menu = None;
                            elegir(this, i);
                            cx.notify();
                        })),
                );
            }
            gpui::deferred(lista).with_priority(1)
        });
        div()
            .relative()
            .flex_none()
            .child(boton_menu)
            .children(lista)
    }

    /// Las categorías de la fuente elegida para el tipo de la pestaña.
    fn explorar_categorias(&mut self, clave: &Clave, cx: &mut Context<Self>) -> Vec<Tag> {
        let de = (clave.fuente, clave.tipo);
        let e = &mut self.majestic.explorar;
        if pedido(&e.categorias, &de).is_none() && pedir(&mut e.categorias, de) {
            cx.spawn(async move |this, cx| {
                let r = cx
                    .background_spawn(async move {
                        let fuente = browser::source(de.0).ok_or(SIN_CLAVE)?;
                        fuente.tags(de.1).map(|t| {
                            // Las resoluciones de los paquetes no son categorías que se busquen.
                            let mut v: Vec<Tag> = t.categories;
                            v.retain(|t| t.header != "resolutions");
                            v.sort_by_key(|t| categoria(&t.name).to_lowercase());
                            v
                        })
                    })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    llego(&mut this.majestic.explorar.categorias, &de, r);
                    cx.notify();
                });
            })
            .detach();
        }
        pedido(&e.categorias, &de)
            .and_then(|p| p.dato.clone())
            .unwrap_or_default()
    }

    /// El catálogo: el buscador, los filtros y los resultados.
    pub(super) fn majestic_explorar(&mut self, cx: &mut Context<Self>) -> Div {
        let Some(clave) = self.explorar_clave() else {
            return div();
        };
        let sin_clave =
            clave.fuente == SourceId::CurseForge && browser::source(SourceId::CurseForge).is_none();
        if !sin_clave {
            self.explorar_pedir(cx);
        }
        let categorias = if sin_clave {
            Vec::new()
        } else {
            self.explorar_categorias(&clave, cx)
        };
        let mut fuentes = pestanas();
        for (i, nombre) in ["Modrinth", "CurseForge"].into_iter().enumerate() {
            fuentes = fuentes.child(
                pestana(
                    ElementId::named_usize("explorar-fuente", i),
                    nombre,
                    None,
                    (i == 1) == (clave.fuente == SourceId::CurseForge),
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let e = &mut this.majestic.explorar;
                    if e.curseforge != (i == 1) {
                        e.curseforge = i == 1;
                        // Cada página tiene sus categorías.
                        e.categoria = None;
                    }
                    cx.notify();
                })),
            );
        }
        let mut barra = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .child(self.majestic_campo(Field::ModsBuscar, "Buscar", 300., cx))
            .child(fuentes)
            .child(div().flex_1());
        if !categorias.is_empty() {
            let mut opciones = vec![("Todas".to_string(), clave.categoria.is_none())];
            opciones.extend(
                categorias
                    .iter()
                    .map(|t| (categoria(&t.name), clave.categoria.as_ref() == Some(&t.name))),
            );
            let actual = clave
                .categoria
                .as_deref()
                .map_or("Categorías".into(), categoria);
            barra = barra.child(self.explorar_menu(
                "explorar-categorias",
                actual,
                opciones,
                true,
                |this, i| {
                    let e = &mut this.majestic.explorar;
                    let de = e.clave.as_ref().map(|c| (c.fuente, c.tipo));
                    let nombres = de
                        .and_then(|de| pedido(&e.categorias, &de)?.dato.as_ref())
                        .map(|t| t.iter().map(|t| t.name.clone()).collect::<Vec<_>>())
                        .unwrap_or_default();
                    e.categoria = i.checked_sub(1).and_then(|i| nombres.get(i).cloned());
                },
                cx,
            ));
        }
        barra = barra.child(self.explorar_menu(
            "explorar-orden",
            ORDENES[clave.orden].1.into(),
            ORDENES
                .iter()
                .enumerate()
                .map(|(i, (_, n))| (n.to_string(), i == clave.orden))
                .collect(),
            true,
            |this, i| this.majestic.explorar.orden = i,
            cx,
        ));
        let mut pagina = div().flex().flex_col().gap(px(16.)).child(barra);
        if let Some(aviso) = self.explorar_aviso(cx) {
            pagina = pagina.child(aviso);
        }
        if sin_clave {
            return pagina.child(self.explorar_pedir_clave(cx));
        }
        if let Some(falta) = self.explorar_falta_iris(&clave, cx) {
            pagina = pagina.child(falta);
        }
        let puestos: HashMap<String, String> = self
            .explorar_puestos()
            .into_iter()
            .filter(|e| e.source == clave.fuente)
            .map(|e| (e.project, e.number))
            .collect();
        let e = &self.majestic.explorar;
        let cargando = e.resultados.cargando;
        let error = e.resultados.error.clone();
        let siguiente = e.siguiente;
        let lista = e.resultados.dato.clone();
        let nota = |que: String| {
            tarjeta()
                .p(px(26.))
                .child(texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(que))
        };
        let Some(lista) = lista.filter(|l| !l.is_empty()) else {
            return pagina.child(nota(match (error, cargando) {
                (Some(e), _) => e,
                (None, true) => "Buscando…".into(),
                (None, false) => "Nada con ese nombre.".into(),
            }));
        };
        let mut filas = tarjeta().flex().flex_col();
        for (i, p) in lista.into_iter().enumerate() {
            filas = filas.child(self.explorar_fila(i, p, &puestos, cx));
        }
        pagina = pagina.child(filas);
        let busca = clave.texto.to_lowercase();
        if clave.tipo == Kind::Shader && (busca.is_empty() || "seus sonic ether".contains(&busca)) {
            pagina = pagina.child(fila_seus());
        }
        if let Some(e) = error {
            pagina = pagina.child(texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO)).child(e));
        }
        if let Some(desde) = siguiente {
            let mas = boton("explorar-mas", Tono::Secundario, Tam::Normal).child(if cargando {
                "Buscando…"
            } else {
                "Ver más"
            });
            pagina = pagina.child(div().flex().justify_center().child(if cargando {
                apagado(mas)
            } else {
                mas.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.explorar_buscar(desde, cx);
                    cx.notify();
                }))
            }));
        }
        pagina
    }

    /// Lo que pasó con lo último que se instaló; con su página, si hay que bajarlo a mano.
    pub(super) fn explorar_aviso(&self, _cx: &mut Context<Self>) -> Option<Div> {
        let (r, pagina) = self.majestic.explorar.aviso.clone()?;
        let (color, que) = match r {
            Ok(t) => (VERDE_TEXTO, t),
            Err(t) => (ROJO_TEXTO, t),
        };
        Some(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(14.))
                .child(
                    texto(13.5, FontWeight::BOLD, c(color))
                        .min_w_0()
                        .line_height(px(19.))
                        .child(que),
                )
                .children(pagina.map(|url| {
                    boton("explorar-pagina", Tono::Secundario, Tam::Chico)
                        .child("Abrir su página")
                        .on_click(abrir(url))
                })),
        )
    }

    fn explorar_pedir_clave(&mut self, cx: &mut Context<Self>) -> Div {
        tarjeta()
            .p(px(26.))
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                texto(14.5, FontWeight::NORMAL, c(SUAVE))
                    .child("CurseForge pide una clave gratuita para usar su catálogo."),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(self.majestic_campo(Field::CurseForgeKey, "Clave", 420., cx))
                    .child(
                        boton("explorar-clave", Tono::Principal, Tam::Chico)
                            .h(px(40.))
                            .child("Guardar")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.explorar_guardar_clave();
                                cx.notify();
                            })),
                    )
                    .child(
                        boton("explorar-clave-web", Tono::Secundario, Tam::Chico)
                            .h(px(40.))
                            .child("Conseguir la clave")
                            .on_click(abrir("https://console.curseforge.com/".into())),
                    ),
            )
    }

    /// Los shaders de Java los pone un mod: si falta, se instala desde aquí.
    fn explorar_falta_iris(&mut self, clave: &Clave, cx: &mut Context<Self>) -> Option<Div> {
        let cargador = clave.destino.as_ref()?.loader.clone()?;
        if clave.tipo != Kind::Shader || self.instance_mods_count(cx).is_none() {
            return None;
        }
        let archivos: Vec<String> = self
            .instance_mods
            .list
            .iter()
            .map(|r| r.file.clone())
            .collect();
        if lee_shaders(&archivos) {
            return None;
        }
        let (slug, nombre) = mod_de_shaders(&cargador);
        let instalar = boton("explorar-iris", Tono::Principal, Tam::Chico);
        let instalando = self.majestic.explorar.instalando_algo();
        Some(
            tarjeta()
                .flex_none()
                .px(px(22.))
                .py(px(16.))
                .flex()
                .items_center()
                .gap(px(14.))
                .child(
                    texto(14., FontWeight::NORMAL, c(SUAVE))
                        .flex_1()
                        .child(format!("Para usar shaders falta {nombre}.")),
                )
                .child(if instalando {
                    apagado(instalar.child("Instalando…"))
                } else {
                    instalar
                        .child(format!("Instalar {nombre}"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.explorar_instalar(
                                SourceId::Modrinth,
                                slug.into(),
                                nombre.into(),
                                None,
                                cx,
                            );
                            cx.notify();
                        }))
                }),
        )
    }

    /// El botón de instalar un proyecto, según en qué está.
    fn explorar_boton(
        &self,
        id: ElementId,
        p: &Project,
        puesto: Option<&String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let e = &self.majestic.explorar;
        let home = e.clave.as_ref().map(|k| k.home.as_path());
        let es_este = |x: &Pendiente| x.proyecto == p.id && Some(x.home.as_path()) == home;
        if e.instalando.as_ref().is_some_and(es_este) {
            return apagado(
                boton(id, Tono::Principal, Tam::Chico)
                    .child(jugar::con_tanto("", Some(lleva() as f32 / 1000.)).trim().to_string()),
            );
        }
        if e.cola.iter().any(es_este) {
            return apagado(boton(id, Tono::Principal, Tam::Chico).child("En cola"));
        }
        if puesto.is_some() {
            return boton(id, Tono::Estado, Tam::Chico)
                .child(icono("check", 15., c(Tono::Estado.letra())))
                .child("Instalado");
        }
        let (fuente, proyecto, nombre) = (p.source, p.id.clone(), p.title.clone());
        boton(id, Tono::Principal, Tam::Chico)
            .child("Instalar")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.explorar_instalar(fuente, proyecto.clone(), nombre.clone(), None, cx);
                cx.notify();
            }))
    }

    fn explorar_fila(
        &self,
        i: usize,
        p: Project,
        puestos: &HashMap<String, String>,
        cx: &mut Context<Self>,
    ) -> Div {
        let e = &self.majestic.explorar;
        let de_java = e.clave.as_ref().is_some_and(|c| c.destino.is_some());
        let puesto = puestos.get(&p.id);
        let imagen = p
            .icon
            .as_ref()
            .and_then(|url| e.imagenes.get(url).cloned().flatten());
        let dibujo = cuadro(imagen, 52.);
        let versiones = de_java.then(|| {
            let proyecto = p.clone();
            boton(
                ElementId::named_usize("explorar-versiones", i),
                Tono::Secundario,
                Tam::Chico,
            )
            .child("Versiones")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.explorar_versiones(proyecto.clone(), cx);
                cx.notify();
            }))
        });
        let fila = div()
            .flex()
            .items_center()
            .gap(px(16.))
            .px(px(18.))
            .py(px(14.))
            .child(dibujo)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .child(
                                texto(15.5, FontWeight::EXTRA_BOLD, c(TINTA))
                                    .truncate()
                                    .child(p.title.clone()),
                            )
                            .child(
                                texto(12.5, FontWeight::NORMAL, c(TENUE))
                                    .flex_none()
                                    .child(format!(
                                        "{} · {} descargas",
                                        p.author,
                                        descargas(p.downloads)
                                    )),
                            )
                            .children(
                                (!de_java && probado(&p).is_some())
                                    .then(|| sello("Probado", VERDE_TEXTO)),
                            ),
                    )
                    .child(
                        texto(13., FontWeight::NORMAL, c(SUAVE))
                            .line_height(px(18.))
                            .line_clamp(2)
                            .child(p.summary.clone()),
                    ),
            )
            .children(versiones)
            .child(
                boton(
                    ElementId::named_usize("explorar-ver", i),
                    Tono::Secundario,
                    Tam::Chico,
                )
                .child("Ver")
                .on_click(abrir(p.page.clone())),
            )
            .child(self.explorar_boton(
                ElementId::named_usize("explorar-instalar", i),
                &p,
                puesto,
                cx,
            ));
        let mut todo = div()
            .flex()
            .flex_col()
            .when(i > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.06)))
            .child(fila);
        if let Some(a) = e.abierto.as_ref().filter(|a| a.proyecto == p.id) {
            todo = todo.child(self.explorar_lista_versiones(&p, a, puesto, cx));
        }
        todo
    }

    /// Las versiones de `p` para esta instancia, cada una con su botón.
    fn explorar_lista_versiones(
        &self,
        p: &Project,
        a: &Abierto,
        puesto: Option<&String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let mut lista = div()
            .id("explorar-lista-versiones")
            .max_h(px(260.))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .mx(px(18.))
            .mb(px(14.))
            .bg(ca(0x000000, 0.22));
        let nota = |t: String| {
            div()
                .p(px(14.))
                .child(texto(13.5, FontWeight::NORMAL, c(SUAVE)).child(t))
        };
        let versiones = match (&a.versiones.dato, &a.versiones.error) {
            (Some(v), _) if !v.is_empty() => v,
            (_, Some(e)) => return lista.child(nota(e.clone())),
            (Some(_), _) => {
                return lista.child(nota("Su autor no deja bajarlo desde aquí.".into()))
            }
            _ => return lista.child(nota("Buscando…".into())),
        };
        for (i, v) in versiones.iter().take(60).enumerate() {
            let esta = puesto == Some(&v.number);
            let boton_version = boton(
                ElementId::named_usize("explorar-version", i),
                if esta { Tono::Estado } else { Tono::Secundario },
                Tam::Chico,
            );
            let (fuente, proyecto, nombre, id) =
                (p.source, p.id.clone(), p.title.clone(), v.id.clone());
            lista = lista.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(14.))
                    .px(px(14.))
                    .py(px(7.))
                    .child(
                        texto(13.5, FontWeight::SEMIBOLD, c(TINTA))
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(v.number.clone()),
                    )
                    .child(
                        texto(12.5, FontWeight::NORMAL, c(TENUE))
                            .child(v.published.get(..10).unwrap_or_default().to_string()),
                    )
                    .child(if esta {
                        boton_version.child("Instalada")
                    } else {
                        boton_version
                            .child("Instalar")
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.explorar_instalar(
                                    fuente,
                                    proyecto.clone(),
                                    nombre.clone(),
                                    Some(id.clone()),
                                    cx,
                                );
                                cx.notify();
                            }))
                    }),
            );
        }
        lista
    }
}

/// SEUS no está en Modrinth y su licencia no deja repartirlo: se baja de la web de su autor.
fn fila_seus() -> Div {
    tarjeta()
        .flex_none()
        .px(px(18.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(16.))
        .child(cuadro(None, 52.))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    texto(15.5, FontWeight::EXTRA_BOLD, c(TINTA)).child("SEUS Renewed y SEUS PTGI"),
                )
                .child(
                    texto(13., FontWeight::NORMAL, c(SUAVE))
                        .child("Solo en la web de Sonic Ether. Bájalo y añádelo en Instalados."),
                ),
        )
        .child(
            boton("explorar-seus", Tono::Secundario, Tam::Chico)
                .child("Abrir su web")
                .on_click(abrir("https://www.sonicether.com/seus/".into())),
        )
}

/// El cuadro con la imagen de un mod o un paquete.
pub(super) fn cuadro(imagen: Option<Arc<gpui::Image>>, lado: f32) -> Div {
    div()
        .flex_none()
        .size(px(lado))
        .rounded(px(4.))
        .overflow_hidden()
        .bg(ca(0xffffff, 0.06))
        .flex()
        .items_center()
        .justify_center()
        .child(match imagen {
            Some(img) => gpui::img(img).size_full().into_any_element(),
            None => icono("paquete", lado * 0.45, c(TENUE)).into_any_element(),
        })
}

/// Las versiones nuevas de lo que hay en `home`, preguntando unas pocas a la vez.
fn versiones_nuevas(
    destino: &java_instance::Target,
    home: &Path,
    puestos: &[installed::Entry],
) -> Result<HashMap<(SourceId, String), Version>, String> {
    let fuentes: HashSet<SourceId> = puestos.iter().map(|e| e.source).collect();
    let fuentes: HashMap<SourceId, Box<dyn browser::Source>> = fuentes
        .into_iter()
        .filter_map(|id| Some((id, browser::source(id)?)))
        .collect();
    let siguiente = std::sync::atomic::AtomicUsize::new(0);
    let salida = std::sync::Mutex::new((HashMap::new(), None));
    std::thread::scope(|hilos| {
        for _ in 0..puestos.len().min(6) {
            hilos.spawn(|| {
                while let Some(e) = puestos.get(siguiente.fetch_add(1, Relaxed)) {
                    let Some(fuente) = fuentes.get(&e.source) else {
                        continue;
                    };
                    let r = java_instance::update_for(fuente.as_ref(), destino, home, e);
                    let mut salida = salida.lock().unwrap_or_else(|e| e.into_inner());
                    match r {
                        Ok(Some(v)) => {
                            salida.0.insert((e.source, e.project.clone()), v);
                        }
                        Ok(None) => {}
                        Err(por_que) => salida.1 = Some(por_que),
                    }
                }
            });
        }
    });
    let (nuevas, fallo) = salida.into_inner().unwrap_or_else(|e| e.into_inner());
    match fallo {
        // Una que falla no esconde las demás.
        Some(e) if nuevas.is_empty() => Err(e),
        _ => Ok(nuevas),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_descargas_se_leen_en_corto() {
        assert_eq!(descargas(87), "87");
        assert_eq!(descargas(340_200), "340 mil");
        assert_eq!(descargas(1_240_000), "1,2 M");
    }

    #[test]
    fn se_sabe_si_hay_un_mod_que_lee_shaders() {
        let v = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(!lee_shaders(&v(&["mods/jei-1.20.1.jar"])));
        assert!(lee_shaders(&v(&["mods/oculus-mc1.20.1-1.8.0.jar"])));
        assert!(lee_shaders(&v(&["mods/OptiFine_1.8.9_HD_U_M5.jar"])));
        assert_eq!(mod_de_shaders("forge").0, "oculus");
        assert_eq!(mod_de_shaders("fabric").0, "iris");
    }

    /// Todo el camino con Modrinth de verdad (red): buscar para una instancia, instalar con lo que
    /// necesita, una versión anterior y volver a la nueva, y el shader puesto.
    #[test]
    #[ignore]
    fn se_busca_y_se_instala_de_verdad() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("forge");
        let destino = java_instance::Target {
            minecraft: "1.20.1".into(),
            loader: Some("forge".into()),
        };
        let clave = |texto: &str, tipo| Clave {
            home: home.clone(),
            destino: Some(destino.clone()),
            tipo,
            fuente: SourceId::Modrinth,
            texto: texto.into(),
            orden: 0,
            categoria: None,
        };
        let primera = buscar(&clave("", Kind::Mod), 0).unwrap();
        assert_eq!(primera.projects.len(), TANDA);
        let segunda = buscar(&clave("", Kind::Mod), primera.next_offset.unwrap()).unwrap();
        assert!(!primera.projects.iter().any(|p| p.id == segunda.projects[0].id));
        let hay = buscar(&clave("applied energistics", Kind::Mod), 0).unwrap();
        let ae2 = hay.projects.iter().find(|p| p.slug == "ae2").unwrap();
        let que = Pendiente {
            home: home.clone(),
            destino: Some(destino.clone()),
            fuente: SourceId::Modrinth,
            proyecto: ae2.id.clone(),
            nombre: ae2.title.clone(),
            version: None,
        };
        assert_eq!(instalar(&que), Ok(ae2.title.clone()));
        let puestos = || installed::Installed::load(&home).unwrap().entries;
        let nueva = puestos();
        // Con lo que necesita (GuideME).
        assert!(nueva.len() >= 2, "{nueva:?}");
        for e in &nueva {
            assert!(e.file.starts_with("mods/") && home.join(&e.file).is_file());
        }
        assert!(versiones_nuevas(&destino, &home, &nueva).unwrap().is_empty());
        let versiones = browser::source(SourceId::Modrinth)
            .unwrap()
            .versions_for(ae2, "1.20.1", &destino.loaders(Kind::Mod))
            .unwrap();
        let vieja = destino.usable(Kind::Mod, &versiones)[3].clone();
        let anterior = Pendiente {
            version: Some(vieja.id.clone()),
            ..que.clone()
        };
        instalar(&anterior).unwrap();
        let de_ae2 = || {
            let v: Vec<_> = puestos().into_iter().filter(|e| e.project == ae2.id).collect();
            assert_eq!(v.len(), 1);
            v[0].clone()
        };
        assert_eq!(de_ae2().version, vieja.id);
        assert!(versiones_nuevas(&destino, &home, &puestos())
            .unwrap()
            .contains_key(&(SourceId::Modrinth, ae2.id.clone())));
        instalar(&que).unwrap();
        let jars = std::fs::read_dir(home.join("mods")).unwrap().count();
        assert_eq!(jars, puestos().len(), "la versión vieja se fue");

        // El mod que lee shaders, y un shader que queda puesto.
        let (oculus, _) = mod_de_shaders("forge");
        for proyecto in [oculus, "complementary-reimagined"] {
            instalar(&Pendiente {
                proyecto: proyecto.into(),
                ..que.clone()
            })
            .unwrap();
        }
        let shader = std::fs::read_dir(home.join("shaderpacks")).unwrap().next();
        let shader = shader.unwrap().unwrap().file_name().into_string().unwrap();
        let ajustes = std::fs::read_to_string(home.join("config/oculus.properties")).unwrap();
        assert!(ajustes.contains(&format!("shaderPack={shader}\n")), "{ajustes}");

        // En Majestic: los probados primero, y el elegido queda puesto en el juego.
        let majestic = dir.path().join("majestic");
        let mejores = buscar(
            &Clave {
                home: majestic.clone(),
                destino: None,
                ..clave("", Kind::Shader)
            },
            0,
        )
        .unwrap();
        assert_eq!(mejores.projects[0].slug, PROBADOS[0]);
        instalar(&Pendiente {
            home: majestic.clone(),
            destino: None,
            proyecto: PROBADOS[2].into(),
            ..que.clone()
        })
        .unwrap();
        let graficos = std::fs::read_to_string(majestic.join("horizon-graphics.txt")).unwrap();
        assert!(graficos.contains("pickedShaderPack:"), "{graficos}");
        for tipo in [Kind::Mod, Kind::Shader, Kind::ResourcePack] {
            let t = browser::source(SourceId::Modrinth).unwrap().tags(tipo).unwrap();
            let nombres: Vec<String> = t.categories.iter().map(|t| categoria(&t.name)).collect();
            eprintln!("{tipo:?}: {}", nombres.join(", "));
        }
    }
}

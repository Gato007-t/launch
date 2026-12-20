//! El catálogo de la comunidad en «Mods de Majestic»: los mods que publican sus autores en el
//! registro de mods de la comunidad de Horizon (el proyecto original), revisados allí. El launcher
//! lo lee de la lista firmada de Horizon (`browser::horizon`, comprobada con sus claves) y lo vuelve
//! a mirar cada diez minutos ([`CADA`]): un mod que alguien sube aparece solo, sin actualizar el
//! launcher.
//!
//! «Instalar» es el instalador del launcher (`browser::installed::install`): la versión para este
//! juego, su SHA-256 comprobado contra el índice y, si el autor firma, su firma; luego queda en
//! `horizon-mods/` y encendido en `horizon-mods.txt` de la instalación elegida.
//!
//! Los nativos (código Rust que se compila con el juego) se instalan igual, tras el permiso de los
//! mods nativos la primera vez (`nativos.rs`), y se compilan al pulsar JUGAR con el SDK que Majestic
//! Edition publica con cada versión. Los que funcionan con la versión de la instalación elegida
//! llevan «Funciona» y cuentan en «Funcionan ya»; los que no, lo dicen y no se instalan
//! (`encaje.rs`).
use super::encaje::{self, Encajado};
use super::*;
use horizon_launcher::browser::{self, horizon, installed, Source};
use std::sync::Arc;

/// Cada cuánto se vuelve a leer el catálogo mientras la pestaña está abierta.
pub(super) const CADA: Duration = Duration::from_secs(10 * 60);
/// Cuántos días un mod se marca como «Nuevo» desde su última versión.
const DIAS_NUEVO: i64 = 14;

/// Un mod del catálogo, como se pinta.
#[derive(Clone)]
pub(crate) struct Comunidad {
    pub id: String,
    pub titulo: String,
    pub autor: String,
    pub resumen: String,
    pub descargas: u64,
    pub pagina: String,
    pub icono_url: Option<String>,
    pub icono: Option<Arc<gpui::Image>>,
    /// Código Rust que se compila con el juego (con el SDK de su versión).
    pub nativo: bool,
    /// El SHA-256 del paquete que instalaría el launcher ahora (vacío si no hay ninguno).
    pub sha256: String,
    /// Si un nativo funciona con la versión de la instalación elegida (`None`: no se sabe).
    pub encaje: Option<Encajado>,
    /// Del propio proyecto Horizon (autor Horizon y código en su organización).
    pub oficial: bool,
    /// El día de su última versión, `AAAA-MM-DD`.
    pub publicado: String,
}

impl Comunidad {
    /// Si su última versión salió hace [`DIAS_NUEVO`] días o menos (respecto a `hoy`).
    pub fn nuevo(&self, hoy: chrono::NaiveDate) -> bool {
        chrono::NaiveDate::parse_from_str(&self.publicado, "%Y-%m-%d")
            .is_ok_and(|dia| (hoy - dia).num_days() <= DIAS_NUEVO)
    }
}

/// Los filtros del catálogo.
pub(crate) const FILTROS: [&str; 4] = ["Funcionan ya", "Oficiales", "Nuevos", "Nativos"];

/// Si `m` entra en el filtro `filtro` ([`FILTROS`]): «Funcionan ya» son los que no se compilan y
/// los nativos que funcionan con la versión del jugador.
fn entra(m: &Comunidad, filtro: usize, hoy: chrono::NaiveDate) -> bool {
    match filtro {
        1 => m.oficial,
        2 => m.nuevo(hoy),
        3 => m.nativo,
        _ => !m.nativo || m.encaje == Some(Encajado::Funciona),
    }
}

/// Lo que dice la lista de encaje de cada nativo de `mods`.
fn aplicar(mods: &mut [Comunidad], lista: Option<&encaje::Lista>) {
    for m in mods.iter_mut().filter(|m| m.nativo) {
        m.encaje = lista.and_then(|l| l.de(&m.id, &m.sha256));
    }
}

/// En «Nativos», primero los que funcionan, luego los que no se sabe y al final los que no van
/// (sin mover el orden de cada grupo).
fn primero_los_que_funcionan(mods: &mut [Comunidad]) {
    mods.sort_by_key(|m| match m.encaje {
        Some(Encajado::Funciona) => 0,
        None => 1,
        Some(Encajado::NoAun(_)) => 2,
    });
}

/// Lee el catálogo: los mods del registro para la versión del juego, de más a menos descargados.
/// Las imágenes se piden después ([`iconos`]).
pub(crate) fn leer() -> Result<Vec<Comunidad>, String> {
    let consulta = browser::Query {
        limit: 1000,
        ..browser::Query::new("", browser::Kind::Mod)
    };
    let pagina = horizon::Registry.search_page(&consulta)?;
    let indice = horizon::known_index();
    let mut mods: Vec<Comunidad> = pagina
        .projects
        .into_iter()
        .filter(|p| p.blocked.is_none())
        .map(|p| {
            let proyecto = indice.as_ref().and_then(|i| i.project(&p.id));
            let publicado = proyecto
                .and_then(|q| q.versions.first())
                .map(|v| v.published.clone())
                .unwrap_or_default();
            // La versión que instalaría el launcher (la más nueva para este juego que se puede).
            let sha256 = indice
                .as_ref()
                .zip(proyecto)
                .and_then(|(i, q)| i.installable(q, browser::GAME))
                .map(|v| v.file.sha256.clone())
                .unwrap_or_default();
            Comunidad {
                nativo: horizon::is_native_mod(&p.id),
                sha256,
                encaje: None,
                oficial: horizon::is_official(&p.id),
                id: p.id,
                titulo: p.title,
                autor: p.author,
                resumen: p.summary,
                descargas: p.downloads,
                pagina: p.page,
                icono_url: p.icon,
                icono: None,
                publicado,
            }
        })
        .collect();
    ordenar(&mut mods);
    Ok(mods)
}

/// Los oficiales primero; luego, de más a menos descargados y, a igualdad, por nombre.
fn ordenar(mods: &mut [Comunidad]) {
    mods.sort_by(|a, b| {
        b.oficial
            .cmp(&a.oficial)
            .then(b.descargas.cmp(&a.descargas))
            .then_with(|| a.titulo.to_lowercase().cmp(&b.titulo.to_lowercase()))
    });
}

/// Los iconos de `mods`, con la caché de imágenes del navegador de mods (`browser::images`): solo
/// de los servidores que admite (la página de iconos del registro de la comunidad, Modrinth...),
/// guardados en disco y preguntados otra vez a la semana. Unos pocos a la vez.
pub(crate) fn iconos(mods: &[Comunidad]) -> Vec<(String, Arc<gpui::Image>)> {
    const A_LA_VEZ: usize = 6;
    let home = backend::data_dir();
    let pedidos: Vec<(&str, &str)> = mods
        .iter()
        .filter_map(|m| Some((m.id.as_str(), m.icono_url.as_deref()?)))
        .filter(|(_, url)| browser::images::refuse(url).is_none())
        .collect();
    let tanda = pedidos.len().div_ceil(A_LA_VEZ).max(1);
    std::thread::scope(|hilos| {
        let tandas: Vec<_> = pedidos
            .chunks(tanda)
            .map(|parte| {
                let home = &home;
                hilos.spawn(move || {
                    parte
                        .iter()
                        .filter_map(|(id, url)| {
                            let png = browser::images::fetch(home, url, browser::images::ICON)
                                .ok()
                                .and_then(|f| std::fs::read(f).ok())?;
                            let img = gpui::Image::from_bytes(gpui::ImageFormat::Png, png);
                            Some((id.to_string(), Arc::new(img)))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        tandas
            .into_iter()
            .flat_map(|t| t.join().unwrap_or_default())
            .collect()
    })
}

/// Las ids de la comunidad que ya están en la carpeta `home`.
fn instalados_en(home: &std::path::Path) -> std::collections::HashSet<String> {
    installed::Installed::load(home)
        .map(|i| i.entries)
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.source == browser::SourceId::Horizon)
        .map(|e| e.project)
        .collect()
}

impl Launcher {
    /// Pide el catálogo si toca (nunca pedido, o hace más de [`CADA`]), y deja un aviso para
    /// mirarlo otra vez dentro de [`CADA`] aunque nadie toque la ventana.
    pub(super) fn majestic_pedir_comunidad(&mut self, cx: &mut Context<Self>) {
        if !self.majestic.comunidad.toca(CADA) {
            return;
        }
        self.majestic.comunidad.cargando = true;
        let instancia = self.selected_instance().cloned();
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_spawn(async move {
                    let mut mods = leer()?;
                    // La lista de la versión que juega la instalación elegida; sin ella, el
                    // catálogo queda como siempre.
                    let revision = instancia
                        .as_ref()
                        .and_then(horizon_launcher::native_fit::plays)
                        .map(|p| p.revision);
                    let lista = encaje::leer(revision.as_deref()).ok().flatten();
                    aplicar(&mut mods, lista.as_ref());
                    Ok::<_, String>(mods)
                })
                .await;
            let para_iconos = r.as_ref().ok().cloned();
            let _ = this.update(cx, |this, cx| {
                let p = &mut this.majestic.comunidad;
                p.cargando = false;
                p.cuando = Some(Instant::now());
                match r {
                    Ok(mut nuevos) => {
                        // Las imágenes que ya había se quedan mientras llegan las nuevas.
                        if let Some(antes) = &p.dato {
                            for m in &mut nuevos {
                                m.icono = antes
                                    .iter()
                                    .find(|a| a.id == m.id && a.icono_url == m.icono_url)
                                    .and_then(|a| a.icono.clone());
                            }
                        }
                        p.dato = Some(nuevos);
                        p.error = None;
                    }
                    Err(e) => p.error = Some(e),
                }
                cx.notify();
            });
            if let Some(mods) = para_iconos {
                let llegadas = cx.background_spawn(async move { iconos(&mods) }).await;
                let _ = this.update(cx, |this, cx| {
                    if let Some(lista) = &mut this.majestic.comunidad.dato {
                        for (id, img) in llegadas {
                            if let Some(m) = lista.iter_mut().find(|m| m.id == id) {
                                m.icono = Some(img);
                            }
                        }
                    }
                    cx.notify();
                });
            }
            // Dentro de diez minutos, otra vez (si la pestaña sigue abierta, se vuelve a pedir).
            cx.background_executor().timer(CADA).await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub(super) fn majestic_instalar_comunidad(&mut self, id: String, cx: &mut Context<Self>) {
        if self.majestic.comunidad_instalando.is_some() {
            return;
        }
        let home = self.majestic_carpeta_juego();
        let nativo = horizon::is_native_mod(&id);
        self.majestic.comunidad_instalando = Some(id.clone());
        self.majestic.aviso_comunidad = None;
        cx.spawn(async move |this, cx| {
            let r = cx
                .background_spawn(async move {
                    let proyecto = horizon::Registry.project(&id)?;
                    installed::install(&horizon::Registry, &proyecto, false, &home, &|_, _| {})?;
                    Ok::<_, String>(proyecto.title)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.majestic.comunidad_instalando = None;
                this.majestic.aviso_comunidad = Some(match r {
                    Ok(nombre) if nativo => Ok(format!(
                        "Instalado: {nombre}. Es nativo: se compila con tu juego al pulsar JUGAR."
                    )),
                    Ok(nombre) => Ok(format!(
                        "Instalado: {nombre}. Ya está encendido: se carga al abrir el juego."
                    )),
                    Err(e) => Err(format!("No se pudo instalar: {e}")),
                });
                this.instance_mods_changed();
                cx.notify();
            });
        })
        .detach();
    }

    /// El catálogo de la comunidad, debajo de los mods instalados.
    pub(super) fn majestic_comunidad(&mut self, cx: &mut Context<Self>) -> Div {
        self.majestic_pedir_comunidad(cx);
        let hoy = chrono::Local::now().date_naive();
        let filtro = self.majestic.comunidad_filtro;
        let pedido = &self.majestic.comunidad;
        let lista = pedido.dato.clone();
        let error = pedido.error.clone();
        let cargando = pedido.cargando;
        let ya = instalados_en(&self.majestic_carpeta_juego());

        let mut carril = pestanas();
        for (i, nombre) in FILTROS.iter().enumerate() {
            let cuenta = lista
                .as_ref()
                .map(|l| l.iter().filter(|m| entra(m, i, hoy)).count().to_string());
            carril = carril.child(
                pestana(
                    ElementId::named_usize("comunidad-filtro", i),
                    nombre,
                    cuenta,
                    i == filtro,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.comunidad_filtro = i;
                    cx.notify();
                })),
            );
        }
        let cabeza = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(titulo("Catálogo de la comunidad"))
            .child(div().flex().items_center().gap(px(10.)).child(
                texto(12.5, FontWeight::NORMAL, c(TENUE)).child(if cargando {
                    "Buscando mods nuevos…".to_string()
                } else {
                    "Se actualiza solo cada 10 minutos".to_string()
                }),
            ));
        let mut seccion = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(cabeza)
            .child(
                texto(13.5, FontWeight::NORMAL, c(SUAVE))
                    .line_height(px(21.))
                    .child(
                        "Mods que publican sus autores en el registro de la comunidad, revisados \
                         antes de salir. Cada descarga se comprueba con su huella antes de \
                         instalarse.",
                    ),
            )
            .child(div().flex_shrink_0().flex().child(carril));
        if let Some(aviso) = self.majestic.aviso_comunidad.clone() {
            let (color, t) = match aviso {
                Ok(t) => (VERDE_TEXTO, t),
                Err(t) => (ROJO, t),
            };
            seccion = seccion.child(texto(13.5, FontWeight::BOLD, c(color)).child(t));
        }
        let Some(lista) = lista else {
            return seccion.child(plano().p(px(22.)).child(
                texto(14., FontWeight::NORMAL, c(TENUE)).child(match error {
                    Some(e) => format!("No se pudo leer el catálogo: {e}"),
                    None => "Leyendo el catálogo de la comunidad…".into(),
                }),
            ));
        };
        if filtro == 3 {
            seccion = seccion.child(
                texto(13., FontWeight::NORMAL, c(AMBAR))
                    .line_height(px(20.))
                    .child(nota_nativos(&lista)),
            );
        }
        let mut visibles: Vec<Comunidad> = lista
            .into_iter()
            .filter(|m| entra(m, filtro, hoy))
            .collect();
        if filtro == 3 {
            primero_los_que_funcionan(&mut visibles);
        }
        if visibles.is_empty() {
            return seccion.child(
                plano().p(px(22.)).child(
                    texto(14., FontWeight::NORMAL, c(TENUE))
                        .child("No hay mods en este filtro ahora mismo."),
                ),
            );
        }
        let mut filas = div().flex_shrink_0().flex().flex_col().gap(px(16.));
        for (n, fila) in visibles.chunks(3).enumerate() {
            let mut f = div().flex().gap(px(16.));
            for (j, m) in fila.iter().enumerate() {
                f = f.child(self.majestic_tarjeta_comunidad(n * 3 + j, m, &ya, hoy, cx));
            }
            // Huecos para que la última fila no estire sus tarjetas.
            for _ in fila.len()..3 {
                f = f.child(div().flex_1());
            }
            filas = filas.child(f);
        }
        seccion.child(filas)
    }

    fn majestic_tarjeta_comunidad(
        &self,
        i: usize,
        m: &Comunidad,
        ya: &std::collections::HashSet<String>,
        hoy: chrono::NaiveDate,
        cx: &mut Context<Self>,
    ) -> Div {
        let icono_mod = div()
            .flex_none()
            .size(px(46.))
            .rounded(px(12.))
            .overflow_hidden()
            .bg(degradado_suave(0.3))
            .border_1()
            .border_color(ca(0xffffff, 0.14))
            .flex()
            .items_center()
            .justify_center()
            .child(match m.icono.clone() {
                Some(img) => gpui::img(img).size_full().into_any_element(),
                None => icono("cubo", 20., c(LILA)).into_any_element(),
            });
        let mut sellos = div().flex().flex_wrap().gap(px(6.));
        if m.oficial {
            sellos = sellos.child(sello("Oficial", LILA));
        }
        if m.nuevo(hoy) {
            sellos = sellos.child(sello("Nuevo", VERDE_TEXTO));
        }
        if m.nativo {
            sellos = sellos.child(sello("Nativo", AMBAR));
        }
        match &m.encaje {
            Some(Encajado::Funciona) => sellos = sellos.child(sello("Funciona", VERDE_TEXTO)),
            Some(Encajado::NoAun(_)) => sellos = sellos.child(sello("No encaja", TENUE)),
            None => {}
        }
        // Un nativo que no va con tu versión dice por qué en vez de su resumen.
        let resumen = match &m.encaje {
            Some(Encajado::NoAun(motivo)) => (c(TENUE), motivo.to_string()),
            _ => (c(SUAVE), m.resumen.clone()),
        };
        let id_boton = ElementId::named_usize("comunidad-instalar", i);
        let boton_instalar = if ya.contains(&m.id) {
            boton(id_boton, Tono::Estado, Tam::Chico)
                .child(icono("check", 15., c(Tono::Estado.letra())))
                .child("Instalado")
        } else if matches!(m.encaje, Some(Encajado::NoAun(_))) {
            apagado(boton(id_boton, Tono::Secundario, Tam::Chico).child("Aún no funciona"))
        } else if self.majestic.comunidad_instalando.as_deref() == Some(m.id.as_str()) {
            apagado(boton(id_boton, Tono::Principal, Tam::Chico).child("Instalando…"))
        } else if self.majestic.comunidad_instalando.is_some() {
            apagado(boton(id_boton, Tono::Principal, Tam::Chico).child("Instalar"))
        } else {
            let id = m.id.clone();
            let nativo = m.nativo;
            boton(id_boton, Tono::Principal, Tam::Chico)
                .child("Instalar")
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if nativo {
                        this.majestic_instalar_nativo(id.clone(), cx);
                    } else {
                        this.majestic_instalar_comunidad(id.clone(), cx);
                    }
                    cx.notify();
                }))
        };
        let descargas = web::Paquete {
            titulo: String::new(),
            autor: String::new(),
            descargas: m.descargas,
            descripcion: String::new(),
            slug: String::new(),
            icono: None,
            captura: None,
            probado: false,
        }
        .descargas_texto();
        tarjeta()
            .flex_1()
            .min_w_0()
            .p(px(18.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(icono_mod)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .min_w_0()
                            .child(
                                texto(15.5, FontWeight::BOLD, c(TINTA))
                                    .truncate()
                                    .child(m.titulo.clone()),
                            )
                            .child(
                                texto(12., FontWeight::SEMIBOLD, c(TENUE))
                                    .truncate()
                                    .child(format!("de {} · {} descargas", m.autor, descargas)),
                            ),
                    ),
            )
            .child(sellos)
            .child(
                texto(13., FontWeight::NORMAL, resumen.0)
                    .line_height(px(19.))
                    .line_clamp(3)
                    .h(px(57.))
                    .child(resumen.1),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(boton_instalar)
                    .child(
                        boton(
                            ElementId::named_usize("comunidad-ver", i),
                            Tono::Secundario,
                            Tam::Chico,
                        )
                        .child("Ver")
                        .on_click(abrir(m.pagina.clone())),
                    ),
            )
    }
}

/// La nota de «Nativos»: cuántos funcionan con tu versión, si se sabe, y cómo se compilan.
fn nota_nativos(lista: &[Comunidad]) -> String {
    let nativos: Vec<&Comunidad> = lista.iter().filter(|m| m.nativo).collect();
    let funcionan = nativos
        .iter()
        .filter(|m| m.encaje == Some(Encajado::Funciona))
        .count();
    let sabidos = nativos.iter().filter(|m| m.encaje.is_some()).count();
    let compilan = "Se compilan con tu juego: la primera vez que pulsas JUGAR tras instalarlos \
                    tarda unos minutos. Con mods nativos el juego va sin DLSS por ahora.";
    if sabidos == 0 {
        return format!(
            "{compilan} Funcionan los hechos para tu versión y los que encajan con ella (usan \
             solo la API y nada de lo que usan cambió); en Mods ves cómo queda cada uno."
        );
    }
    format!(
        "{funcionan} de {} funcionan ya con tu versión (los de «Funciona», primero). Los demás se \
         hicieron para una versión anterior del juego o cambian su motor: funcionarán cuando su \
         autor los ponga al día. {compilan}",
        nativos.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(id: &str, oficial: bool, nativo: bool, descargas: u64, publicado: &str) -> Comunidad {
        Comunidad {
            id: id.into(),
            titulo: id.into(),
            autor: "a".into(),
            resumen: String::new(),
            descargas,
            pagina: String::new(),
            icono_url: None,
            icono: None,
            nativo,
            sha256: format!("sha-{id}"),
            encaje: None,
            oficial,
            publicado: publicado.into(),
        }
    }

    #[test]
    fn los_nativos_que_funcionan_cuentan_en_funcionan_ya_y_van_primero() {
        let hoy = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let mut l = vec![
            m("no", false, true, 90, ""),
            m("nose", false, true, 80, ""),
            m("si", false, true, 10, ""),
        ];
        l[0].encaje = Some(Encajado::NoAun("x"));
        l[2].encaje = Some(Encajado::Funciona);
        assert!(entra(&l[2], 0, hoy) && !entra(&l[0], 0, hoy) && !entra(&l[1], 0, hoy));
        primero_los_que_funcionan(&mut l);
        let ids: Vec<&str> = l.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["si", "nose", "no"]);
        assert!(nota_nativos(&l).starts_with("1 de 3 funcionan ya"));
        let sin_lista: Vec<Comunidad> = l
            .into_iter()
            .map(|m| Comunidad { encaje: None, ..m })
            .collect();
        assert!(nota_nativos(&sin_lista).contains("en Mods ves cómo queda cada uno"));
    }

    #[test]
    fn los_oficiales_van_primero_y_luego_los_mas_descargados() {
        let mut l = vec![
            m("b", false, false, 10, ""),
            m("a", false, false, 50, ""),
            m("z", true, false, 1, ""),
        ];
        ordenar(&mut l);
        let ids: Vec<&str> = l.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids, ["z", "a", "b"]);
    }

    #[test]
    fn los_filtros_separan_lo_que_funciona_de_los_nativos() {
        let hoy = chrono::NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let wasm = m("w", false, false, 0, "2026-12-10");
        let nativo = m("n", true, true, 0, "2026-10-01");
        assert!(entra(&wasm, 0, hoy) && !entra(&nativo, 0, hoy));
        assert!(entra(&nativo, 1, hoy) && !entra(&wasm, 1, hoy));
        assert!(entra(&wasm, 2, hoy) && !entra(&nativo, 2, hoy));
        assert!(entra(&nativo, 3, hoy) && !entra(&wasm, 3, hoy));
        assert!(!m("x", false, false, 0, "").nuevo(hoy));
    }
}

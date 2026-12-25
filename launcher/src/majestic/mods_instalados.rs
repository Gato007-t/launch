//! Lo que la instancia elegida tiene puesto: los mods de una instancia de Java (sus `.jar`, con su
//! interruptor, sus versiones nuevas y los que se añaden a mano) y los shaders y los paquetes de
//! recursos de cualquiera. Los `.hmod` de Majestic, en `mods_majestic`.
use super::*;
use crate::instance_mods::ModRow;
use horizon_launcher::browser::{installed, java_instance};
use horizon_launcher::packs::{self, Pack};
use mods::Tipo;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Los paquetes de una carpeta, cada uno con su imagen ya lista para pintar.
#[derive(Default)]
pub(crate) struct Paquetes {
    de: Option<(PathBuf, packs::Kind)>,
    lista: Pedido<Vec<(Pack, Option<Arc<gpui::Image>>)>>,
}

impl Paquetes {
    /// Se lee otra vez ya, sin borrar lo que se ve mientras tanto.
    pub fn releer(&mut self) {
        self.lista.cuando = None;
    }
}

/// Una fila de lo instalado.
struct Fila {
    nombre: String,
    detalle: String,
    nota: Option<String>,
    imagen: Option<Arc<gpui::Image>>,
    /// Encendido o apagado; `None`, no se enciende desde aquí.
    puesto: Option<bool>,
    /// Lo que el launcher instaló: su versión nueva, si la hay.
    nueva: Option<(installed::Entry, String, String)>,
}

fn clase(tipo: Tipo) -> packs::Kind {
    match tipo {
        Tipo::Shaders => packs::Kind::Shader,
        _ => packs::Kind::Resource,
    }
}

/// Los ajustes del mod que pone los shaders en una instancia de Java: el archivo donde guarda el
/// elegido, según el mod que tenga (Iris, Oculus u OptiFine).
fn ajustes_shader(home: &Path) -> Option<PathBuf> {
    let mods: Vec<String> = std::fs::read_dir(home.join("mods"))
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_lowercase())
        .filter(|n| n.ends_with(".jar"))
        .collect();
    [
        ("oculus", "config/oculus.properties"),
        ("iris", "config/iris.properties"),
        ("optifine", "optionsshaders.txt"),
    ]
    .into_iter()
    .find(|(m, _)| mods.iter().any(|n| n.contains(m)))
    .map(|(_, f)| home.join(f))
}

/// El shader puesto en una instancia de Java.
fn shader_java(home: &Path) -> Option<String> {
    let texto = std::fs::read_to_string(ajustes_shader(home)?).ok()?;
    let valor = |clave: &str| {
        texto
            .lines()
            .find_map(|l| l.strip_prefix(clave)?.strip_prefix('='))
            .map(str::trim)
    };
    if valor("enableShaders") == Some("false") {
        return None;
    }
    valor("shaderPack")
        .filter(|v| !v.is_empty() && *v != "OFF")
        .map(str::to_owned)
}

/// Deja puesto `shader` (o ninguno) en una instancia de Java. Falso si no tiene un mod que los lea.
pub(super) fn elegir_shader_java(home: &Path, shader: Option<&str>) -> Result<bool, String> {
    let Some(ruta) = ajustes_shader(home) else {
        return Ok(false);
    };
    let optifine = ruta.ends_with("optionsshaders.txt");
    let antes = std::fs::read_to_string(&ruta).unwrap_or_default();
    let nuestras = |l: &&str| {
        !l.starts_with("shaderPack=") && (optifine || !l.starts_with("enableShaders="))
    };
    let mut lineas: Vec<String> = antes.lines().filter(nuestras).map(str::to_owned).collect();
    match (shader, optifine) {
        (Some(s), _) => lineas.push(format!("shaderPack={s}")),
        (None, true) => lineas.push("shaderPack=OFF".into()),
        (None, false) => {
            // Iris recuerda cuál era aunque esté apagado.
            let era = antes.lines().find(|l| l.starts_with("shaderPack="));
            lineas.extend(era.map(str::to_owned));
        }
    }
    if !optifine {
        lineas.push(format!("enableShaders={}", shader.is_some()));
    }
    let carpeta = ruta.parent().unwrap_or(home);
    let temporal = ruta.with_extension("nuevo");
    std::fs::create_dir_all(carpeta)
        .and_then(|()| std::fs::write(&temporal, lineas.join("\n") + "\n"))
        .and_then(|()| std::fs::rename(&temporal, &ruta))
        .map_err(|e| format!("{}: {e}", ruta.display()))?;
    Ok(true)
}

/// Copia el mod `archivo` a la carpeta de mods de `home`; dice su nombre.
fn anadir_jar(home: &Path, archivo: &Path) -> Result<String, String> {
    let nombre = archivo
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let es_mod = nombre.to_lowercase().ends_with(".jar")
        && std::fs::File::open(archivo).is_ok_and(|f| zip::ZipArchive::new(f).is_ok());
    if !es_mod {
        return Err(format!("{nombre} no es un mod (.jar)."));
    }
    let carpeta = home.join("mods");
    let destino = carpeta.join(&nombre);
    if destino.exists() {
        return Err(format!("{nombre} ya está puesto."));
    }
    std::fs::create_dir_all(&carpeta)
        .and_then(|()| std::fs::copy(archivo, &destino))
        .map_err(|e| format!("No se pudo copiar {nombre}: {e}"))?;
    Ok(nombre)
}

impl Launcher {
    /// Cuántos hay de `tipo`, si ya se leyeron.
    pub(super) fn instalados_cuantos(
        &mut self,
        tipo: Tipo,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        if tipo == Tipo::Mods {
            return self.instance_mods_count(cx);
        }
        self.instalados_leer(tipo, cx);
        self.majestic
            .paquetes
            .lista
            .dato
            .as_ref()
            .map(std::vec::Vec::len)
    }

    /// Lee los paquetes de `tipo`, aparte, y otra vez cada pocos segundos por si alguien dejó uno
    /// en la carpeta.
    fn instalados_leer(&mut self, tipo: Tipo, cx: &mut Context<Self>) {
        let de = (self.majestic_carpeta_juego(), clase(tipo));
        let majestic = self.majestic_elegida();
        let p = &mut self.majestic.paquetes;
        if p.de.as_ref() != Some(&de) {
            *p = Paquetes {
                de: Some(de.clone()),
                ..Default::default()
            };
        }
        if !p.lista.toca(Duration::from_secs(4)) {
            return;
        }
        p.lista.cargando = true;
        cx.spawn(async move |this, cx| {
            let (home, kind) = de.clone();
            let lista = cx
                .background_spawn(async move {
                    let mut lista = packs::list(&home, kind);
                    if kind == packs::Kind::Shader && !majestic {
                        let puesto = shader_java(&home);
                        for p in &mut lista {
                            p.enabled = Some(&p.file) == puesto.as_ref();
                        }
                    }
                    lista
                        .into_iter()
                        .map(|mut p| {
                            let imagen = p.icon.take().map(|b| {
                                Arc::new(gpui::Image::from_bytes(gpui::ImageFormat::Png, b))
                            });
                            (p, imagen)
                        })
                        .collect::<Vec<_>>()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let p = &mut this.majestic.paquetes;
                if p.de.as_ref() == Some(&de) {
                    p.lista.cargando = false;
                    p.lista.cuando = Some(Instant::now());
                    p.lista.dato = Some(lista);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Lo instalado de `tipo` en la instancia elegida.
    pub(super) fn majestic_instalados(&mut self, tipo: Tipo, cx: &mut Context<Self>) -> Div {
        let leido = self.instalados_cuantos(tipo, cx).is_some();
        let java = !self.majestic_elegida();
        if java {
            self.explorar_actualizaciones(false, cx);
        }
        let carpeta = self
            .majestic_carpeta_juego()
            .join(tipo.carpeta(self.majestic_elegida()));
        let mirando = java && self.majestic.explorar.nuevas.cargando;
        let puestos = self.explorar_puestos();
        let nuevas = match &self.majestic.explorar.nuevas.dato {
            Some((_, n)) if java => n.clone(),
            _ => Default::default(),
        };
        // La versión nueva de lo que hay en `archivo`, si la hay.
        let nueva = |archivo: &str| {
            let e = puestos.iter().find(|e| e.file == archivo)?;
            let v = nuevas.get(&(e.source, e.project.clone()))?;
            Some((e.clone(), v.id.clone(), v.number.clone()))
        };
        let filas: Vec<Fila> = if tipo == Tipo::Mods {
            self.instance_mods
                .list
                .iter()
                .map(|r| Fila {
                    nombre: r.name.clone(),
                    detalle: r.version.clone(),
                    nota: if r.missing {
                        Some("No se encuentra su archivo.".into())
                    } else {
                        r.error.clone()
                    },
                    imagen: r.icon.clone(),
                    puesto: Some(r.on),
                    nueva: nueva(&r.file),
                })
                .collect()
        } else {
            let lista = self.majestic.paquetes.lista.dato.as_deref();
            lista
                .unwrap_or_default()
                .iter()
                .map(|(p, imagen)| Fila {
                    nombre: p.title.clone(),
                    detalle: if tipo == Tipo::Recursos {
                        p.description.lines().next().unwrap_or_default().into()
                    } else {
                        String::new()
                    },
                    nota: None,
                    imagen: imagen.clone(),
                    puesto: Some(p.enabled),
                    nueva: nueva(&format!("{}/{}", tipo.carpeta(false), p.file)),
                })
                .collect()
        };
        let por_actualizar: Vec<(installed::Entry, String)> = filas
            .iter()
            .filter_map(|f| f.nueva.clone())
            .map(|(e, id, _)| (e, id))
            .collect();
        let mut barra = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .child(
                boton("instalados-anadir", Tono::Principal, Tam::Chico)
                    .child(icono("mas", 15., c(Tono::Principal.letra())))
                    .child("Añadir archivo")
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.instalados_anadir(tipo, cx);
                        cx.notify();
                    })),
            )
            .child(
                boton("instalados-carpeta", Tono::Secundario, Tam::Chico)
                    .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                    .child("Abrir carpeta")
                    .on_click(move |_, _, cx| {
                        let _ = std::fs::create_dir_all(&carpeta);
                        cx.open_with_system(&carpeta);
                    }),
            )
            .child(div().flex_1());
        if mirando {
            barra = barra.child(
                texto(13., FontWeight::NORMAL, c(TENUE)).child("Buscando versiones nuevas…"),
            );
        } else if !por_actualizar.is_empty() {
            barra = barra.child(
                boton("instalados-actualizar", Tono::Principal, Tam::Chico)
                    .child(if por_actualizar.len() == 1 {
                        "Actualizar 1".to_string()
                    } else {
                        format!("Actualizar los {}", por_actualizar.len())
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        for (e, version) in &por_actualizar {
                            this.explorar_instalar(
                                e.source,
                                e.project.clone(),
                                e.title.clone(),
                                Some(version.clone()),
                                cx,
                            );
                        }
                        cx.notify();
                    })),
            );
        }
        let mut pagina = div().flex().flex_col().gap(px(16.)).child(barra);
        if let Some(aviso) = self.explorar_aviso(cx) {
            pagina = pagina.child(aviso);
        }
        if filas.is_empty() {
            return pagina.child(
                tarjeta()
                    .p(px(26.))
                    .child(
                        texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(if leido {
                            "Nada instalado todavía."
                        } else {
                            "Leyendo…"
                        }),
                    ),
            );
        }
        let mut lista = tarjeta().flex().flex_col();
        for (i, fila) in filas.into_iter().enumerate() {
            lista = lista.child(self.instalados_fila(tipo, i, fila, cx));
        }
        pagina.child(lista)
    }

    fn instalados_fila(&self, tipo: Tipo, i: usize, f: Fila, cx: &mut Context<Self>) -> Div {
        let actualizar = f.nueva.map(|(e, version, numero)| {
            let b = boton(
                ElementId::named_usize("instalado-actualizar", i),
                Tono::Principal,
                Tam::Chico,
            );
            if self.explorar_en_marcha(&e.project) {
                return apagado(b.child("Actualizando…"));
            }
            b.child(format!("Actualizar a {numero}"))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.explorar_instalar(
                        e.source,
                        e.project.clone(),
                        e.title.clone(),
                        Some(version.clone()),
                        cx,
                    );
                    cx.notify();
                }))
        });
        let alternar = f.puesto.map(|on| {
            interruptor(ElementId::named_usize("instalado-on", i), on).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.instalados_alternar(tipo, i, !on);
                    cx.notify();
                },
            ))
        });
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(18.))
            .py(px(12.))
            .when(i > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.06)))
            .child(explorar::cuadro(f.imagen, 40.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        texto(
                            15.,
                            FontWeight::EXTRA_BOLD,
                            c(if f.puesto == Some(false) { SUAVE } else { TINTA }),
                        )
                        .truncate()
                        .child(f.nombre),
                    )
                    .children((!f.detalle.is_empty()).then(|| {
                        texto(12.5, FontWeight::NORMAL, c(TENUE))
                            .truncate()
                            .child(f.detalle)
                    }))
                    .children(f.nota.map(|n| {
                        texto(12.5, FontWeight::BOLD, c(ROJO_TEXTO))
                            .truncate()
                            .child(n)
                    })),
            )
            .children(actualizar)
            .children(alternar)
            .child(
                boton(
                    ElementId::named_usize("instalado-quitar", i),
                    Tono::Secundario,
                    Tam::Chico,
                )
                .child(icono("papelera", 14., c(Tono::Secundario.letra())))
                .child("Quitar")
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.instalados_quitar(tipo, i);
                    cx.notify();
                })),
            )
    }

    /// El paquete `i` de la lista a la vista.
    fn instalados_paquete(&self, i: usize) -> Option<Pack> {
        let lista = self.majestic.paquetes.lista.dato.as_ref()?;
        lista.get(i).map(|(p, _)| p.clone())
    }

    fn instalados_cambio(&mut self, r: Result<(), String>) {
        self.majestic.explorar.aviso = r.err().map(|e| (Err(avisos::en_espanol(&e)), None));
        self.majestic.explorar.olvidar_puestos();
        self.majestic.paquetes.releer();
        self.instance_mods_changed();
    }

    fn instalados_alternar(&mut self, tipo: Tipo, i: usize, on: bool) {
        if tipo == Tipo::Mods {
            let Some(fila) = self.instance_mods.list.get(i).cloned() else {
                return;
            };
            self.switch_mod(&fila);
            let r = match self.mods.message.take() {
                Some(Err(e)) => Err(e),
                _ => Ok(()),
            };
            self.majestic.explorar.aviso = r.err().map(|e| (Err(avisos::en_espanol(&e)), None));
            return;
        }
        let Some(p) = self.instalados_paquete(i) else {
            return;
        };
        let home = self.majestic_carpeta_juego();
        let r = if tipo == Tipo::Shaders && !self.majestic_elegida() {
            elegir_shader_java(&home, on.then_some(p.file.as_str())).and_then(|puesto| {
                puesto
                    .then_some(())
                    .ok_or_else(|| "Falta un mod que lea shaders (Iris u Oculus).".into())
            })
        } else {
            packs::set_enabled(&home, &p, on)
        };
        if r.is_ok() {
            for (q, _) in self.majestic.paquetes.lista.dato.iter_mut().flatten() {
                if q.file == p.file {
                    q.enabled = on;
                } else if tipo == Tipo::Shaders {
                    q.enabled = false;
                }
            }
        }
        self.instalados_cambio(r);
    }

    fn instalados_quitar(&mut self, tipo: Tipo, i: usize) {
        let home = self.majestic_carpeta_juego();
        let java = !self.majestic_elegida();
        let quitar_puesto = |e: &installed::Entry| {
            if java {
                java_instance::remove(&home, &e.project).map(drop)
            } else {
                installed::remove(&home, &e.project).map(drop)
            }
        };
        let r = if tipo == Tipo::Mods {
            let Some(fila) = self.instance_mods.list.get(i).cloned() else {
                return;
            };
            match &fila.entry {
                Some(e) => quitar_puesto(e),
                None => quitar_jar(&home, &fila),
            }
        } else {
            let Some(p) = self.instalados_paquete(i) else {
                return;
            };
            let archivo = format!("{}/{}", tipo.carpeta(false), p.file);
            let puesto = self
                .explorar_puestos()
                .into_iter()
                .find(|e| e.file == archivo);
            if p.enabled && tipo == Tipo::Shaders && java {
                let _ = elegir_shader_java(&home, None);
            }
            match puesto {
                Some(e) => {
                    if p.enabled && !(tipo == Tipo::Shaders && java) {
                        let _ = packs::set_enabled(&home, &p, false);
                    }
                    quitar_puesto(&e)
                }
                None => packs::remove(&home, &p),
            }
        };
        self.instalados_cambio(r);
    }

    fn instalados_anadir(&mut self, tipo: Tipo, cx: &mut Context<Self>) {
        let home = self.majestic_carpeta_juego();
        let elegido = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Añadir".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(rutas))) = elegido.await else {
                return;
            };
            let resultados: Vec<Result<String, String>> = cx
                .background_spawn(async move {
                    rutas
                        .iter()
                        .map(|r| match tipo {
                            Tipo::Mods => anadir_jar(&home, r),
                            _ => packs::add(&home, r).map(|p| p.title),
                        })
                        .collect()
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let (bien, mal): (Vec<_>, Vec<_>) = resultados.into_iter().partition(Result::is_ok);
                let mal: Vec<String> = mal.into_iter().filter_map(Result::err).collect();
                let bien: Vec<String> = bien.into_iter().flatten().collect();
                this.instalados_cambio(Ok(()));
                this.majestic.explorar.aviso = Some(if mal.is_empty() {
                    (Ok(format!("Añadido: {}", bien.join(", "))), None)
                } else {
                    (Err(mal.join(" ")), None)
                });
                cx.notify();
            });
        })
        .detach();
    }
}

/// Un mod puesto a mano va a la papelera, encendido o apagado.
fn quitar_jar(home: &Path, fila: &ModRow) -> Result<(), String> {
    let archivo = home.join(&fila.file);
    let archivo = if fila.on {
        archivo
    } else {
        home.join(format!("{}.disabled", fila.file))
    };
    horizon_launcher::desktop_seams::to_trash(&archivo)
        .map_err(|e| format!("No se pudo quitar {}: {e}", fila.name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con_mod(jar: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("mods")).unwrap();
        std::fs::write(dir.path().join("mods").join(jar), b"").unwrap();
        dir
    }

    #[test]
    fn el_shader_de_java_se_elige_en_los_ajustes_de_su_mod() {
        let dir = con_mod("oculus-mc1.20.1-1.8.0.jar");
        let home = dir.path();
        assert_eq!(shader_java(home), None);
        assert_eq!(elegir_shader_java(home, Some("BSL.zip")), Ok(true));
        assert_eq!(shader_java(home).as_deref(), Some("BSL.zip"));
        let ruta = home.join("config/oculus.properties");
        std::fs::write(&ruta, "#Iris\nmaxShadowRenderDistance=32\nshaderPack=BSL.zip\nenableShaders=true\n").unwrap();
        elegir_shader_java(home, None).unwrap();
        assert_eq!(shader_java(home), None);
        assert_eq!(
            std::fs::read_to_string(&ruta).unwrap(),
            "#Iris\nmaxShadowRenderDistance=32\nshaderPack=BSL.zip\nenableShaders=false\n"
        );

        let dir = con_mod("OptiFine_1.8.9_HD_U_M5.jar");
        elegir_shader_java(dir.path(), Some("Sildurs.zip")).unwrap();
        assert_eq!(shader_java(dir.path()).as_deref(), Some("Sildurs.zip"));
        elegir_shader_java(dir.path(), None).unwrap();
        assert_eq!(shader_java(dir.path()), None);

        let dir = con_mod("jei.jar");
        assert_eq!(elegir_shader_java(dir.path(), Some("BSL.zip")), Ok(false));
    }

    #[test]
    fn solo_se_anade_un_jar_de_verdad() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("juego");
        let bueno = dir.path().join("jei.jar");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&bueno).unwrap());
        zip.start_file("a", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        assert_eq!(anadir_jar(&home, &bueno), Ok("jei.jar".into()));
        assert!(home.join("mods/jei.jar").is_file());
        assert!(anadir_jar(&home, &bueno).unwrap_err().contains("ya está"));
        let malo = dir.path().join("nota.txt");
        std::fs::write(&malo, b"hola").unwrap();
        assert!(anadir_jar(&home, &malo).is_err());
    }
}

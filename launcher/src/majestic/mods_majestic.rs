//! Mods de Majestic (los `.hmod`) de la instalación elegida: su interruptor, quitarlos, añadir uno
//! desde un archivo y, debajo, el catálogo de la comunidad (`comunidad`). Es la misma lista que la
//! pestaña Mods del launcher clásico (`instance_mods`: `horizon-mods/`, `horizon-native-mods/` y lo
//! que instaló el navegador), y encender o apagar escribe `horizon-mods.txt`, como Opciones > Mods
//! del juego.
//!
//! Los de contenido (bloques, objetos, texturas, recetas...) y los de WebAssembly funcionan: el
//! juego los lee al arrancar. Los nativos (código Rust que se compila con el juego) van a
//! `horizon-native-mods/` y se compilan al pulsar JUGAR con el SDK de la versión, que Majestic
//! Edition publica con cada una (`nativos.rs`); su fila dice cómo llega cada uno al juego.
use super::*;
use crate::build_mode::ModKind;
use crate::instance_mods::ModRow;
use horizon_launcher::browser::java;
use horizon_platform::mod_package::manifest::Package;
use std::path::Path;

impl Launcher {
    pub(super) fn majestic_mods_majestic(&mut self, cx: &mut Context<Self>) -> Div {
        let leido = self.instance_mods_count(cx).is_some();
        let filas: Vec<ModRow> = self.instance_mods.list.clone();
        let carpeta = self.majestic_carpeta_juego().join(java::MODS_DIR);

        let acciones = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                boton("hmod-anadir", Tono::Principal, Tam::Chico)
                    .child(icono("mas", 15., c(Tono::Principal.letra())))
                    .child("Añadir mod (.hmod)")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.majestic_anadir_mod(cx);
                        cx.notify();
                    })),
            )
            .child({
                let abrir_carpeta = carpeta.clone();
                boton("hmod-carpeta", Tono::Secundario, Tam::Chico)
                    .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                    .child("Abrir la carpeta")
                    .on_click(move |_, _, cx| {
                        let _ = std::fs::create_dir_all(&abrir_carpeta);
                        cx.open_with_system(&abrir_carpeta);
                    })
            });

        let explicacion = texto(13.5, FontWeight::NORMAL, c(SUAVE))
            .line_height(px(21.))
            .child(
                "Los mods de Majestic son archivos .hmod. Los de contenido (bloques, objetos, \
                 texturas, recetas) y los de WebAssembly se cargan al abrir el juego; los nativos \
                 se compilan con tu juego la primera vez que pulsas JUGAR. Instálalos del catálogo \
                 de la comunidad, aquí abajo, o añade uno desde su archivo.",
            );

        let mut pagina = div().flex().flex_col().gap(px(16.)).child(
            tarjeta()
                .p(px(22.))
                .flex()
                .flex_col()
                .gap(px(14.))
                .child(explicacion)
                .child(acciones),
        );
        if let Some(aviso) = self.majestic.aviso_hmod.clone() {
            let (color, t) = match aviso {
                Ok(t) => (VERDE_TEXTO, t),
                Err(t) => (ROJO, t),
            };
            pagina = pagina.child(texto(13.5, FontWeight::BOLD, c(color)).child(t));
        }
        pagina = if !leido {
            pagina.child(
                texto(14., FontWeight::NORMAL, c(TENUE))
                    .child("Leyendo los mods de la instalación…"),
            )
        } else if filas.is_empty() {
            pagina.child(
                plano().p(px(22.)).child(
                    texto(14., FontWeight::NORMAL, c(TENUE))
                        .child("Esta instalación no tiene mods de Majestic todavía."),
                ),
            )
        } else {
            let mut lista = tarjeta().flex().flex_col();
            for (i, fila) in filas.into_iter().enumerate() {
                lista = lista.child(self.majestic_fila_hmod(i, fila, cx));
            }
            pagina
                .child(titulo("Instalados en esta instalación"))
                .child(lista)
        };
        pagina.child(self.majestic_comunidad(cx))
    }

    fn majestic_fila_hmod(&self, i: usize, fila: ModRow, cx: &mut Context<Self>) -> Div {
        let tipo = match fila.kind.as_ref().map(|k| k.0) {
            Some(ModKind::Native) => "Nativo",
            Some(ModKind::Wasm) => "WebAssembly",
            Some(ModKind::Content) => "Contenido",
            None => "Mod",
        };
        let nativo = matches!(fila.kind.as_ref().map(|k| k.0), Some(ModKind::Native));
        let nota = if fila.missing {
            Some("No se encuentra su archivo.".to_string())
        } else if nativo && fila.on {
            fila.kind
                .as_ref()
                .map(|(_, id)| self.majestic_nota_nativo(id, cx))
        } else {
            fila.error.clone()
        };
        let icono_mod = div()
            .flex_none()
            .size(px(40.))
            .flex()
            .items_center()
            .justify_center()
            .bg(c(PANEL))
            .border_1()
            .border_color(ca(0xffffff, 0.12))
            .child(match fila.icon.clone() {
                Some(img) => gpui::img(img).size_full().into_any_element(),
                None => icono("paquete", 20., c(TENUE)).into_any_element(),
            });
        let interruptor_fila = {
            let f = fila.clone();
            interruptor(ElementId::named_usize("hmod-on", i), fila.on).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.majestic_cambiar_hmod(&f);
                    cx.notify();
                },
            ))
        };
        let quitar = {
            let f = fila.clone();
            boton(
                ElementId::named_usize("hmod-quitar", i),
                Tono::Secundario,
                Tam::Chico,
            )
            .child(icono("papelera", 14., c(Tono::Secundario.letra())))
            .child("Quitar")
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.majestic_quitar_hmod(&f);
                cx.notify();
            }))
        };
        div()
            .flex()
            .items_center()
            .gap(px(14.))
            .px(px(18.))
            .py(px(14.))
            .when(i > 0, |d| d.border_t_1().border_color(ca(0xffffff, 0.06)))
            .child(icono_mod)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                            .truncate()
                            .child(fila.name.clone()),
                    )
                    .child(
                        texto(12.5, FontWeight::SEMIBOLD, c(TENUE))
                            .truncate()
                            .child(if fila.version.is_empty() {
                                tipo.to_string()
                            } else {
                                format!("{} · {tipo}", fila.version)
                            }),
                    )
                    .children(
                        nota.map(|n| texto(12.5, FontWeight::BOLD, c(ROJO)).truncate().child(n)),
                    ),
            )
            .child(interruptor_fila)
            .child(quitar)
    }

    /// Enciende o apaga un mod: con el navegador si lo instaló él, si no en `horizon-mods.txt`.
    fn majestic_cambiar_hmod(&mut self, fila: &ModRow) {
        let home = self.majestic_carpeta_juego();
        let resultado = match (&fila.entry, &fila.kind) {
            (Some(_), _) => {
                self.switch_mod(fila);
                Ok(())
            }
            (None, Some((_, id))) => java::set_enabled(&home, id, !fila.on),
            (None, None) => Err("No se sabe qué mod es este archivo.".into()),
        };
        self.majestic.aviso_hmod = resultado.err().map(Err);
        self.instance_mods_changed();
    }

    /// Quita un mod: el navegador quita lo suyo; un archivo puesto a mano va a la papelera.
    fn majestic_quitar_hmod(&mut self, fila: &ModRow) {
        let home = self.majestic_carpeta_juego();
        let resultado = match &fila.entry {
            Some(e) => self.mods_remove(&e.project).map(|_| ()),
            None => {
                let quitado = horizon_launcher::desktop_seams::to_trash(&home.join(&fila.file));
                if let (Ok(()), Some((_, id))) = (&quitado, &fila.kind) {
                    let _ = java::set_enabled(&home, id, false);
                }
                quitado
            }
        };
        self.majestic.aviso_hmod = Some(match resultado {
            Ok(()) => Ok(format!("Quitado: {}.", fila.name)),
            Err(e) => Err(format!("No se pudo quitar {}: {e}", fila.name)),
        });
        self.instance_mods_changed();
    }

    fn majestic_anadir_mod(&mut self, cx: &mut Context<Self>) {
        let home = self.majestic_carpeta_juego();
        let elegido = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Añadir mods de Majestic".into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(rutas))) = elegido.await else {
                return;
            };
            let resultados: Vec<Result<String, String>> =
                rutas.iter().map(|r| anadir_mod(&home, r)).collect();
            let _ = this.update(cx, |this, cx| {
                let (bien, mal): (Vec<_>, Vec<_>) = resultados.into_iter().partition(Result::is_ok);
                let bien: Vec<String> = bien.into_iter().flatten().collect();
                let mal: Vec<String> = mal.into_iter().filter_map(Result::err).collect();
                this.majestic.aviso_hmod = Some(if mal.is_empty() {
                    Ok(format!(
                        "Añadido y encendido: {}. Se carga la próxima vez que abras el juego.",
                        bien.join(", ")
                    ))
                } else {
                    Err(mal.join(" "))
                });
                this.instance_mods_changed();
                cx.notify();
            });
        })
        .detach();
    }
}

/// Copia el `.hmod` de `archivo` a `horizon-mods/<id>.hmod` de `home` (un mod nativo, a
/// `horizon-native-mods/`; sustituye una versión anterior) y lo enciende en `horizon-mods.txt`;
/// dice su nombre. Un nativo se compila al pulsar JUGAR, tras su permiso.
pub(super) fn anadir_mod(home: &Path, archivo: &Path) -> Result<String, String> {
    let nombre = archivo
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !archivo.is_file() {
        return Err(format!("{nombre}: elige el archivo .hmod del mod."));
    }
    let paquete =
        Package::read(archivo).map_err(|e| format!("{nombre} no es un mod de Majestic ({e})."))?;
    let id = &paquete.manifest.id;
    let carpeta = home.join(if paquete.is_native() {
        horizon_platform::mod_package::mod_list::NATIVE_DIR
    } else {
        java::MODS_DIR
    });
    std::fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let destino = carpeta.join(format!("{id}.hmod"));
    let temporal = carpeta.join(format!(".{id}.hmod.copiando"));
    std::fs::copy(archivo, &temporal)
        .and_then(|_| std::fs::rename(&temporal, &destino))
        .map_err(|e| {
            let _ = std::fs::remove_file(&temporal);
            format!("No se pudo copiar {nombre}: {e}")
        })?;
    java::set_enabled(home, id, true)?;
    Ok(paquete.manifest.name.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A content mod as a flat `.hmod`: its manifest (cargo horizon-mod's content template), zipped.
    fn hmod(dir: &Path, id: &str) -> std::path::PathBuf {
        let path = dir.join(format!("{id}-1.0.hmod"));
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        let manifest = format!(
            "id = \"{id}\"\nname = \"Mod {id}\"\nversion = \"1.0.0\"\napi = \"0.2\"\n\
             side = \"both\"\ncapabilities = [\"registries\"]\n"
        );
        zip.start_file("horizon-mod.toml", options).unwrap();
        std::io::Write::write_all(&mut zip, manifest.as_bytes()).unwrap();
        zip.finish().unwrap();
        path
    }

    #[test]
    fn a_content_mod_is_copied_by_its_id_and_turned_on() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("game");
        let file = hmod(dir.path(), "torres");
        match Package::read(&file) {
            // The test's minimal manifest must be one this build reads; if the format moved,
            // say so rather than test the copy against a refusal.
            Err(e) => panic!("the test mod doesn't read: {e}"),
            Ok(p) => assert!(!p.is_native()),
        }
        assert_eq!(anadir_mod(&home, &file), Ok("Mod torres".to_string()));
        assert!(home.join(java::MODS_DIR).join("torres.hmod").is_file());
        assert!(java::is_enabled(&home, "torres"));
        // A folder or something that isn't a mod is refused, nothing copied.
        assert!(anadir_mod(&home, dir.path()).is_err());
        let not_a_mod = dir.path().join("skin.png");
        std::fs::write(&not_a_mod, b"png").unwrap();
        assert!(anadir_mod(&home, &not_a_mod).is_err());
        assert!(!home.join(java::MODS_DIR).join("skin.hmod").exists());
    }
}

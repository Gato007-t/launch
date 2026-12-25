//! Los archivos de cada instancia, descargados antes de jugar: al crear una de Forge, de Fabric o
//! de Minecraft se baja todo (el juego, su Java, el cargador y sus bibliotecas), una instancia
//! detrás de otra; una versión de Majestic se prepara en cuanto se descarga. JUGAR solo abre el
//! juego.
use super::*;
use horizon_launcher::instances::Instance;
use horizon_launcher::{loaders, mojang};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::Ordering::Relaxed;

#[derive(Default)]
pub(crate) struct Archivos {
    /// Las instancias de Java que esperan, y la que se está bajando.
    cola: Vec<String>,
    bajando: Option<String>,
    parando: bool,
    /// Las que no se pudieron bajar y por qué; sin motivo, las que paró el jugador. No se vuelven a
    /// intentar solas.
    fallos: HashMap<String, Option<String>>,
    /// Las versiones de Majestic que ya se intentaron bajar, preparar o dejar listas solas.
    intentadas: HashSet<String>,
    /// Por dónde iba en el último dibujo.
    visto: Option<Marcha>,
}

/// Por dónde va la descarga: los archivos del juego y los del cargador, hechos y en total.
type Marcha = (Option<(usize, usize)>, Option<(usize, usize)>);

fn marcha() -> Marcha {
    (mojang::progress(), loaders::progress())
}

/// En qué están los archivos de una instancia de Java.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Estan {
    Listos,
    /// Qué se está bajando y por dónde va.
    Bajando(String, Option<f32>),
    EnCola,
    /// No se pudieron bajar, o el jugador lo paró (sin motivo).
    Faltan(Option<String>),
    /// Hace falta una cuenta con el juego.
    SinCuenta,
}

/// Lo que se está bajando, por cómo van las dos cuentas.
fn en_marcha(de: &str, marcha: Marcha) -> Estan {
    let parte = |hecho: usize, total: usize| hecho as f32 / total.max(1) as f32;
    match marcha {
        (_, Some((hecho, total))) => {
            Estan::Bajando(format!("Instalando {de}"), Some(parte(hecho, total)))
        }
        (Some((hecho, total)), None) if total > 0 => {
            Estan::Bajando("Descargando".into(), Some(parte(hecho, total)))
        }
        _ => Estan::Bajando("Descargando".into(), None),
    }
}

impl Launcher {
    /// En qué están los archivos de `inst`, si es de Java.
    pub(super) fn majestic_archivos_de(&self, inst: &Instance) -> Option<Estan> {
        let juego = inst.java.as_ref()?;
        let a = &self.majestic.archivos;
        Some(if a.bajando.as_ref() == Some(&inst.id) {
            if a.parando {
                Estan::Bajando("Cancelando".into(), None)
            } else {
                en_marcha(
                    juego.loader.as_ref().map_or("Minecraft", |l| l.kind.name()),
                    marcha(),
                )
            }
        } else if a.cola.contains(&inst.id) {
            Estan::EnCola
        } else if backend::java_files_ready(juego) {
            Estan::Listos
        } else if let Some(fallo) = a.fallos.get(&inst.id) {
            Estan::Faltan(fallo.clone())
        } else if self.owner == Some(true) {
            // Se pone en cola en este mismo dibujo.
            Estan::EnCola
        } else if self.owner.is_none() && !self.accounts.accounts.is_empty() {
            // Aún se está comprobando la cuenta.
            Estan::EnCola
        } else {
            Estan::SinCuenta
        })
    }

    /// Baja los archivos de la instancia `id` cuando le toque.
    pub(super) fn majestic_bajar_archivos(&mut self, id: String, cx: &mut Context<Self>) {
        let a = &mut self.majestic.archivos;
        a.fallos.remove(&id);
        if a.bajando.as_ref() != Some(&id) && !a.cola.contains(&id) {
            a.cola.push(id);
        }
        self.archivos_siguiente(cx);
    }

    /// Vuelve a comprobar los archivos de una instancia de Java y baja los que falten.
    pub(super) fn majestic_reparar_archivos(&mut self, inst: &Instance, cx: &mut Context<Self>) {
        if let Some(juego) = &inst.java {
            backend::forget_java_files(juego);
            self.majestic_bajar_archivos(inst.id.clone(), cx);
        }
    }

    /// Para la descarga en marcha.
    pub(super) fn majestic_parar_archivos(&mut self) {
        if self.majestic.archivos.bajando.is_some() {
            self.majestic.archivos.parando = true;
            mojang::CANCEL.store(true, Relaxed);
        }
    }

    /// Olvida lo de una instancia borrada; si se estaba bajando, para.
    pub(super) fn majestic_archivos_borrada(&mut self, id: &str) {
        self.majestic.archivos.cola.retain(|c| c != id);
        self.majestic.archivos.fallos.remove(id);
        if self.majestic.archivos.bajando.as_deref() == Some(id) {
            self.majestic_parar_archivos();
        }
    }

    fn archivos_siguiente(&mut self, cx: &mut Context<Self>) {
        // Las dos descargas cuentan sus archivos en el mismo sitio: de una en una.
        if self.majestic.archivos.bajando.is_some() || self.preparing {
            return;
        }
        let id = loop {
            if self.majestic.archivos.cola.is_empty() {
                return;
            }
            let id = self.majestic.archivos.cola.remove(0);
            if self.instances.list.iter().any(|i| i.id == id) {
                break id;
            }
        };
        let Some(juego) = self
            .instances
            .list
            .iter()
            .find(|i| i.id == id)
            .and_then(|i| i.java.clone())
        else {
            return;
        };
        self.majestic.archivos.bajando = Some(id.clone());
        let tx = self.tx.clone();
        let bajar = move || {
            let log = |linea: String| {
                let _ = tx.send(Msg::Line(Job::Client, linea));
            };
            backend::java_files(&juego, &log).map(|_| ())
        };
        cx.spawn(async move |this, cx| {
            let hecho = cx.background_spawn(async move { bajar() }).await;
            let _ = this.update(cx, |this, cx| {
                let a = &mut this.majestic.archivos;
                a.bajando = None;
                if std::mem::take(&mut a.parando) {
                    mojang::CANCEL.store(false, Relaxed);
                    if hecho.is_err() {
                        a.fallos.insert(id, None);
                    }
                } else if let Err(e) = hecho {
                    a.fallos.insert(id, Some(super::avisos::en_espanol(&e)));
                }
                this.archivos_siguiente(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// En cada dibujo: lo que le falta a la instancia elegida empieza a bajarse solo, una vez.
    pub(super) fn majestic_adelantar(&mut self, cx: &mut Context<Self>) {
        self.archivos_siguiente(cx);
        if self.owner != Some(true) || self.client.is_some() || self.starting_client.is_some() {
            return;
        }
        let Some(inst) = self.selected_instance().cloned() else {
            return;
        };
        if let Some(juego) = &inst.java {
            let a = &self.majestic.archivos;
            if !a.fallos.contains_key(&inst.id)
                && !a.cola.contains(&inst.id)
                && a.bajando.as_ref() != Some(&inst.id)
                && !backend::java_files_ready(juego)
            {
                self.majestic_bajar_archivos(inst.id.clone(), cx);
            }
            return;
        }
        match self.selected().cloned() {
            Some(tag) => {
                self.majestic_dejar_listo(&tag, &inst.home);
                self.majestic_preparar_version(tag);
            }
            // El primer juego: sin ninguno, no hay nada que elegir ni que actualizar.
            None if self.installed.is_empty()
                && self.installing.is_none()
                && self.install_error.is_none() =>
            {
                if let Some(release) = self.majestic_por_descargar() {
                    if self
                        .majestic
                        .archivos
                        .intentadas
                        .insert(release.tag.clone())
                    {
                        self.install(&release);
                    }
                }
            }
            None => {}
        }
    }

    /// En Windows el juego se abre desde una copia de su versión (`windows_runtime`): se hace ya, en
    /// segundo plano, para que JUGAR solo tenga que abrirlo. Una vez por versión e instancia.
    fn majestic_dejar_listo(&mut self, tag: &str, casa: &std::path::Path) {
        if !cfg!(windows)
            || self.preparing
            || self.installing.is_some()
            || self
                .majestic
                .archivos
                .intentadas
                .contains(&format!("{tag} lista en {}", casa.display()))
            || !backend::is_prepared(tag)
        {
            return;
        }
        self.majestic
            .archivos
            .intentadas
            .insert(format!("{tag} lista en {}", casa.display()));
        let (tag, casa) = (tag.to_owned(), casa.to_path_buf());
        std::thread::spawn(move || {
            // La ventana acaba de abrirse: primero, ella.
            std::thread::sleep(Duration::from_millis(1500));
            if let Err(e) = backend::stage_ahead(&tag, &casa) {
                eprintln!("{tag}: its run folder is not ready: {e}");
            }
        });
    }

    /// Prepara la versión `tag` de Majestic, ya descargada, si le falta: una vez por sesión, y sin
    /// quitarle el sitio a otra descarga.
    pub(super) fn majestic_preparar_version(&mut self, tag: String) {
        if self.preparing
            || self.prepare_error.is_some()
            || self.installing.is_some()
            || self.majestic.archivos.bajando.is_some()
            || !versiones::es_majestic(&tag)
            || self
                .majestic
                .archivos
                .intentadas
                .contains(&format!("{tag} preparada"))
            || backend::is_prepared(&tag)
        {
            return;
        }
        self.majestic
            .archivos
            .intentadas
            .insert(format!("{tag} preparada"));
        self.prepare_version(tag, backend::MinecraftFrom::Install);
    }

    /// Si toca dibujar otra vez porque la descarga avanzó.
    pub(super) fn majestic_archivos_avanzan(&mut self) -> bool {
        let ahora = (self.majestic.archivos.bajando.is_some() && activo()).then(marcha);
        std::mem::replace(&mut self.majestic.archivos.visto, ahora) != ahora
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_dice_que_se_descarga_y_por_donde_va() {
        assert_eq!(
            en_marcha("Forge", (Some((50, 200)), None)),
            Estan::Bajando("Descargando".into(), Some(0.25))
        );
        assert_eq!(
            en_marcha("Forge", (Some((200, 200)), Some((1, 4)))),
            Estan::Bajando("Instalando Forge".into(), Some(0.25))
        );
        assert_eq!(
            en_marcha("Forge", (None, None)),
            Estan::Bajando("Descargando".into(), None)
        );
    }
}

//! La configuración del juego en el launcher: una **global**, que siguen todas las instancias, y
//! una **propia** para la instancia que la tenga. Se escribe en los archivos del juego
//! (`options.txt`, `horizon-graphics.txt` y `horizon-extras.txt`) justo antes de abrirlo
//! ([`al_abrir`]), así que lo elegido aquí es lo que se juega.
//!
//! - La **propia** se lee y se escribe en los archivos de la instancia: no hay otra copia.
//! - La **global** se guarda en `majestic-juego.json` (la carpeta de datos del launcher). Lo que el
//!   jugador cambia dentro del juego también cuenta: al abrir la pantalla o el juego se compara cada
//!   ajuste con lo último que el launcher escribió ([`Guardado::adoptar`]), y lo que cambió dentro
//!   del juego pasa a la global. Nada de lo que se toque en un sitio se pierde en el otro.
//!
//! Cada ajuste es una clave `o.` (`options.txt`), `g.` (`horizon-graphics.txt`), `e.`
//! (`horizon-extras.txt`) o `l.` (del launcher: memoria y argumentos, que no van a ningún archivo
//! del juego) con el valor tal como lo escribe el juego, sin comillas.
mod catalogo;
mod perfiles;

pub use catalogo::{
    ajuste, de_serie_todo, Ajuste, Barra, Clave, Control, Impacto, Seccion, AJUSTES, SECCIONES,
};
pub use perfiles::{de_fabrica, Perfil, DE_FABRICA};

use crate::backend;
use crate::instances::{self, Instance};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// `clave → valor` (ver el módulo).
pub type Valores = BTreeMap<String, String>;

const ARCHIVO: &str = "majestic-juego.json";
/// Los archivos del juego y el prefijo de sus claves.
const ARCHIVOS: [(&str, &str); 3] = [
    ("o.", "options.txt"),
    ("g.", "horizon-graphics.txt"),
    ("e.", "horizon-extras.txt"),
];
/// La versión de datos de `options.txt` (la del juego, `horizon_core::version::DATA_VERSION`): sin
/// ella el juego lo tomaría por uno de 2012 y lo convertiría entero.
const VERSION_DATOS: u32 = 5141;

/// `majestic-juego.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guardado {
    /// La configuración global: solo lo que se ha elegido; lo demás es lo de fábrica del juego.
    pub global: Valores,
    /// Las instancias con configuración propia, y lo suyo que es del launcher (`l.`).
    pub propias: BTreeMap<String, Valores>,
    /// Lo último que el launcher escribió en cada instancia que sigue la global.
    pub aplicado: BTreeMap<String, Valores>,
    /// Los perfiles que ha guardado el jugador.
    pub perfiles: Vec<Perfil>,
    /// La global ya se llenó con lo que el jugador tenía antes de que existiera.
    pub sembrado: bool,
    /// Cuántos de [`perfiles::DE_ENTRADA`] ha recibido ya: los que se añaden después llegan una vez.
    pub entrada: usize,
}

/// Los que se daban cuando aún no se apuntaba cuántos.
const ENTRADA_DE_ANTES: usize = 5;

impl Guardado {
    fn ruta() -> PathBuf {
        backend::data_dir().join(ARCHIVO)
    }

    /// Lo guardado; un archivo roto no deja al jugador sin jugar: se empieza de cero.
    pub fn cargar() -> Self {
        Self::cargar_de(&Self::ruta())
    }

    fn cargar_de(ruta: &Path) -> Self {
        instances::read_text_capped(ruta, instances::MAX_TEXT_FILE)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn guardar(&self) -> Result<(), String> {
        self.guardar_en(&Self::ruta())
    }

    fn guardar_en(&self, ruta: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        escribir_entero(ruta, &json)
    }

    pub fn es_propia(&self, id: &str) -> bool {
        self.propias.contains_key(id)
    }

    /// La primera vez: la global empieza con lo que tenía el jugador en `inicial` (la instancia con
    /// la que juega), y las demás que ya tenían sus opciones se quedan con las suyas. Así nadie
    /// pierde nada al llegar esto.
    pub fn sembrar(&mut self, instancias: &[Instance], inicial: Option<&str>) {
        if self.sembrado {
            self.entrada = self.entrada.max(ENTRADA_DE_ANTES);
            self.dar_entrada();
            return;
        }
        self.sembrado = true;
        let primera = instancias
            .iter()
            .find(|i| Some(i.id.as_str()) == inicial && i.java.is_none())
            .or_else(|| instancias.iter().find(|i| i.java.is_none()));
        if let Some(primera) = primera {
            self.global = leer_carpeta(&primera.home);
            self.aplicado
                .insert(primera.id.clone(), self.global.clone());
        }
        self.dar_entrada();
        for i in instancias {
            if Some(&i.id) != primera.map(|p| &p.id) && i.home.join("options.txt").is_file() {
                self.propias.entry(i.id.clone()).or_default();
            }
        }
    }

    /// Los de [`perfiles::DE_ENTRADA`] que no había recibido, donde siga lo de fábrica.
    fn dar_entrada(&mut self) {
        for (clave, valor) in perfiles::DE_ENTRADA.iter().skip(self.entrada) {
            if self.global.get(*clave).is_none_or(|v| de_serie(clave, v)) {
                self.global.insert((*clave).into(), (*valor).into());
            }
        }
        self.entrada = perfiles::DE_ENTRADA.len();
    }

    /// Lo que el jugador cambió dentro del juego en una instancia que sigue la global pasa a la
    /// global: lo que ya no es lo que el launcher escribió, si la global no cambió también (entonces
    /// manda la global). Dice si algo cambió.
    pub fn adoptar(&mut self, id: &str, home: &Path) -> bool {
        if self.es_propia(id) {
            return false;
        }
        let Some(antes) = self.aplicado.get_mut(id) else {
            return false;
        };
        let mut cambio = false;
        for (clave, valor) in leer_carpeta(home) {
            let escrito = antes.get(&clave);
            if escrito.is_some_and(|e| iguales(e, &valor)) {
                continue;
            }
            let global = self.global.get(&clave);
            // La global cambió después de escribirla: se queda (y se escribirá al abrir).
            let global_intacta = match (global, escrito) {
                (Some(g), Some(e)) => iguales(g, e),
                (None, _) => true,
                (Some(_), None) => false,
            };
            // Un ajuste que nadie ha tocado y sigue en lo de fábrica no hace falta apuntarlo.
            if global_intacta && (global.is_some() || !de_serie(&clave, &valor)) {
                self.global.insert(clave.clone(), valor.clone());
                cambio = true;
            }
            antes.insert(clave, valor);
        }
        cambio
    }

    /// Escribe la global en los archivos de una instancia que la sigue. `java`: el Minecraft de
    /// Java, que solo lee `options.txt`.
    pub fn aplicar(&mut self, id: &str, home: &Path, java: bool) -> Result<(), String> {
        if self.es_propia(id) {
            return Ok(());
        }
        self.adoptar(id, home);
        let tiene = leer_carpeta(home);
        let mut cambios = Valores::new();
        for (clave, valor) in &self.global {
            if clave.starts_with("l.") || (java && !clave.starts_with("o.")) {
                continue;
            }
            let valor = if java {
                para_java(clave, valor)
            } else {
                valor.clone()
            };
            if !tiene.get(clave).is_some_and(|t| iguales(t, &valor)) {
                cambios.insert(clave.clone(), valor);
            }
        }
        if java && !home.join("options.txt").is_file() {
            // El juego de Java escribe el suyo la primera vez; desde entonces se le aplica.
            cambios.clear();
        }
        escribir_carpeta(home, &cambios)?;
        self.aplicado.insert(id.to_string(), leer_carpeta(home));
        Ok(())
    }

    /// Si nadie ha elegido aún los gráficos que pone un preset del juego: solo están los de fábrica y
    /// los que trae el launcher.
    fn sin_elegir(&self) -> bool {
        self.global
            .iter()
            .filter(|(clave, _)| {
                perfiles::del_preset(clave)
                    || ["g.preset", "g.resolutionScale"].contains(&clave.as_str())
            })
            .all(|(clave, valor)| {
                de_serie(clave, valor)
                    || (clave == "g.preset" && valor == "custom")
                    || perfiles::DE_ENTRADA
                        .iter()
                        .any(|(c, v)| c == clave && iguales(v, valor))
            })
    }

    /// Los valores que ve la pantalla para `instancia` (con `None`, la global).
    pub fn valores(&self, instancia: Option<(&str, &Path)>) -> Valores {
        match instancia {
            Some((id, home)) if self.es_propia(id) => {
                let mut v = leer_carpeta(home);
                v.extend(self.propias[id].clone());
                v
            }
            _ => self.global.clone(),
        }
    }

    /// Cambia un ajuste (y los que van con él) en la global o en una instancia con la suya.
    pub fn poner(
        &mut self,
        instancia: Option<(&str, &Path)>,
        ajuste: &Ajuste,
        valor: &str,
    ) -> Result<(), String> {
        let mut v = self.valores(instancia);
        ajuste.poner(&mut v, valor);
        self.reemplazar(instancia, v)
    }

    /// Deja la global, o una instancia con la suya, con `nuevos` valores.
    pub fn reemplazar(
        &mut self,
        instancia: Option<(&str, &Path)>,
        nuevos: Valores,
    ) -> Result<(), String> {
        match instancia {
            Some((id, home)) if self.es_propia(id) => {
                let antes = leer_carpeta(home);
                let (del_launcher, del_juego): (Valores, Valores) =
                    nuevos.into_iter().partition(|(k, _)| k.starts_with("l."));
                let cambios = del_juego
                    .into_iter()
                    .filter(|(k, v)| !antes.get(k).is_some_and(|a| iguales(a, v)))
                    .collect();
                escribir_carpeta(home, &cambios)?;
                self.propias.insert(id.to_string(), del_launcher);
            }
            _ => self.global = nuevos,
        }
        Ok(())
    }

    /// Una instancia pasa a tener la suya (empieza igual que la global) o vuelve a seguirla.
    pub fn separar(&mut self, instancia: &Instance, propia: bool) -> Result<(), String> {
        if propia == self.es_propia(&instancia.id) {
            return Ok(());
        }
        if propia {
            self.aplicar(&instancia.id, &instancia.home, instancia.java.is_some())?;
            self.aplicado.remove(&instancia.id);
            let del_launcher = self
                .global
                .iter()
                .filter(|(k, _)| k.starts_with("l."))
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            self.propias.insert(instancia.id.clone(), del_launcher);
        } else {
            self.propias.remove(&instancia.id);
            // Sin `aplicado`, lo que tenía no se adopta: manda la global desde ya.
            self.aplicado.remove(&instancia.id);
            self.aplicar(&instancia.id, &instancia.home, instancia.java.is_some())?;
        }
        Ok(())
    }

    /// Lo del launcher (`l.`) para una instancia: lo suyo si es propia, si no la global.
    pub fn del_launcher(&self, id: &str, clave: &str) -> Option<&str> {
        self.propias
            .get(id)
            .unwrap_or(&self.global)
            .get(clave)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }

    /// La memoria del Minecraft de Java, en MiB: la propia de la instancia, la que ya tenía
    /// puesta (`suya`) o la global.
    pub fn memoria_java(&self, id: &str, suya: Option<u32>) -> Option<u32> {
        let en = |v: &Valores| v.get("l.memoria")?.parse().ok().filter(|mb: &u32| *mb > 0);
        self.propias
            .get(id)
            .and_then(en)
            .or(suya)
            .or_else(|| en(&self.global))
    }

    /// La instancia nueva `a`, copia de `de`, empieza con su misma configuración propia.
    pub fn copiar(&mut self, de: &str, a: &str) {
        if let Some(propia) = self.propias.get(de).cloned() {
            self.propias.insert(a.to_string(), propia);
        }
    }

    /// Olvida una instancia borrada.
    pub fn olvidar(&mut self, id: &str) {
        self.propias.remove(id);
        self.aplicado.remove(id);
    }
}

/// Lee lo guardado, deja que `f` lo cambie y lo guarda. Nadie más lo cambia mientras tanto.
pub fn cambiar<R>(f: impl FnOnce(&mut Guardado) -> R) -> (R, Result<(), String>) {
    static CANDADO: Mutex<()> = Mutex::new(());
    let _candado = CANDADO.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = Guardado::cargar();
    if !g.sembrado || g.entrada < perfiles::DE_ENTRADA.len() {
        let elegida = backend::Settings::load().instance;
        g.sembrar(&instances::list(), elegida.as_deref());
    }
    let antes = g.clone();
    let r = f(&mut g);
    let guardado = if g == antes && Guardado::ruta().is_file() {
        Ok(())
    } else {
        g.guardar()
    };
    (r, guardado)
}

/// Lo último antes de abrir el juego: la configuración, escrita en los archivos de `instancia`, y la
/// memoria del juego en Rust, en su variable. Un archivo que no se deja escribir no impide jugar.
pub fn al_abrir(cmd: &mut std::process::Command, instancia: &Instance) {
    let java = instancia.java.is_some();
    let nueva = !java && !instancia.home.join("options.txt").exists();
    let ((hecho, ritmo, sin_elegir), guardado) = cambiar(|g| {
        let hecho = g.aplicar(&instancia.id, &instancia.home, java);
        let ritmo = g.del_launcher(&instancia.id, "l.ritmo").map(str::to_owned);
        (hecho, ritmo, g.sin_elegir())
    });
    if let Err(e) = hecho.and(guardado) {
        eprintln!("ajustes del juego: {e}");
    }
    // El juego pone unos gráficos ligeros en un ordenador flojo la primera vez que se abre, y lo sabe
    // porque no hay `options.txt`: como acabamos de escribirlo, se le dice.
    if nueva && sin_elegir {
        cmd.env("HORIZON_FIRST_LAUNCH", "1");
    }
    if !java && ritmo.as_deref() == Some("fast") {
        cmd.env("HORIZON_MEMORY", "fast");
    }
}

/// Los argumentos de más que lleva `instancia`: `l.argumentos` (el juego) o `l.jvm` (Java).
pub fn argumentos(id: &str, clave: &str) -> Vec<String> {
    Guardado::cargar()
        .del_launcher(id, clave)
        .map(backend::split_args)
        .unwrap_or_default()
}

/// Si dos valores son el mismo: los números, por su valor (`0.5` y `0.50`).
fn iguales(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() < 1e-4,
        _ => false,
    }
}

/// Si `valor` es lo de fábrica del juego para `clave`.
fn de_serie(clave: &str, valor: &str) -> bool {
    AJUSTES
        .iter()
        .find(|a| a.clave.archivo() == Some(clave))
        .is_some_and(|a| iguales(a.defecto, valor))
}

/// Un valor que el Minecraft de Java también acepta (allí la distancia llega a 32).
fn para_java(clave: &str, valor: &str) -> String {
    match (clave, valor.parse::<i32>()) {
        ("o.renderDistance", Ok(n)) => n.min(32).to_string(),
        _ => valor.to_string(),
    }
}

/// Las claves que el launcher lee y escribe en los archivos del juego.
fn conocida(clave: &str) -> bool {
    catalogo::claves().contains(clave)
}

fn sin_comillas(valor: &str) -> &str {
    let v = valor.trim();
    v.strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(v)
}

/// Los ajustes de una carpeta de juego; lo que falta no está en el mapa.
pub fn leer_carpeta(home: &Path) -> Valores {
    let mut fuera = Valores::new();
    for (prefijo, archivo) in ARCHIVOS {
        let Ok(texto) = instances::read_text_capped(&home.join(archivo), instances::MAX_TEXT_FILE)
        else {
            continue;
        };
        for linea in texto.lines() {
            let Some((clave, valor)) = linea.split_once(':') else {
                continue;
            };
            let clave = format!("{prefijo}{}", clave.trim());
            if conocida(&clave) {
                fuera.insert(clave, sin_comillas(valor).to_string());
            }
        }
    }
    fuera
}

/// Cambia esas claves en los archivos de `home` y deja lo demás como está.
fn escribir_carpeta(home: &Path, cambios: &Valores) -> Result<(), String> {
    for (prefijo, archivo) in ARCHIVOS {
        let mut suyos: Vec<(&str, String)> = cambios
            .iter()
            .filter_map(|(k, v)| {
                let clave = k.strip_prefix(prefijo)?;
                let valor = if prefijo == "o." && catalogo::con_comillas(k) {
                    format!("\"{v}\"")
                } else {
                    v.clone()
                };
                Some((clave, valor))
            })
            .collect();
        if suyos.is_empty() {
            continue;
        }
        let ruta = home.join(archivo);
        let antes = match instances::read_text_capped(&ruta, instances::MAX_TEXT_FILE) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if prefijo == "o." {
                    format!("version:{VERSION_DATOS}\n")
                } else {
                    String::new()
                }
            }
            Err(e) => return Err(format!("{}: {e}", ruta.display())),
        };
        let mut texto = String::with_capacity(antes.len() + 256);
        for linea in antes.lines() {
            let clave = linea.split_once(':').map(|(c, _)| c.trim());
            match clave.and_then(|c| suyos.iter().position(|(k, _)| *k == c)) {
                Some(i) => {
                    let (k, v) = suyos.swap_remove(i);
                    texto.push_str(&format!("{k}:{v}\n"));
                }
                None => {
                    texto.push_str(linea);
                    texto.push('\n');
                }
            }
        }
        suyos.sort();
        for (k, v) in suyos {
            texto.push_str(&format!("{k}:{v}\n"));
        }
        std::fs::create_dir_all(home).map_err(|e| format!("{}: {e}", home.display()))?;
        escribir_entero(&ruta, &texto)?;
    }
    Ok(())
}

/// Escribe el archivo de una vez: si el launcher se cierra a medias, queda el de antes.
fn escribir_entero(ruta: &Path, texto: &str) -> Result<(), String> {
    use std::io::Write;
    let fallo = |e: std::io::Error| format!("{}: {e}", ruta.display());
    let carpeta = ruta.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(carpeta).map_err(fallo)?;
    let mut parte = tempfile::NamedTempFile::new_in(carpeta).map_err(fallo)?;
    parte.write_all(texto.as_bytes()).map_err(fallo)?;
    parte.persist(ruta).map_err(|e| fallo(e.error))?;
    Ok(())
}

#[cfg(test)]
mod tests;

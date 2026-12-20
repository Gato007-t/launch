//! Qué mods nativos del catálogo funcionan con la versión que juega la instalación elegida, antes
//! de instalarlos: la lista que publica `.github/workflows/encaje.yml` en la Release `encaje` de
//! nuestro repositorio (`encaje-<commit>.json` por versión publicada, y `encaje.json` con la más
//! nueva). La hace `tools/majestic/encaje.py` con las reglas de `native_mods/fit.rs` y el SDK de
//! cada versión, y se rehace cada pocas horas, así que los mods que sube alguien también salen.
//!
//! Juzga las últimas versiones de cada mod, cada una con el SHA-256 de su paquete: solo cuenta la
//! que instalaría el launcher ahora ([`Lista::de`]), que suele estar aunque el índice firmado que
//! lee vaya unas horas por detrás. Si no está, o no hay lista, no se dice nada y el catálogo queda
//! como siempre (la compilación lo comprueba).
use horizon_launcher::dist;
use serde::Deserialize;
use std::collections::HashMap;

/// La Release donde está la lista.
pub(crate) const RELEASE: &str = "encaje";
/// Más de lo que mide ninguna lista (unos 200 KB con 300 mods y 780 paquetes).
const MAX: u64 = 4 << 20;

/// Cómo queda un mod nativo con la versión del jugador.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Encajado {
    /// Hecho para ella, o encaja (nada de lo que usa cambió): se compila con el juego.
    Funciona,
    /// No va en ella; el motivo, en palabras del jugador.
    NoAun(&'static str),
}

#[derive(Clone, Debug, Deserialize)]
struct Entrada {
    sha256: String,
    encaja: bool,
    porque: String,
}

/// La lista de una versión.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Lista {
    schema: u32,
    build: String,
    mods: HashMap<String, Vec<Entrada>>,
}

impl Lista {
    /// Cómo queda `id` si la lista juzgó el paquete `sha256` (el que instalaría el launcher).
    pub fn de(&self, id: &str, sha256: &str) -> Option<Encajado> {
        let e = self.mods.get(id)?.iter().find(|e| e.sha256 == sha256)?;
        Some(match e.encaja {
            true => Encajado::Funciona,
            false => Encajado::NoAun(motivo(&e.porque)),
        })
    }
}

/// El motivo de `porque` (`tools/majestic/encaje/src/main.rs`) para el jugador.
fn motivo(porque: &str) -> &'static str {
    match porque {
        "cambio" => "Se hizo para una versión anterior del juego y usa cosas que cambiaron: su autor tiene que ponerlo al día.",
        "motor" | "internals" => "Cambia el motor del juego: solo va en la versión para la que se hizo.",
        "sin-lista" => "Su paquete no dice qué usa: solo va en la versión para la que se hizo.",
        _ => "Su paquete no se puede leer.",
    }
}

/// Lee la lista de la versión `revision` (el commit que juega la instalación), o la de la versión
/// más nueva si aún no juega ninguna (la que instalará). `Ok(None)`: no hay lista para ella (una
/// versión que ya no se publica): no se usa la de otra.
pub(crate) fn leer(revision: Option<&str>) -> Result<Option<Lista>, String> {
    // Para probar la interfaz sin red: una lista en un archivo (como `HORIZON_MOD_INDEX`).
    if let Some(archivo) = std::env::var_os("MAJESTIC_ENCAJE") {
        let bytes = std::fs::read(&archivo).map_err(|e| format!("MAJESTIC_ENCAJE: {e}"))?;
        return desde(&bytes).map(Some);
    }
    let base = [dist::majestic::BASE.to_owned()];
    let nombre = revision.map_or("encaje.json".into(), |r| format!("encaje-{r}.json"));
    let Some(bytes) = dist::small_from(&base, RELEASE, &nombre, MAX, |_| Ok(()))? else {
        return Ok(None);
    };
    let lista = desde(&bytes)?;
    Ok(revision.is_none_or(|r| r == lista.build).then_some(lista))
}

fn desde(bytes: &[u8]) -> Result<Lista, String> {
    let lista: Lista = serde_json::from_slice(bytes)
        .map_err(|e| format!("La lista de mods nativos que funcionan no se lee: {e}"))?;
    if lista.schema != 1 {
        return Err(format!(
            "La lista de mods nativos que funcionan es de otro formato ({}).",
            lista.schema
        ));
    }
    Ok(lista)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTA: &str = r#"{"schema": 1, "build": "595f8552a88d41368c85521041cd1c5d2d9d147f",
        "game": "26.3", "generado": "2026-12-20T16:30:00Z", "indice": "2026-12-20T15:00:00Z",
        "mods": {
          "appleskin_hzn": [
            {"version": "0.2.1", "sha256": "aa", "encaja": true, "porque": "solo-api", "cambios": []},
            {"version": "0.2.0", "sha256": "a0", "encaja": false, "porque": "cambio", "cambios": ["type:Config"]}
          ],
          "bridgingmod": [{"version": "0.2.3", "sha256": "bb", "encaja": false, "porque": "cambio", "cambios": ["type:Block"]}],
          "minimap": [{"version": "1.0", "sha256": "cc", "encaja": false, "porque": "motor", "cambios": []}]
        }}"#;

    #[test]
    fn solo_cuenta_el_paquete_que_se_juzgo() {
        let l = desde(LISTA.as_bytes()).unwrap();
        assert_eq!(l.de("appleskin_hzn", "aa"), Some(Encajado::Funciona));
        // La versión anterior, si es la que el índice del launcher aún da.
        assert!(matches!(
            l.de("appleskin_hzn", "a0"),
            Some(Encajado::NoAun(_))
        ));
        // Otra versión del mod desde que se hizo la lista: no se dice nada.
        assert_eq!(l.de("appleskin_hzn", "zz"), None);
        assert_eq!(l.de("nuevo", "aa"), None);
        assert!(
            matches!(l.de("bridgingmod", "bb"), Some(Encajado::NoAun(m)) if m.contains("su autor"))
        );
        assert!(matches!(l.de("minimap", "cc"), Some(Encajado::NoAun(m)) if m.contains("motor")));
        assert_eq!(l.build, "595f8552a88d41368c85521041cd1c5d2d9d147f");
    }

    #[test]
    fn una_lista_de_otro_formato_no_se_usa() {
        let otra = LISTA.replace("\"schema\": 1", "\"schema\": 2");
        assert!(desde(otra.as_bytes()).is_err());
        assert!(desde(b"no es json").is_err());
    }
}

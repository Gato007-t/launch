//! El launcher se actualiza a sí mismo, y solo cuando el jugador lo pide: la lista de versiones
//! (`dist::majestic`) dice qué launcher hay publicado y sus notas; si no es este, la pantalla lo
//! cuenta ([`nueva`]) y «Actualizar» lo baja ([`bajar`]), comprueba su SHA-256 y lo pone en el sitio
//! de este ([`poner`]). El que está en marcha se aparta con otro nombre y se borra al arrancar el
//! nuevo (`backend::remove_replaced_binaries`).
//!
//! Los launchers que se compilan fuera de Actions no saben su commit y no buscan nada.
use crate::backend;
use crate::dist::majestic::{self, KeptLauncher};
use std::path::{Path, PathBuf};

/// El archivo de la Release `majestic-launcher`.
pub const FILE: &str = "MajesticLauncher.exe";
const SHA: &str = "MajesticLauncher.exe.sha256";
/// El commit del que se compiló este launcher (lo pone el workflow).
pub const COMMIT: Option<&str> = option_env!("MAJESTIC_COMMIT");

/// Si `publicado` es otro launcher que el de `propio`.
fn es_otro(publicado: &str, propio: Option<&str>) -> bool {
    let publicado = publicado.to_ascii_lowercase();
    propio
        .map(str::to_ascii_lowercase)
        .filter(|p| p.len() >= 7)
        .is_some_and(|p| !p.starts_with(&publicado) && !publicado.starts_with(&p))
}

/// El launcher publicado, si no es este y este se puede actualizar.
pub fn nueva() -> Option<KeptLauncher> {
    if !cfg!(windows) || !backend::self_update_allowed() {
        return None;
    }
    let publicado = majestic::kept_in(&crate::dist::record_dir())?.launcher?;
    es_otro(&publicado.commit, COMMIT).then_some(publicado)
}

/// El SHA-256 de [`FILE`] en el texto de `sha256sum`.
fn huella(texto: &[u8]) -> Option<String> {
    let texto = std::str::from_utf8(texto).ok()?;
    let hex = texto.split_whitespace().next()?.to_ascii_lowercase();
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

/// Baja el launcher publicado y comprueba que es el de su SHA-256. Devuelve dónde está.
pub fn bajar(nueva: &KeptLauncher, progreso: impl Fn(f32)) -> Result<PathBuf, String> {
    let bases = [majestic::BASE.to_owned()];
    let sha = crate::dist::small_from(&bases, majestic::LAUNCHER, SHA, 4096, |b| {
        huella(b)
            .map(|_| ())
            .ok_or_else(|| format!("{SHA} no se entiende"))
    })?
    .and_then(|b| huella(&b))
    .ok_or("La versión nueva no trae su comprobación: no se ha bajado.")?;
    let carpeta = backend::data_dir().join("actualizacion");
    let _ = std::fs::remove_dir_all(&carpeta);
    std::fs::create_dir_all(&carpeta).map_err(|e| format!("{}: {e}", carpeta.display()))?;
    let destino = carpeta.join(FILE);
    crate::dist::download(
        &bases,
        majestic::LAUNCHER,
        (FILE, &sha, Some(nueva.size)),
        &destino,
        &progreso,
        &|| Ok(()),
    )?;
    Ok(destino)
}

/// Pone el launcher bajado en el sitio de este: al reiniciar se abre ya el nuevo.
pub fn poner(bajado: &Path) -> Result<(), String> {
    let destino = backend::update_target();
    backend::put_launcher(bajado, &destino).map_err(|e| {
        format!(
            "No se pudo poner el launcher nuevo en {}: {e}",
            destino.display()
        )
    })?;
    if let Some(carpeta) = bajado.parent() {
        let _ = std::fs::remove_dir_all(carpeta);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_ofrece_un_launcher_que_no_es_este() {
        let propio = Some("6dc3589fc41b39f22cc1026eee72d95f15819cec");
        assert!(!es_otro("6dc3589", propio));
        assert!(es_otro("fde87b0", propio));
        assert!(!es_otro("fde87b0", None));
        assert!(!es_otro("fde87b0", Some("")));
    }

    #[test]
    fn la_huella_es_la_de_sha256sum() {
        let hex = "ab".repeat(32);
        let texto = format!("{hex}  dist/MajesticLauncher.exe\n");
        assert_eq!(huella(texto.as_bytes()), Some(hex));
        assert_eq!(huella(b"<html>"), None);
    }
}

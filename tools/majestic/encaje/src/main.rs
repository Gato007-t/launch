//! Qué mods nativos encajan en una versión: las mismas reglas que `judge_with_game_loader` de
//! `launcher/src/native_mods/fit.rs`, sobre mods ya desempaquetados (una carpeta por mod con su
//! `horizon-mod.toml`, `uses.json` y `Cargo.toml`). Solo lee esos archivos: nada de los mods se
//! compila ni se ejecuta.
//!
//! `majestic-encaje <surface.json> <build-data/> <commit> <mods/>` escribe una línea JSON por mod:
//! `{"id", "encaja", "porque", "cambios"}`. `porque`: `hecho-para` (para esta versión), `solo-api` o
//! `codigo-del-juego` (encaja), `cambio` (usa cosas que cambiaron), `sin-lista` (no dice qué usa),
//! `motor` (`[[native.module]]`, `[[native.bridge]]` o `[[native.state]]`), `internals` o `invalido`.
use horizon_mod_package::Manifest;
use horizon_mod_package::build_data;
use horizon_mod_package::index::native::has_internals_dependency;
use mod_surface::uses;
use serde_json::json;
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() != 5 {
        eprintln!("uso: majestic-encaje <surface.json> <build-data/> <commit> <mods/>");
        std::process::exit(2);
    }
    let surface = std::fs::read(&a[1]).expect("surface.json");
    let surface = mod_surface::Surface::read(&surface).expect("surface.json válido");
    let game = build_data::game_fingerprints(Path::new(&a[2])).expect("build-data válido");
    let mut dirs: Vec<_> = std::fs::read_dir(&a[4])
        .expect("carpeta de mods")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let id = dir.file_name().unwrap().to_string_lossy().to_string();
        let (encaja, porque, cambios) = juzgar(&dir, &surface, &game, &a[3]);
        println!("{}", json!({"id": id, "encaja": encaja, "porque": porque, "cambios": cambios}));
    }
}

fn juzgar(
    dir: &Path,
    surface: &mod_surface::Surface,
    game: &BTreeMap<String, String>,
    build: &str,
) -> (bool, &'static str, Vec<String>) {
    let no = |porque| (false, porque, Vec::new());
    let Ok(manifest) = Manifest::read_file(&dir.join("horizon-mod.toml")) else {
        return no("invalido");
    };
    let Some(native) = &manifest.native else {
        return no("invalido");
    };
    let made_for = native.horizon.clone();
    if made_for == build {
        return (true, "hecho-para", Vec::new());
    }
    if !native.module.is_empty() || !native.bridge.is_empty() || !native.state.is_empty() {
        return no("motor");
    }
    let cargo: toml::Table = std::fs::read_to_string(dir.join("Cargo.toml"))
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or_default();
    if manifest.internals.is_empty() && has_internals_dependency(&cargo) {
        return no("internals");
    }
    let mut declared = Vec::new();
    for m in &native.mixin {
        declared.push(uses::game_fn_id(&m.target));
    }
    for l in &native.r#loop {
        declared.push(uses::game_loop_id(&l.name));
    }
    for i in &manifest.internals {
        declared.push(uses::game_internal_id(i.kind.as_deref().unwrap_or("any"), &i.path));
    }
    let table = std::fs::read(dir.join(uses::USES_FILE))
        .ok()
        .and_then(|b| uses::UsesTable::read(&b).ok())
        .filter(|t| t.made_for == made_for);
    let Some(table) = table else {
        return no("sin-lista");
    };
    let listed: HashSet<&str> = table.entries.iter().map(|e| e.id.as_str()).collect();
    if declared.iter().any(|d| !listed.contains(d.as_str())) {
        return no("sin-lista");
    }
    let game_code =
        !declared.is_empty() || table.entries.iter().any(|e| uses::is_game_code_id(&e.id));
    let empty = BTreeMap::new();
    match uses::fits_with_game(&table.entries, surface, if game_code { game } else { &empty }) {
        uses::Fit::DoesNotFit(misfits) => {
            let mut cambios: Vec<String> = misfits.iter().map(|m| m.id.clone()).collect();
            cambios.dedup();
            (false, "cambio", cambios)
        }
        uses::Fit::Fits if game_code => (true, "codigo-del-juego", Vec::new()),
        uses::Fit::Fits => (true, "solo-api", Vec::new()),
    }
}

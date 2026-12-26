use super::catalogo::{claves, con_comillas};
use super::*;

const GRAFICOS: &str = include_str!("../../../crates/horizon-client-render/src/graphics.rs");
const PRESETS: &str = include_str!("../../../crates/horizon-client-render/src/graphics_preset.rs");
const OPCIONES: &str = include_str!("../../../crates/horizon-client-render/src/options_file.rs");
const SONIDOS: &str = include_str!("../../../crates/horizon-client-core/src/sound_source.rs");
const EXTRAS: &str = include_str!("../../../crates/horizon-client-render/src/extras.rs");
const PVP: &str = include_str!("../../../crates/horizon-client-render/src/pvp.rs");
const ESQUINAS: &str = include_str!("../../../crates/horizon-mod-vocab/src/client/extras.rs");
const VERSION: &str = include_str!("../../../crates/horizon-core/src/version.rs");

fn v(pares: &[(&str, &str)]) -> Valores {
    pares
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

fn poner(v: &mut Valores, id: &str, valor: &str) {
    ajuste(id).unwrap().poner(v, valor);
}

/// Una actualización de Horizon que quite o cambie de nombre una clave se nota aquí.
#[test]
fn las_claves_son_las_del_juego() {
    for clave in claves() {
        let nombre = &clave[2..];
        let entre = format!("\"{nombre}\"");
        let esta = match &clave[..2] {
            "g." => GRAFICOS.contains(&entre),
            "e." => EXTRAS.contains(&entre) || PVP.contains(&entre),
            _ => match nombre.strip_prefix("soundCategory_") {
                Some(fuente) => SONIDOS.contains(&format!("\"{fuente}\"")),
                None => OPCIONES.contains(&entre),
            },
        };
        assert!(esta, "el juego ya no tiene {clave}");
    }
    assert!(VERSION.contains(&format!("DATA_VERSION: i32 = {VERSION_DATOS};")));
}

/// Y al revés: una opción nueva del juego (al sincronizar con Horizon, por ejemplo) entra también
/// en el launcher, o se apunta aquí por qué no (`tools/majestic/AUDITORIA.md`, regla 4).
#[test]
fn el_launcher_tiene_todas_las_opciones_de_majestic_edition() {
    const FUERA: [&str; 37] = [
        // Los pone el launcher solo, con lo que elige el jugador.
        "g.preset",
        "g.upscalingKept",
        // Nombres viejos, que el juego solo lee para pasarlos a los de ahora.
        "g.entityCullingPrecheck",
        "g.blockEntityCache",
        "g.hdrLighting",
        "g.hdrUiBrightness",
        "e.titleBannerParallax",
        // Lo que el juego apunta para sí mismo.
        "g.hdrFailedStart",
        "g.safeStart",
        "g.watchdogDriver",
        "g.watchdogApi",
        "e.lastShaderPack",
        "e.movedToMods",
        "e.hudPlace",
        "e.musicOff",
        // El paquete de shaders se elige en Mods; sus comprobaciones son para quien los hace.
        "g.pickedShaderPack",
        "g.packShaderChecks",
        // Las llevan los mods oficiales (`extras.rs`, `MOVED_KEYS`): aquí ya no hacen nada.
        "e.fps",
        "e.fpsCorner",
        "e.fpsLows",
        "e.keystrokes",
        "e.keystrokesCorner",
        "e.keystrokesCps",
        "e.minimap",
        "e.minimapCorner",
        "e.minimapSize",
        "e.minimapShape",
        "e.minimapZoom",
        "e.minimapRotate",
        "e.zoom",
        "e.zoomLevel",
        "e.zoomSmooth",
        "e.zoomSensitivity",
        // Herramientas para quien hace mods, y el de macOS (Majestic es de Windows).
        "e.agentControl",
        "e.reproKeys",
        "e.skipModdedSplashesIfVanillaModified",
        "e.macosShiftHotbarScrollFix",
    ];
    // Las que tienen su fila en el launcher (no basta con que las ponga un perfil).
    let puestas: Vec<&str> = AJUSTES
        .iter()
        .flat_map(|a| {
            a.clave
                .archivo()
                .into_iter()
                .chain(a.clave.todas().iter().copied())
        })
        .collect();
    let mut faltan = Vec::new();
    for (letra, codigo, sangrado, pocas) in [
        ("g.", GRAFICOS, 16, 50),
        ("e.", EXTRAS, 16, 30),
        ("e.", PVP, 12, 60),
    ] {
        // Las ramas del `match` que lee el archivo: una por clave, con ese sangrado.
        let inicio = format!("{}\"", " ".repeat(sangrado));
        let del_juego: Vec<String> = codigo
            .lines()
            .filter_map(|l| l.strip_prefix(&inicio))
            .filter_map(|l| l.split_once("\" =>"))
            .map(|(clave, _)| format!("{letra}{clave}"))
            // Valores, no claves (los del césped).
            .filter(|k| !["true", "false", "off", "fast", "fancy"].contains(&&k[2..]))
            .collect();
        assert!(
            del_juego.len() >= pocas,
            "ya no se leen así: {}",
            del_juego.len()
        );
        faltan.extend(
            del_juego
                .into_iter()
                .filter(|k| !FUERA.contains(&k.as_str()) && !puestas.contains(&k.as_str())),
        );
    }
    assert!(faltan.is_empty(), "el launcher no tiene: {faltan:?}");
}

/// Cada ajuste tiene su id (con él se guarda qué fila está abierta) y su clave, una sola vez.
#[test]
fn ni_ids_ni_claves_repetidos() {
    let mut ids = std::collections::BTreeSet::new();
    let mut claves = std::collections::BTreeSet::new();
    for a in AJUSTES {
        assert!(ids.insert(a.id), "{} está dos veces", a.id);
        if let Some(clave) = a.clave.archivo() {
            assert!(claves.insert(clave), "{clave} está dos veces");
        }
    }
}

/// Los valores con nombre de los archivos de Majestic Edition también existen en el juego.
#[test]
fn los_valores_con_nombre_son_los_del_juego() {
    for a in AJUSTES {
        let (Clave::Una(clave), Control::Lista(valores)) = (a.clave, a.control) else {
            continue;
        };
        let donde: &[&str] = match &clave[..2] {
            "g." => &[GRAFICOS],
            "e." => &[EXTRAS, PVP, ESQUINAS],
            _ => continue,
        };
        for (valor, _) in valores {
            assert!(
                valor.parse::<f64>().is_ok()
                    || donde.iter().any(|d| d.contains(&format!("\"{valor}\""))),
                "{}: el juego no conoce {valor}",
                a.id
            );
        }
        assert!(
            valores.iter().any(|(x, _)| *x == a.defecto),
            "{}: lo de fábrica no está en la lista",
            a.id
        );
    }
}

/// La tabla de los perfiles es la de `graphics_preset.rs`.
#[test]
fn los_perfiles_ponen_lo_mismo_que_el_juego() {
    // Como nombres, no como textos: la prueba de los idiomas buscaría su traducción.
    let nombres = [
        stringify!(FullPerformance),
        stringify!(Performance),
        stringify!(Balanced),
        stringify!(Quality),
        stringify!(Ultra),
    ];
    let campos = [
        "render_distance",
        "simulation_distance",
        "clouds",
        "particles",
        "entity_shadows",
        "biome_blend",
        "mipmap_levels",
        "entity_distance",
        "cutout_leaves",
        "weather_radius",
        "lod_distance",
        "opaque_ice",
        "dither_cutout_mips",
    ];
    for (nombre, (_, fila)) in nombres.iter().zip(super::perfiles::TABLA) {
        let desde = PRESETS
            .find(&format!("Preset::{nombre} => Table {{"))
            .unwrap_or_else(|| panic!("el juego ya no tiene el preset {nombre}"));
        let tabla = &PRESETS[desde..];
        let tabla = &tabla[..tabla.find("},").unwrap()];
        for (campo, valor) in campos.iter().zip(fila) {
            let linea = tabla
                .lines()
                .find_map(|l| l.trim().strip_prefix(&format!("{campo}: ")))
                .unwrap_or_else(|| panic!("{nombre} ya no tiene {campo}"));
            let suyo = linea.trim_end_matches(',').trim_matches('"');
            assert!(
                iguales(suyo, valor),
                "{nombre}.{campo}: {suyo} y no {valor}"
            );
        }
    }
}

#[test]
fn lo_de_fabrica_de_cada_ajuste_se_puede_elegir() {
    let nada = Valores::new();
    let mut ids = std::collections::HashSet::new();
    for a in AJUSTES {
        assert!(ids.insert(a.id), "{} está dos veces", a.id);
        assert!(a.de_fabrica(&nada), "{}", a.id);
        if let Control::Barra(b) = a.control {
            let visto = b.de(a.defecto).unwrap();
            assert!((b.min..=b.max).contains(&visto), "{}: {visto}", a.id);
            assert!(
                iguales(&b.a(visto), a.defecto),
                "{}: {} y no {}",
                a.id,
                b.a(visto),
                a.defecto
            );
        }
    }
    for p in &DE_FABRICA {
        let mut v = Valores::new();
        p.poner(&mut v);
        assert!(p.puesto(&v), "{}", p.id);
        for clave in v.keys() {
            assert!(conocida(clave), "{}: {clave}", p.id);
        }
    }
}

/// El fallo del dueño: MSAA ×4 y luego quitarlo dejaba el juego sin DLSS.
#[test]
fn el_msaa_devuelve_el_dlss_al_quitarlo() {
    let mut x = v(&[("g.upscaler", "dlss"), ("g.upscaling", "performance")]);
    poner(&mut x, "bordes", "msaa");
    assert_eq!(x["g.upscaling"], "native");
    assert_eq!(ajuste("bordes").unwrap().leer(&x), "msaa");
    poner(&mut x, "bordes", "no");
    assert_eq!(x["g.upscaling"], "performance");
    assert_eq!(x["g.msaa4x"], "false");
    assert!(!x.contains_key("g.upscalingKept"));
    // Elegir el DLSS o un reescalado quita el MSAA.
    poner(&mut x, "bordes", "msaa");
    poner(&mut x, "reescalador", "dlss");
    assert_eq!(
        (x["g.msaa4x"].as_str(), x["g.upscaling"].as_str()),
        ("false", "performance")
    );
}

#[test]
fn el_dlss_pide_vulkan_y_el_reescalado_sin_dlss_enciende_el_taa() {
    let mut x = v(&[("g.graphicsApi", "dx12")]);
    poner(&mut x, "frame-generation", "dlss-x2");
    assert_eq!(x["g.graphicsApi"], "vulkan");
    let mut x = Valores::new();
    poner(&mut x, "escala", "quality");
    assert_eq!(ajuste("bordes").unwrap().leer(&x), "taa");
}

#[test]
fn se_escribe_en_los_archivos_del_juego_sin_tocar_lo_demas() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    std::fs::write(
        home.join("options.txt"),
        "version:5141\nfov:0.0\nrenderClouds:\"true\"\nkey_key.jump:key.keyboard.space\n",
    )
    .unwrap();
    escribir_carpeta(
        home,
        &v(&[
            ("o.fov", "0.5"),
            ("o.renderClouds", "fast"),
            ("o.maxFps", "260"),
            ("g.upscaler", "dlss"),
            ("e.fullbright", "true"),
        ]),
    )
    .unwrap();
    assert_eq!(
        std::fs::read_to_string(home.join("options.txt")).unwrap(),
        "version:5141\nfov:0.5\nrenderClouds:\"fast\"\nkey_key.jump:key.keyboard.space\nmaxFps:260\n"
    );
    assert_eq!(
        std::fs::read_to_string(home.join("horizon-graphics.txt")).unwrap(),
        "upscaler:dlss\n"
    );
    let leido = leer_carpeta(home);
    assert_eq!(leido["o.renderClouds"], "fast");
    assert_eq!(leido["e.fullbright"], "true");
    assert!(!leido.contains_key("o.key_key.jump"));
    // Un `options.txt` nuevo lleva la versión: sin ella el juego lo convertiría.
    let otra = dir.path().join("otra");
    escribir_carpeta(&otra, &v(&[("o.maxFps", "240")])).unwrap();
    assert_eq!(
        std::fs::read_to_string(otra.join("options.txt")).unwrap(),
        "version:5141\nmaxFps:240\n"
    );
    assert!(con_comillas("o.renderClouds") && !con_comillas("o.lang"));
}

/// La global llega al juego, y lo que se cambia dentro del juego llega a la global.
#[test]
fn la_global_y_el_juego_se_siguen_el_uno_al_otro() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("a");
    let mut g = Guardado {
        sembrado: true,
        ..Default::default()
    };
    g.poner(None, ajuste("distancia").unwrap(), "20").unwrap();
    g.poner(None, ajuste("max-fps").unwrap(), "260").unwrap();
    g.aplicar("a", &home, false).unwrap();
    assert_eq!(leer_carpeta(&home)["o.renderDistance"], "20");

    // Dentro del juego: la distancia, a 10. Y en el launcher, los FPS a 120.
    escribir_carpeta(&home, &v(&[("o.renderDistance", "10"), ("o.fov", "0.0")])).unwrap();
    g.poner(None, ajuste("max-fps").unwrap(), "120").unwrap();
    g.aplicar("a", &home, false).unwrap();
    assert_eq!(g.global["o.renderDistance"], "10");
    let leido = leer_carpeta(&home);
    assert_eq!(
        (
            leido["o.renderDistance"].as_str(),
            leido["o.maxFps"].as_str()
        ),
        ("10", "120")
    );
    // El campo de visión de fábrica, que nadie tocó, no se apunta.
    assert!(!g.global.contains_key("o.fov"));

    // Si cambian los dos, manda el launcher.
    escribir_carpeta(&home, &v(&[("o.renderDistance", "8")])).unwrap();
    g.poner(None, ajuste("distancia").unwrap(), "32").unwrap();
    g.aplicar("a", &home, false).unwrap();
    assert_eq!(leer_carpeta(&home)["o.renderDistance"], "32");

    // Otra instancia que sigue la global recibe lo mismo.
    let otra = dir.path().join("b");
    g.aplicar("b", &otra, false).unwrap();
    assert_eq!(leer_carpeta(&otra)["o.renderDistance"], "32");
}

#[test]
fn la_propia_no_toca_la_global() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("mia");
    let mut g = Guardado {
        sembrado: true,
        global: v(&[("o.renderDistance", "12"), ("l.ritmo", "auto")]),
        ..Default::default()
    };
    g.aplicar("mia", &home, false).unwrap();
    g.propias.insert("mia".into(), v(&[("l.ritmo", "auto")]));
    let quien = Some(("mia", home.as_path()));
    g.poner(quien, ajuste("distancia").unwrap(), "30").unwrap();
    g.poner(quien, ajuste("memoria").unwrap(), "fast").unwrap();
    assert_eq!(g.global["o.renderDistance"], "12");
    assert_eq!(leer_carpeta(&home)["o.renderDistance"], "30");
    assert_eq!(g.del_launcher("mia", "l.ritmo"), Some("fast"));
    assert_eq!(g.del_launcher("otra", "l.ritmo"), Some("auto"));
    // Y al abrir no se le escribe la global encima.
    g.aplicar("mia", &home, false).unwrap();
    assert_eq!(g.valores(quien)["o.renderDistance"], "30");
}

#[test]
fn el_minecraft_de_java_solo_recibe_lo_suyo() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("java");
    let mut g = Guardado {
        sembrado: true,
        global: v(&[
            ("o.renderDistance", "48"),
            ("g.upscaler", "dlss"),
            ("l.memoria", "6144"),
        ]),
        ..Default::default()
    };
    g.aplicar("java", &home, true).unwrap();
    assert!(!home.join("options.txt").exists());
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("options.txt"), "version:3955\nrenderDistance:8\n").unwrap();
    g.aplicar("java", &home, true).unwrap();
    assert_eq!(leer_carpeta(&home)["o.renderDistance"], "32");
    assert!(!home.join("horizon-graphics.txt").exists());
    assert_eq!(g.memoria_java("java", None), Some(6144));
    assert_eq!(g.memoria_java("java", Some(8192)), Some(8192));
    // Que allí se quede en 32 no cambia la global.
    g.aplicar("java", &home, true).unwrap();
    assert_eq!(g.global["o.renderDistance"], "48");
}

/// Quien llega con lo de fábrica recibe lo que da fotogramas sin tocar la imagen; lo que ya había
/// cambiado se queda como estaba.
/// La primera vez, un ordenador flojo recibe los gráficos ligeros del juego si nadie eligió otros.
#[test]
fn se_sabe_si_el_jugador_ya_eligio() {
    let mut g = Guardado::default();
    g.sembrar(&[], None);
    assert!(g.sin_elegir());
    for (clave, valor) in [
        ("l.memoria", "4096"),
        ("o.lang", "es_mx"),
        ("o.renderDistance", "12"),
    ] {
        g.global.insert(clave.into(), valor.into());
        assert!(g.sin_elegir(), "{clave} no elige gráficos");
    }
    g.global.insert("o.renderDistance".into(), "20".into());
    assert!(!g.sin_elegir());
    let mut g = Guardado::default();
    DE_FABRICA[0].poner(&mut g.global);
    assert!(!g.sin_elegir());
}

#[test]
fn al_empezar_solo_cambia_lo_que_nadie_toco() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("a");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(
        home.join("options.txt"),
        "version:5141\nmaxFps:120\nrenderDistance:14\n",
    )
    .unwrap();
    std::fs::write(
        home.join("horizon-graphics.txt"),
        "gpuCulling:true\nentityCulling:off\n",
    )
    .unwrap();
    let a = crate::instances::Instance {
        id: "a".into(),
        name: "a".into(),
        kind: crate::instances::Kind::Own,
        work: home.clone(),
        home: home.clone(),
        icon: None,
        group: None,
        version: None,
        channel: Default::default(),
        held: Default::default(),
        played: Default::default(),
        last_played: None,
        launch: Default::default(),
        java: None,
        native_profile: Default::default(),
    };
    let mut g = Guardado::default();
    g.sembrar(std::slice::from_ref(&a), Some("a"));
    g.aplicar("a", &home, false).unwrap();
    let leido = leer_carpeta(&home);
    for (clave, valor) in [
        ("o.maxFps", "260"),
        ("o.renderDistance", "14"),
        ("g.gpuCulling", "true"),
        ("g.entityCulling", "async"),
        ("g.particleCulling", "async"),
        ("g.parallelTick", "auto"),
        ("g.leafCulling", "hidden"),
    ] {
        assert_eq!(leido[clave], valor, "{clave}");
    }
    // Una sola vez: si después lo quita, se queda quitado.
    g.poner(None, ajuste("max-fps").unwrap(), "120").unwrap();
    g.sembrar(std::slice::from_ref(&a), Some("a"));
    assert_eq!(g.global["o.maxFps"], "120");
}

/// Quien ya recibió los de antes recibe el nuevo una vez, si no lo había cambiado, y nada más.
#[test]
fn lo_que_se_da_de_entrada_despues_llega_una_vez() {
    let mut g: Guardado = serde_json::from_str(
        r#"{"sembrado":true,"global":{"o.maxFps":"120","g.leafCulling":"off"}}"#,
    )
    .unwrap();
    g.sembrar(&[], None);
    assert_eq!(g.global["g.leafCulling"], "hidden");
    assert_eq!(g.global["o.maxFps"], "120");
    assert!(!g.global.contains_key("g.gpuCulling"));
    g.global.insert("g.leafCulling".into(), "off".into());
    g.sembrar(&[], None);
    assert_eq!(g.global["g.leafCulling"], "off");
    let mut suyo = Guardado {
        sembrado: true,
        global: v(&[("g.leafCulling", "solid")]),
        ..Default::default()
    };
    suyo.sembrar(&[], None);
    assert_eq!(suyo.global["g.leafCulling"], "solid");
}

#[test]
fn se_guarda_y_se_vuelve_a_leer() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("x").join(ARCHIVO);
    let mut g = Guardado::default();
    g.global = v(&[("o.maxFps", "240")]);
    g.perfiles.push(Perfil::de(" Mío ", &g.global));
    g.guardar_en(&ruta).unwrap();
    assert_eq!(Guardado::cargar_de(&ruta), g);
    assert_eq!(g.perfiles[0].nombre, "Mío");
    std::fs::write(&ruta, "{roto").unwrap();
    assert_eq!(Guardado::cargar_de(&ruta), Guardado::default());
}

/// Para comprobarlo con el juego de verdad (tools/majestic/AUDITORIA.md, C): pone cada perfil de
/// fábrica en su carpeta de `MAJESTIC_PRUEBA_PERFILES`, con lo que hay que leer luego en el juego.
/// `todo-primero` y `todo-ultimo` llevan cada ajuste cambiado, con su primer y su último valor.
#[test]
#[ignore = "necesita MAJESTIC_PRUEBA_PERFILES"]
fn escribe_los_perfiles_para_el_juego() {
    let raiz = std::path::PathBuf::from(std::env::var_os("MAJESTIC_PRUEBA_PERFILES").unwrap());
    let escribir = |id: &str, valores: Valores| {
        let home = raiz.join(id);
        std::fs::create_dir_all(&home).unwrap();
        let mut g = Guardado {
            global: valores,
            ..Guardado::default()
        };
        g.aplicar("horizon", &home, false).unwrap();
        let pedido = serde_json::to_string_pretty(&g.global).unwrap();
        std::fs::write(raiz.join(format!("{id}.json")), pedido).unwrap();
    };
    for p in &DE_FABRICA {
        let mut v = Valores::new();
        p.poner(&mut v);
        escribir(p.id, v);
    }
    for (id, ultimo) in [("todo-primero", false), ("todo-ultimo", true)] {
        let mut v = Valores::new();
        de_serie_todo(&mut v);
        for a in AJUSTES {
            let otros: Vec<String> = match a.control {
                Control::Interruptor => vec!["true".into(), "false".into()],
                Control::Lista(l) => l.iter().map(|(x, _)| x.to_string()).collect(),
                Control::Barra(b) => vec![b.a(b.min), b.a(b.max)],
                Control::Texto | Control::Ram => continue,
            };
            let mut otros = otros.into_iter().filter(|x| !iguales(x, a.defecto));
            let otro = if ultimo { otros.last() } else { otros.next() };
            a.poner(&mut v, &otro.unwrap());
        }
        escribir(id, v);
    }
}

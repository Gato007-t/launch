//! Los perfiles: un grupo de ajustes que se pone de una vez. Los cinco primeros son los del juego
//! (`horizon-client-render/src/graphics_preset.rs`, la misma tabla: lo comprueba una prueba), y los
//! otros combinan uno con el DLSS o con el menor retraso. El jugador guarda además los suyos.
use super::Valores;
use serde::{Deserialize, Serialize};

/// Un perfil del jugador.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Perfil {
    pub nombre: String,
    pub valores: Valores,
}

/// Un perfil de fábrica.
pub struct DeFabrica {
    pub id: &'static str,
    pub icono: &'static str,
    pub nombre: &'static str,
    pub detalle: &'static str,
    /// La fila de la tabla del juego de la que sale.
    base: usize,
    /// Lo que cambia sobre ella.
    ademas: &'static [(&'static str, &'static str)],
}

/// Las filas de `graphics_preset.rs`: el nombre del preset y lo que pone.
pub(super) const TABLA: [(&str, [&str; 13]); 5] = [
    (
        "full_performance",
        [
            "6", "5", "false", "2", "false", "0", "0", "0.5", "false", "3", "0", "true", "false",
        ],
    ),
    (
        "performance",
        [
            "8", "6", "false", "2", "false", "0", "0", "0.5", "false", "3", "0", "false", "false",
        ],
    ),
    (
        "balanced",
        [
            "12", "8", "fast", "1", "true", "1", "2", "0.75", "true", "5", "0", "false", "false",
        ],
    ),
    (
        "quality",
        [
            "16", "12", "true", "0", "true", "2", "4", "1.0", "true", "10", "64", "false", "false",
        ],
    ),
    (
        "ultra",
        [
            "24", "12", "true", "0", "true", "3", "4", "1.5", "true", "10", "128", "false", "true",
        ],
    ),
];

/// Las columnas de [`TABLA`].
const COLUMNAS: [&str; 13] = [
    "o.renderDistance",
    "o.simulationDistance",
    "o.renderClouds",
    "o.particles",
    "o.entityShadows",
    "o.biomeBlendRadius",
    "o.mipmapLevels",
    "o.entityDistanceScaling",
    "o.cutoutLeaves",
    "o.weatherRadius",
    "g.lodDistance",
    "g.opaqueIce",
    "g.ditherCutoutMips",
];

/// Lo que ponen todos los presets del juego: lo que ahorra sin cambiar la imagen.
const SIEMPRE: [(&str, &str); 18] = [
    ("o.graphicsPreset", "custom"),
    ("g.caveCulling", "true"),
    ("g.gpuCulling", "auto"),
    ("g.entityCulling", "async"),
    ("g.particleCulling", "async"),
    ("g.blockEntityCacheShulkerBoxes", "true"),
    ("g.blockEntityCacheSigns", "true"),
    ("g.blockEntityCacheDecoratedPots", "true"),
    ("g.blockEntityCacheBells", "true"),
    ("g.blockEntityCacheChests", "true"),
    ("g.blockEntityCacheBanners", "true"),
    ("g.blockEntityCacheCopperGolemStatues", "true"),
    ("g.chunkUpdates", "0"),
    ("g.uploadBudgetKiB", "0"),
    ("g.sky", "true"),
    ("g.fog", "true"),
    ("g.weather", "true"),
    ("g.animatedTextures", "true"),
];

/// Los de Majestic añaden a todos lo que da FPS sin tocar la imagen y no ponía el juego: el mundo
/// en varios hilos donde sea más rápido, y sin el tope de 120 FPS.
const MAJESTIC: [(&str, &str); 2] = [("g.parallelTick", "auto"), ("o.maxFps", "260")];

/// Lo que recibe un jugador que nunca tocó estos ajustes ([`super::Guardado::sembrar`]): los
/// fotogramas que el juego deja sin usar de fábrica, sin cambiar la imagen. El tope de 120 FPS deja
/// a la mitad una pantalla de 240 Hz (con VSync, el tope ya es la pantalla), y lo demás se decide
/// solo mientras se juega: se queda puesto únicamente donde va más rápido. Los nuevos, al final: a
/// quien ya recibió los de antes le llegan esos ([`super::Guardado::entrada`]).
pub(super) const DE_ENTRADA: [(&str, &str); 6] = [
    ("g.gpuCulling", "auto"),
    ("g.entityCulling", "async"),
    ("g.particleCulling", "async"),
    ("g.parallelTick", "auto"),
    ("o.maxFps", "260"),
    // Las caras de dentro de un árbol, que por fuera no se ven: con shaders cada una se ilumina.
    ("g.leafCulling", "hidden"),
];

pub const DE_FABRICA: [DeFabrica; 8] = [
    DeFabrica {
        id: "rtx-shaders",
        icono: "estrella",
        nombre: "RTX con shaders",
        detalle: "DLSS Rendimiento y Frame Generation ×2, para shaders pesados en una GeForce RTX.",
        base: 2,
        ademas: &[
            ("g.upscaler", "dlss"),
            ("g.upscaling", "performance"),
            ("g.frameGeneration", "dlss-x2"),
            ("g.fxaa", "false"),
            ("g.taa", "false"),
            ("g.msaa4x", "false"),
            ("g.graphicsApi", "vulkan"),
            ("g.resolutionScale", "100"),
            ("g.dynamicResolution", "false"),
            ("g.shadowCache", "true"),
            ("o.enableVsync", "false"),
        ],
    },
    DeFabrica {
        id: "rtx",
        icono: "rayo",
        nombre: "RTX al máximo",
        detalle: "Calidad alta con DLSS Calidad y Frame Generation ×2, sin shaders.",
        base: 3,
        ademas: &[
            ("g.upscaler", "dlss"),
            ("g.upscaling", "quality"),
            ("g.frameGeneration", "dlss-x2"),
            ("g.fxaa", "false"),
            ("g.taa", "false"),
            ("g.msaa4x", "false"),
            ("g.graphicsApi", "vulkan"),
            ("g.resolutionScale", "100"),
            ("g.dynamicResolution", "false"),
            ("o.enableVsync", "false"),
        ],
    },
    DeFabrica {
        id: "competitivo",
        icono: "flecha",
        nombre: "Competitivo",
        detalle: "El menor retraso: sin sincronización ni fotogramas generados, y todos los FPS.",
        base: 1,
        ademas: &[
            ("o.enableVsync", "false"),
            ("g.presentMode", "immediate"),
            ("g.framePacing", "precise"),
            ("g.frameGeneration", "off"),
            ("g.msaa4x", "false"),
            ("g.taa", "false"),
            ("g.fxaa", "false"),
            ("g.upscaling", "native"),
            ("g.dynamicResolution", "false"),
            ("o.chunkSectionFadeInTime", "0.0"),
            ("o.vignette", "false"),
        ],
    },
    DeFabrica {
        id: "minimo",
        icono: "barras",
        nombre: "Máximo rendimiento",
        detalle: "Para PCs flojos: lo justo para jugar con los más FPS posibles.",
        base: 0,
        ademas: &[
            ("g.msaa4x", "false"),
            ("g.taa", "false"),
            ("g.fxaa", "false"),
            ("g.leafCulling", "solid"),
            ("g.simpleDistantMobs", "24"),
            ("g.simpleDistantDecorations", "16"),
            ("g.simpleDistantChunks", "8"),
        ],
    },
    DeFabrica {
        id: "rendimiento",
        icono: "rayo",
        nombre: "Rendimiento",
        detalle: "8 chunks y sin adornos.",
        base: 1,
        ademas: &[],
    },
    DeFabrica {
        id: "equilibrado",
        icono: "check",
        nombre: "Equilibrado",
        detalle: "12 chunks y una imagen cuidada.",
        base: 2,
        ademas: &[],
    },
    DeFabrica {
        id: "calidad",
        icono: "ojo",
        nombre: "Calidad",
        detalle: "16 chunks y terreno lejano hasta 64.",
        base: 3,
        ademas: &[],
    },
    DeFabrica {
        id: "ultra",
        icono: "estrella",
        nombre: "Ultra",
        detalle: "24 chunks y terreno lejano hasta 128.",
        base: 4,
        ademas: &[],
    },
];

impl DeFabrica {
    pub fn valores(&self) -> Valores {
        let (preset, fila) = &TABLA[self.base];
        let de_la_tabla = COLUMNAS.iter().copied().zip(fila.iter().copied());
        let mut v: Valores = SIEMPRE
            .into_iter()
            .chain(MAJESTIC)
            .chain(de_la_tabla)
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        v.insert("g.preset".into(), preset.to_string());
        for (k, x) in self.ademas {
            v.insert(k.to_string(), x.to_string());
            // Lo que cambia algo de la tabla ya no es el preset del juego.
            if del_preset(k) {
                v.insert("g.preset".into(), "custom".into());
            }
        }
        v
    }

    /// Si `v` lleva puesto este perfil entero.
    pub fn puesto(&self, v: &Valores) -> bool {
        self.valores()
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "g.preset" | "o.graphicsPreset"))
            .all(|(k, x)| v.get(k).is_some_and(|y| super::iguales(x, y)))
    }

    /// Pone el perfil sobre `v`.
    pub fn poner(&self, v: &mut Valores) {
        v.extend(self.valores());
        v.remove("g.upscalingKept");
    }
}

pub fn de_fabrica(id: &str) -> Option<&'static DeFabrica> {
    DE_FABRICA.iter().find(|p| p.id == id)
}

impl Perfil {
    /// Lo que hay ahora, con un nombre.
    pub fn de(nombre: &str, v: &Valores) -> Self {
        Self {
            nombre: nombre.trim().to_string(),
            valores: v.clone(),
        }
    }
}

/// Si el preset del juego pone esa clave: cambiarla lo deja en «Custom».
pub(super) fn del_preset(clave: &str) -> bool {
    COLUMNAS.contains(&clave) || SIEMPRE.iter().any(|(k, _)| *k == clave)
}

/// Las claves de los perfiles que no tienen su ajuste en la pantalla.
pub(super) fn claves() -> impl Iterator<Item = &'static str> {
    COLUMNAS
        .into_iter()
        .chain(SIEMPRE.into_iter().map(|(k, _)| k))
        .chain(MAJESTIC.into_iter().map(|(k, _)| k))
        .filter(|k| !k.is_empty())
}

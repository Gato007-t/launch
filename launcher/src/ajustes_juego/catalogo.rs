//! Los ajustes del juego que se ven en el launcher: su nombre, qué hacen, dónde se guardan y qué
//! valores tienen. Los nombres de las claves y de los valores son los del juego
//! (`horizon-client-render`: `options_file.rs`, `graphics.rs`, `extras.rs`); las pruebas miran que
//! sigan ahí, para que una actualización de Horizon que cambie uno se note.
use super::Valores;
use std::collections::BTreeSet;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seccion {
    Video,
    Nitidez,
    Calidad,
    Rendimiento,
    Hdr,
    Sonido,
    Controles,
    Juego,
    Memoria,
}

/// Las secciones: icono, nombre y de qué van.
pub const SECCIONES: [(Seccion, &str, &str, &str); 9] = [
    (
        Seccion::Video,
        "cuadrado",
        "Pantalla y FPS",
        "La ventana, los FPS y cómo llegan los fotogramas a tu pantalla.",
    ),
    (
        Seccion::Nitidez,
        "rayo",
        "DLSS y suavizado",
        "Resolución, DLSS, Frame Generation y bordes.",
    ),
    (
        Seccion::Calidad,
        "ojo",
        "Calidad",
        "Lo que se ve: distancia, cielo, luz, plantas y texturas.",
    ),
    (
        Seccion::Rendimiento,
        "barras",
        "Rendimiento",
        "Cómo trabaja el motor. Casi nada de esto cambia la imagen.",
    ),
    (Seccion::Hdr, "estrella", "HDR", "Para pantallas HDR."),
    (
        Seccion::Sonido,
        "campana",
        "Sonido",
        "El volumen de cada cosa.",
    ),
    (
        Seccion::Controles,
        "flecha",
        "Controles",
        "El ratón y cómo te mueves.",
    ),
    (
        Seccion::Juego,
        "engranaje",
        "Juego e interfaz",
        "Idioma, chat y menús.",
    ),
    (
        Seccion::Memoria,
        "paquete",
        "Memoria y arranque",
        "La RAM y las órdenes con las que se abre el juego.",
    ),
];

/// Cuánto se nota en los FPS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impacto {
    Nada,
    Bajo,
    Medio,
    Alto,
    /// Da FPS sin cambiar la imagen.
    Ayuda,
}

/// Dónde se guarda un ajuste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clave {
    /// Una clave de un archivo del juego o del launcher.
    Una(&'static str),
    /// Suavizado de bordes: `fxaa`, `taa` y `msaa4x`, que se excluyen.
    Bordes,
    /// La ventana: `fullscreen` y `exclusiveFullscreen`.
    Ventana,
}

impl Clave {
    /// La clave, si es una sola.
    pub fn archivo(self) -> Option<&'static str> {
        match self {
            Clave::Una(c) => Some(c),
            _ => None,
        }
    }

    fn todas(self) -> &'static [&'static str] {
        match self {
            Clave::Una(_) => &[],
            Clave::Bordes => &["g.fxaa", "g.taa", "g.msaa4x"],
            Clave::Ventana => &["o.fullscreen", "o.exclusiveFullscreen"],
        }
    }
}

/// Una barra: lo que se ve (`min..=max`, de `paso` en `paso`) y cómo se dice y se guarda.
#[derive(Clone, Copy, Debug)]
pub struct Barra {
    pub min: f64,
    pub max: f64,
    pub paso: f64,
    /// Lo que se guarda es `(visto - resta) / escala`.
    resta: f64,
    escala: f64,
    decimales: bool,
    decir: fn(f64) -> String,
}

impl Barra {
    /// La de la RAM del Minecraft de Java: hasta la del ordenador, de 512 en 512 MB.
    pub fn ram(total_mb: u32) -> Self {
        enteros(1024., (total_mb as f64).max(2048.), 512., |v| {
            format!("{:.1} GB", v / 1024.)
        })
    }

    pub fn decir(&self, visto: f64) -> String {
        (self.decir)(visto)
    }

    /// El valor de la barra que hay guardado.
    pub fn de(&self, guardado: &str) -> Option<f64> {
        let v = guardado.parse::<f64>().ok().filter(|v| v.is_finite())?;
        Some(v * self.escala + self.resta)
    }

    /// Cómo se guarda `visto`, al paso más cercano.
    pub fn a(&self, visto: f64) -> String {
        let pasos = ((visto - self.min) / self.paso).round();
        let visto = (self.min + pasos * self.paso).clamp(self.min, self.max);
        let v = (visto - self.resta) / self.escala;
        if self.decimales {
            // Java escribe `0.5` y `1.0`.
            let texto = format!("{:.4}", v);
            let texto = texto.trim_end_matches('0');
            if texto.ends_with('.') {
                format!("{texto}0")
            } else {
                texto.to_string()
            }
        } else {
            format!("{}", v.round() as i64)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Control {
    Interruptor,
    /// `(valor, nombre)`.
    Lista(&'static [(&'static str, &'static str)]),
    Barra(Barra),
    /// Texto libre (los argumentos).
    Texto,
    /// La RAM del Minecraft de Java, en MiB, hasta la del ordenador.
    Ram,
}

#[derive(Clone, Copy, Debug)]
pub struct Ajuste {
    pub id: &'static str,
    pub seccion: Seccion,
    pub grupo: &'static str,
    pub nombre: &'static str,
    pub detalle: &'static str,
    pub clave: Clave,
    pub control: Control,
    /// Lo de fábrica del juego, como se guarda.
    pub defecto: &'static str,
    pub impacto: Impacto,
}

impl Ajuste {
    /// Lo que tiene en `v`, o lo de fábrica.
    pub fn leer(&self, v: &Valores) -> String {
        let en = |clave: &str| v.get(clave).is_some_and(|x| x == "true");
        match self.clave {
            Clave::Una(clave) => {
                let guardado = v.get(clave).map(String::as_str).unwrap_or(self.defecto);
                match self.control {
                    // Un valor que ya no existe se ve como el de fábrica, que es lo que juega.
                    Control::Lista(l) => l
                        .iter()
                        .find(|(x, _)| super::iguales(x, guardado))
                        .map_or(self.defecto, |(x, _)| x)
                        .to_string(),
                    _ => guardado.to_string(),
                }
            }
            Clave::Bordes => if en("g.msaa4x") {
                "msaa"
            } else if en("g.taa") {
                "taa"
            } else if en("g.fxaa") {
                "fxaa"
            } else {
                "no"
            }
            .into(),
            Clave::Ventana => if !en("o.fullscreen") {
                "ventana"
            } else if en("o.exclusiveFullscreen") {
                "exclusiva"
            } else {
                "sin-bordes"
            }
            .into(),
        }
    }

    /// Si no se ha tocado (lo de fábrica).
    pub fn de_fabrica(&self, v: &Valores) -> bool {
        super::iguales(&self.leer(v), self.defecto)
    }

    /// Pone `valor` y lo que va con él, como los botones del juego (`graphics_ui.rs`): el MSAA quita
    /// el DLSS mientras está puesto y lo devuelve al quitarlo, elegir un reescalado lo enciende…
    pub fn poner(&self, v: &mut Valores, valor: &str) {
        let mut pon = |clave: &str, valor: &str| {
            v.insert(clave.to_string(), valor.to_string());
        };
        match self.clave {
            Clave::Una("g.upscaler") => {
                pon("g.upscaler", valor);
                if valor == "dlss" {
                    pon("g.msaa4x", "false");
                    con_vulkan(v);
                }
                reescalado(v);
            }
            Clave::Una("g.upscaling") => {
                pon("g.upscaling", valor);
                v.remove("g.upscalingKept");
                if valor != "native" {
                    let dlss = v.get("g.upscaler").is_some_and(|u| u == "dlss");
                    v.insert("g.msaa4x".into(), "false".into());
                    if !dlss {
                        v.insert("g.taa".into(), "true".into());
                        v.insert("g.fxaa".into(), "false".into());
                    }
                }
            }
            Clave::Una("g.frameGeneration") => {
                pon("g.frameGeneration", valor);
                if valor.starts_with("dlss") {
                    con_vulkan(v);
                }
            }
            Clave::Una(clave) => pon(clave, valor),
            Clave::Bordes => {
                pon("g.fxaa", si(valor == "fxaa"));
                pon("g.taa", si(valor == "taa"));
                pon("g.msaa4x", si(valor == "msaa"));
                reescalado(v);
            }
            Clave::Ventana => {
                pon("o.fullscreen", si(valor != "ventana"));
                if valor != "ventana" {
                    pon("o.exclusiveFullscreen", si(valor == "exclusiva"));
                }
            }
        }
        if let Clave::Una(clave) = self.clave {
            if super::perfiles::del_preset(clave) {
                v.insert("g.preset".into(), "custom".into());
            }
        }
    }
}

fn si(b: bool) -> &'static str {
    if b {
        "true"
    } else {
        "false"
    }
}

/// El DLSS arranca con Vulkan: con DirectX u OpenGL puestos a mano no aparecería.
fn con_vulkan(v: &mut Valores) {
    if v.get("g.graphicsApi")
        .is_some_and(|a| a != "auto" && a != "vulkan")
    {
        v.insert("g.graphicsApi".into(), "vulkan".into());
        v.insert("o.preferredGraphicsBackend".into(), "vulkan".into());
    }
}

/// `Graphics::settle_upscaling`: sin DLSS ni TAA (o con MSAA) la escala se guarda aparte, y vuelve
/// cuando se puede usar.
fn reescalado(v: &mut Valores) {
    let es = |clave: &str, valor: &str| v.get(clave).is_some_and(|x| x == valor);
    let puede = !es("g.msaa4x", "true") && (es("g.taa", "true") || es("g.upscaler", "dlss"));
    let ahora = v.get("g.upscaling").filter(|u| *u != "native").cloned();
    match (puede, ahora) {
        (false, Some(escala)) => {
            v.insert("g.upscalingKept".into(), escala);
            v.insert("g.upscaling".into(), "native".into());
        }
        (true, None) => {
            if let Some(escala) = v.remove("g.upscalingKept") {
                v.insert("g.upscaling".into(), escala);
            }
        }
        _ => {}
    }
}

/// Deja en `v` lo de fábrica del juego en todos los ajustes.
pub fn de_serie_todo(v: &mut Valores) {
    v.clear();
    for a in AJUSTES {
        a.poner(v, a.defecto);
    }
    v.insert("g.preset".into(), "custom".into());
    v.remove("g.upscalingKept");
}

/// El ajuste con ese id.
pub fn ajuste(id: &str) -> Option<&'static Ajuste> {
    AJUSTES.iter().find(|a| a.id == id)
}

/// Las claves de los archivos del juego que el launcher conoce.
pub(super) fn claves() -> &'static BTreeSet<&'static str> {
    static CLAVES: LazyLock<BTreeSet<&'static str>> = LazyLock::new(|| {
        AJUSTES
            .iter()
            .flat_map(|a| {
                a.clave
                    .archivo()
                    .into_iter()
                    .chain(a.clave.todas().iter().copied())
            })
            .filter(|c| !c.starts_with("l."))
            .chain(super::perfiles::claves())
            .chain(["g.preset", "g.upscalingKept", "o.preferredGraphicsBackend"])
            .collect()
    });
    &CLAVES
}

/// Si `options.txt` guarda esa clave entre comillas (los nombres; los números y sí/no, sin ellas).
pub(super) fn con_comillas(clave: &str) -> bool {
    matches!(
        clave,
        "o.renderClouds"
            | "o.inactivityFpsLimit"
            | "o.mainHand"
            | "o.graphicsPreset"
            | "o.preferredGraphicsBackend"
    )
}

const fn lista(
    id: &'static str,
    seccion: Seccion,
    grupo: &'static str,
    textos: (&'static str, &'static str),
    clave: &'static str,
    defecto: &'static str,
    valores: &'static [(&'static str, &'static str)],
    impacto: Impacto,
) -> Ajuste {
    Ajuste {
        id,
        seccion,
        grupo,
        nombre: textos.0,
        detalle: textos.1,
        clave: Clave::Una(clave),
        control: Control::Lista(valores),
        defecto,
        impacto,
    }
}

const fn sino(
    id: &'static str,
    seccion: Seccion,
    grupo: &'static str,
    textos: (&'static str, &'static str),
    clave: &'static str,
    defecto: bool,
    impacto: Impacto,
) -> Ajuste {
    Ajuste {
        id,
        seccion,
        grupo,
        nombre: textos.0,
        detalle: textos.1,
        clave: Clave::Una(clave),
        control: Control::Interruptor,
        defecto: if defecto { "true" } else { "false" },
        impacto,
    }
}

const fn barra(
    id: &'static str,
    seccion: Seccion,
    grupo: &'static str,
    textos: (&'static str, &'static str),
    clave: &'static str,
    defecto: &'static str,
    barra: Barra,
    impacto: Impacto,
) -> Ajuste {
    Ajuste {
        id,
        seccion,
        grupo,
        nombre: textos.0,
        detalle: textos.1,
        clave: Clave::Una(clave),
        control: Control::Barra(barra),
        defecto,
        impacto,
    }
}

/// Números enteros tal cual.
const fn enteros(min: f64, max: f64, paso: f64, decir: fn(f64) -> String) -> Barra {
    Barra {
        min,
        max,
        paso,
        resta: 0.,
        escala: 1.,
        decimales: false,
        decir,
    }
}

/// Una fracción (`0.5`) que se ve en tanto por ciento (de `min` a `max`).
const fn porciento(min: f64, max: f64, paso: f64) -> Barra {
    Barra {
        min,
        max,
        paso,
        resta: 0.,
        escala: 100.,
        decimales: true,
        decir: pct,
    }
}

fn pct(v: f64) -> String {
    if v < 0.5 {
        "0 %".into()
    } else {
        format!("{v:.0} %")
    }
}
fn chunks(v: f64) -> String {
    format!("{v:.0} chunks")
}
fn chunks_o_no(v: f64) -> String {
    if v < 0.5 {
        "No".into()
    } else {
        chunks(v)
    }
}
fn fps(v: f64) -> String {
    if v > 259.5 {
        "Sin límite".into()
    } else {
        format!("{v:.0} FPS")
    }
}
fn solo(v: f64) -> String {
    format!("{v:.0}")
}
fn escala(v: f64) -> String {
    if v < 0.5 {
        "Auto".into()
    } else {
        format!("×{v:.0}")
    }
}
fn grados(v: f64) -> String {
    format!("{v:.0}°")
}
fn segundos(v: f64) -> String {
    if v < 0.01 {
        "No".into()
    } else {
        format!("{v:.2} s")
    }
}
fn hilos(v: f64) -> String {
    if v < 0.5 {
        "Automático".into()
    } else {
        format!("{v:.0} hilos")
    }
}
fn por_fotograma(v: f64) -> String {
    if v < 0.5 {
        "Sin límite".into()
    } else {
        format!("{v:.0} por fotograma")
    }
}
fn mib(v: f64) -> String {
    if v < 0.5 {
        "Automática".into()
    } else if v >= 1024. {
        format!("{:.1} GB", v / 1024.)
    } else {
        format!("{v:.0} MB")
    }
}
fn nits(v: f64) -> String {
    if v < 0.5 {
        "Automático".into()
    } else {
        format!("{v:.0} nits")
    }
}

const VOLUMEN: Barra = porciento(0., 100., 5.);

use Impacto::*;
use Seccion::*;

pub static AJUSTES: &[Ajuste] = &[
    // ---- Pantalla y FPS
    Ajuste {
        id: "ventana",
        seccion: Video,
        grupo: "Pantalla",
        nombre: "Ventana",
        detalle: "Sin bordes llena la pantalla y cambias de programa al momento.",
        clave: Clave::Ventana,
        control: Control::Lista(&[
            ("ventana", "En ventana"),
            ("sin-bordes", "Sin bordes"),
            ("exclusiva", "Exclusiva"),
        ]),
        defecto: "ventana",
        impacto: Nada,
    },
    barra(
        "fov",
        Video,
        "Pantalla",
        ("Campo de visión", "Cuánto ves a los lados."),
        "o.fov",
        "0.0",
        Barra {
            min: 30.,
            max: 110.,
            paso: 1.,
            resta: 70.,
            escala: 40.,
            decimales: true,
            decir: grados,
        },
        Bajo,
    ),
    barra(
        "brillo",
        Video,
        "Pantalla",
        ("Brillo", "Aclara las zonas oscuras."),
        "o.gamma",
        "0.5",
        porciento(0., 100., 5.),
        Nada,
    ),
    barra(
        "interfaz",
        Video,
        "Pantalla",
        ("Tamaño de la interfaz", "Menús y barra de objetos."),
        "o.guiScale",
        "0",
        enteros(0., 6., 1., escala),
        Nada,
    ),
    barra(
        "max-fps",
        Video,
        "FPS",
        (
            "Límite de FPS",
            "De fábrica el juego se queda en 120. Con una pantalla de 144 o 240 Hz, súbelo.",
        ),
        "o.maxFps",
        "120",
        enteros(10., 260., 10., fps),
        Alto,
    ),
    sino(
        "vsync",
        Video,
        "FPS",
        (
            "Sincronización vertical",
            "Espera a tu pantalla: sin cortes en la imagen, con algo más de retraso.",
        ),
        "o.enableVsync",
        true,
        Medio,
    ),
    lista(
        "presentacion",
        Video,
        "FPS",
        (
            "Sin sincronización, los fotogramas",
            "Inmediato: el menor retraso. Mailbox: sin cortes y casi igual de rápido.",
        ),
        "g.presentMode",
        "auto",
        &[
            ("auto", "Automático"),
            ("immediate", "Inmediato"),
            ("mailbox", "Mailbox"),
            ("fifo", "FIFO"),
        ],
        Nada,
    ),
    lista(
        "ritmo",
        Video,
        "FPS",
        (
            "Ritmo entre fotogramas",
            "Preciso los reparte más iguales y usa más procesador.",
        ),
        "g.framePacing",
        "efficient",
        &[("efficient", "Eficiente"), ("precise", "Preciso")],
        Nada,
    ),
    lista(
        "inactivo",
        Video,
        "FPS",
        (
            "Bajar los FPS",
            "Cuando no estás delante del juego.",
        ),
        "o.inactivityFpsLimit",
        "afk",
        &[
            ("minimized", "Solo minimizado"),
            ("afk", "También sin tocar nada"),
        ],
        Nada,
    ),
    lista(
        "contador",
        Video,
        "FPS",
        ("Contador de FPS", "Encima del juego, solo el número o con gráfica."),
        "g.overlay",
        "off",
        &[("off", "No"), ("fps", "FPS"), ("graph", "Con gráfica")],
        Nada,
    ),
    // ---- DLSS y suavizado
    lista(
        "reescalador",
        Nitidez,
        "Reescalado",
        (
            "Reescalador",
            "El juego dibuja más pequeño y lo reconstruye. DLSS pide una GeForce RTX.",
        ),
        "g.upscaler",
        "taa",
        &[("taa", "TAA"), ("dlss", "NVIDIA DLSS")],
        Ayuda,
    ),
    lista(
        "escala",
        Nitidez,
        "Reescalado",
        (
            "Modo",
            "Nativo: sin reescalar (con DLSS, la mejor imagen). Hacia Ultra rendimiento, más FPS.",
        ),
        "g.upscaling",
        "native",
        &[
            ("native", "Nativo"),
            ("quality", "Calidad"),
            ("balanced", "Equilibrado"),
            ("performance", "Rendimiento"),
            ("ultraPerformance", "Ultra rendimiento"),
        ],
        Ayuda,
    ),
    barra(
        "nitidez",
        Nitidez,
        "Reescalado",
        ("Nitidez", "Lo afilada que queda la imagen reescalada."),
        "g.upscalingSharpness",
        "85",
        enteros(0., 100., 5., pct),
        Bajo,
    ),
    lista(
        "frame-generation",
        Nitidez,
        "Generación de fotogramas",
        (
            "Frame Generation",
            "Fotogramas nuevos entre los reales. DLSS ×2 en las RTX 40; ×3 y ×4, en las RTX 50; FSR en cualquiera.",
        ),
        "g.frameGeneration",
        "off",
        &[
            ("off", "No"),
            ("fsr3.1", "AMD FSR 3.1"),
            ("dlss-x2", "DLSS ×2"),
            ("dlss-x3", "DLSS ×3"),
            ("dlss-x4", "DLSS ×4"),
        ],
        Ayuda,
    ),
    Ajuste {
        id: "bordes",
        seccion: Nitidez,
        grupo: "Bordes",
        nombre: "Suavizado de bordes",
        detalle: "Con DLSS no hace falta ninguno. MSAA ×4 es el más caro y apaga el DLSS mientras está puesto.",
        clave: Clave::Bordes,
        control: Control::Lista(&[
            ("no", "No"),
            ("fxaa", "FXAA"),
            ("taa", "TAA"),
            ("msaa", "MSAA ×4"),
        ]),
        defecto: "no",
        impacto: Medio,
    },
    barra(
        "resolucion",
        Nitidez,
        "Resolución",
        (
            "Escala de resolución",
            "Por debajo de 100 % va más rápido; por encima, más nítido.",
        ),
        "g.resolutionScale",
        "100",
        enteros(50., 200., 5., pct),
        Alto,
    ),
    sino(
        "resolucion-dinamica",
        Nitidez,
        "Resolución",
        (
            "Resolución dinámica",
            "Baja y sube la escala sola para llegar a los FPS de abajo.",
        ),
        "g.dynamicResolution",
        false,
        Ayuda,
    ),
    barra(
        "fps-objetivo",
        Nitidez,
        "Resolución",
        ("FPS de la resolución dinámica", "Los que intenta mantener."),
        "g.targetFps",
        "60",
        enteros(30., 240., 5., fps),
        Nada,
    ),
    lista(
        "capturas",
        Nitidez,
        "Resolución",
        ("Capturas con F2", "A cuántas veces la resolución del juego."),
        "g.screenshotQuality",
        "1",
        &[("1", "×1"), ("2", "×2"), ("4", "×4")],
        Nada,
    ),
    // ---- Calidad
    barra(
        "distancia",
        Calidad,
        "Distancia",
        ("Distancia de renderizado", "El terreno con todo su detalle."),
        "o.renderDistance",
        "12",
        enteros(2., 64., 1., chunks),
        Alto,
    ),
    lista(
        "lod",
        Calidad,
        "Distancia",
        (
            "Terreno lejano",
            "Sigue más allá de la distancia normal, simplificado, en tus mundos.",
        ),
        "g.lodDistance",
        "0",
        &[
            ("0", "No"),
            ("32", "32"),
            ("64", "64"),
            ("128", "128"),
            ("256", "256"),
            ("512", "512"),
            ("1024", "1024"),
            ("2048", "2048"),
        ],
        Medio,
    ),
    lista(
        "lod-detalle",
        Calidad,
        "Distancia",
        ("Detalle del terreno lejano", "Reducido dibuja una cuarta parte."),
        "g.farDetail",
        "full",
        &[("full", "Completo"), ("reduced", "Reducido")],
        Medio,
    ),
    barra(
        "simulacion",
        Calidad,
        "Distancia",
        (
            "Distancia de simulación",
            "Hasta dónde siguen vivos los mobs, los cultivos y las máquinas.",
        ),
        "o.simulationDistance",
        "12",
        enteros(5., 32., 1., chunks),
        Medio,
    ),
    barra(
        "entidades",
        Calidad,
        "Distancia",
        ("Distancia de las entidades", "Hasta dónde se ven mobs y objetos."),
        "o.entityDistanceScaling",
        "1.0",
        porciento(50., 500., 25.),
        Medio,
    ),
    lista(
        "nubes",
        Calidad,
        "Cielo y tiempo",
        ("Nubes", "Detalladas tienen volumen."),
        "o.renderClouds",
        "true",
        &[("false", "No"), ("fast", "Rápidas"), ("true", "Detalladas")],
        Bajo,
    ),
    barra(
        "nubes-distancia",
        Calidad,
        "Cielo y tiempo",
        ("Distancia de las nubes", "Hasta dónde llegan."),
        "o.cloudRange",
        "128",
        enteros(2., 128., 2., chunks),
        Bajo,
    ),
    sino(
        "cielo",
        Calidad,
        "Cielo y tiempo",
        ("Cielo", "El sol, la luna y las estrellas."),
        "g.sky",
        true,
        Bajo,
    ),
    sino(
        "niebla",
        Calidad,
        "Cielo y tiempo",
        ("Niebla", "Sin ella se ve el borde de lo cargado."),
        "g.fog",
        true,
        Nada,
    ),
    sino(
        "lluvia",
        Calidad,
        "Cielo y tiempo",
        ("Lluvia y nieve", "Dibujarlas."),
        "g.weather",
        true,
        Alto,
    ),
    barra(
        "lluvia-distancia",
        Calidad,
        "Cielo y tiempo",
        ("Distancia de la lluvia", "A tu alrededor."),
        "o.weatherRadius",
        "10",
        enteros(3., 10., 1., |v| format!("{v:.0} bloques")),
        Medio,
    ),
    sino(
        "luz-suave",
        Calidad,
        "Luz",
        ("Luz suave", "Sombras suaves en las esquinas."),
        "o.ao",
        true,
        Bajo,
    ),
    sino(
        "luces-dinamicas",
        Calidad,
        "Luz",
        ("Luces dinámicas", "Una antorcha en la mano ilumina."),
        "e.dynamicLights",
        false,
        Bajo,
    ),
    sino(
        "todo-iluminado",
        Calidad,
        "Luz",
        ("Todo iluminado", "Se ve de noche y en las cuevas como de día."),
        "e.fullbright",
        false,
        Nada,
    ),
    sino(
        "sombras",
        Calidad,
        "Luz",
        ("Sombras de las entidades", "El círculo bajo mobs y objetos."),
        "o.entityShadows",
        true,
        Bajo,
    ),
    lista(
        "trazado",
        Calidad,
        "Luz",
        (
            "Trazado de rayos",
            "Para los shaders que lo usan. Automático: lo que pida el shader.",
        ),
        "g.rayTracing",
        "auto",
        &[("auto", "Automático"), ("on", "Sí"), ("off", "No")],
        Alto,
    ),
    sino(
        "hojas",
        Calidad,
        "Plantas y agua",
        ("Hojas transparentes", "Con sus huecos; apagado, macizas."),
        "o.cutoutLeaves",
        true,
        Medio,
    ),
    lista(
        "hierba",
        Calidad,
        "Plantas y agua",
        ("Hierba mejorada", "Los lados del bloque de hierba, verdes."),
        "e.betterGrass",
        "auto",
        &[
            ("auto", "Automática"),
            ("off", "No"),
            ("fast", "Rápida"),
            ("fancy", "Detallada"),
        ],
        Bajo,
    ),
    barra(
        "biomas",
        Calidad,
        "Plantas y agua",
        ("Mezcla de biomas", "Suaviza el color entre biomas."),
        "o.biomeBlendRadius",
        "2",
        enteros(0., 7., 1., |v| {
            if v < 0.5 {
                "No".into()
            } else {
                let lado = v as i32 * 2 + 1;
                format!("{lado}×{lado}")
            }
        }),
        Bajo,
    ),
    sino(
        "transparencias",
        Calidad,
        "Plantas y agua",
        (
            "Transparencias mejoradas",
            "Ordena mejor el agua y el cristal.",
        ),
        "o.improvedTransparency",
        false,
        Medio,
    ),
    sino(
        "animadas",
        Calidad,
        "Texturas",
        ("Texturas animadas", "Agua, lava y fuego en movimiento."),
        "g.animatedTextures",
        true,
        Bajo,
    ),
    barra(
        "mipmaps",
        Calidad,
        "Texturas",
        ("Mipmaps", "Menos parpadeo a lo lejos."),
        "o.mipmapLevels",
        "4",
        enteros(0., 4., 1., |v| {
            if v < 0.5 {
                "No".into()
            } else {
                solo(v)
            }
        }),
        Nada,
    ),
    lista(
        "filtrado",
        Calidad,
        "Texturas",
        (
            "Filtrado",
            "Anisotrópico: el suelo se ve nítido a lo lejos.",
        ),
        "o.textureFiltering",
        "0",
        &[("0", "No"), ("1", "RGSS"), ("2", "Anisotrópico")],
        Bajo,
    ),
    lista(
        "anisotropico",
        Calidad,
        "Texturas",
        ("Anisotrópico", "Cuanto más, más nítido de lado."),
        "o.maxAnisotropyBit",
        "2",
        &[("1", "×2"), ("2", "×4"), ("3", "×8")],
        Bajo,
    ),
    sino(
        "plantas-lejanas",
        Calidad,
        "Texturas",
        (
            "Plantas finas a lo lejos",
            "Que no desaparezcan con paquetes de alta resolución.",
        ),
        "g.ditherCutoutMips",
        false,
        Bajo,
    ),
    lista(
        "particulas",
        Calidad,
        "Efectos",
        ("Partículas", "Humo, explosiones, pociones."),
        "o.particles",
        "0",
        &[("0", "Todas"), ("1", "Menos"), ("2", "Las mínimas")],
        Medio,
    ),
    barra(
        "aparicion",
        Calidad,
        "Efectos",
        ("Aparición de los chunks", "Cuánto tardan en aparecer."),
        "o.chunkSectionFadeInTime",
        "0.75",
        Barra {
            min: 0.,
            max: 2.,
            paso: 0.05,
            resta: 0.,
            escala: 1.,
            decimales: true,
            decir: segundos,
        },
        Nada,
    ),
    sino(
        "vineta",
        Calidad,
        "Efectos",
        ("Viñeta", "Oscurece los bordes de la pantalla."),
        "o.vignette",
        true,
        Nada,
    ),
    // ---- Rendimiento
    lista(
        "api",
        Rendimiento,
        "Motor",
        (
            "API gráfica",
            "Automática usa Vulkan. El DLSS y Frame Generation de NVIDIA necesitan Vulkan.",
        ),
        "g.graphicsApi",
        "auto",
        &[
            ("auto", "Automática"),
            ("vulkan", "Vulkan"),
            ("dx12", "DirectX 12"),
            ("opengl", "OpenGL"),
        ],
        Nada,
    ),
    lista(
        "terreno",
        Rendimiento,
        "Motor",
        (
            "Cómo dibuja el terreno",
            "Automático elige lo más rápido en tu tarjeta.",
        ),
        "g.terrainPipeline",
        "auto",
        &[
            ("auto", "Automático"),
            ("mesh", "Mesh shaders"),
            ("mdi", "Indirecto"),
            ("flat", "Directo"),
        ],
        Ayuda,
    ),
    lista(
        "gpu-culling",
        Rendimiento,
        "No dibujar lo que no se ve",
        (
            "Descarte en la tarjeta gráfica",
            "La gráfica decide qué terreno se ve. Automático: solo donde va más rápido.",
        ),
        "g.gpuCulling",
        "false",
        &[("false", "No"), ("auto", "Automático"), ("true", "Sí")],
        Ayuda,
    ),
    sino(
        "cuevas",
        Rendimiento,
        "No dibujar lo que no se ve",
        ("Descarte de cuevas", "Apagarlo cuesta mucho."),
        "g.caveCulling",
        true,
        Ayuda,
    ),
    lista(
        "descarte-entidades",
        Rendimiento,
        "No dibujar lo que no se ve",
        ("Entidades tapadas", "No dibuja los mobs detrás de una pared."),
        "g.entityCulling",
        "off",
        &[
            ("off", "No"),
            ("sync", "Síncrono"),
            ("async", "En otro hilo"),
        ],
        Ayuda,
    ),
    lista(
        "descarte-particulas",
        Rendimiento,
        "No dibujar lo que no se ve",
        ("Partículas tapadas", "Ni las que no llegan a un píxel."),
        "g.particleCulling",
        "off",
        &[
            ("off", "No"),
            ("sync", "Síncrono"),
            ("async", "En otro hilo"),
        ],
        Ayuda,
    ),
    lista(
        "descarte-hojas",
        Rendimiento,
        "No dibujar lo que no se ve",
        (
            "Hojas de dentro de los árboles",
            "Caras ocultas no cambia nada por fuera.",
        ),
        "g.leafCulling",
        "off",
        &[
            ("off", "No"),
            ("hidden", "Caras ocultas"),
            ("solid", "Macizas"),
            ("solid_aggressive", "Más macizas"),
            ("hollow", "Huecas"),
        ],
        Ayuda,
    ),
    barra(
        "simple-chunks",
        Rendimiento,
        "Más simple a lo lejos",
        (
            "Chunks simples a partir de",
            "Sin plantas pequeñas ni luz suave a lo lejos.",
        ),
        "g.simpleDistantChunks",
        "0",
        // El juego admite 0, 8, 12, 16… 32, 40, 48 y 64: con pasos de 8 siempre es uno de ellos.
        enteros(0., 48., 8., chunks_o_no),
        Ayuda,
    ),
    lista(
        "simple-decoracion",
        Rendimiento,
        "Más simple a lo lejos",
        (
            "Carteles y marcos simples a partir de",
            "Sin texto ni objetos a lo lejos.",
        ),
        "g.simpleDistantDecorations",
        "0",
        &[
            ("0", "No"),
            ("8", "8 bloques"),
            ("16", "16 bloques"),
            ("24", "24 bloques"),
            ("32", "32 bloques"),
            ("48", "48 bloques"),
        ],
        Ayuda,
    ),
    lista(
        "simple-mobs",
        Rendimiento,
        "Más simple a lo lejos",
        (
            "Mobs simples a partir de",
            "Se animan menos y no llevan armadura a lo lejos.",
        ),
        "g.simpleDistantMobs",
        "0",
        &[
            ("0", "No"),
            ("16", "16 bloques"),
            ("24", "24 bloques"),
            ("32", "32 bloques"),
            ("48", "48 bloques"),
            ("64", "64 bloques"),
        ],
        Ayuda,
    ),
    sino(
        "hielo",
        Rendimiento,
        "Más simple a lo lejos",
        ("Hielo opaco", "Sin transparencia."),
        "g.opaqueIce",
        false,
        Ayuda,
    ),
    sino(
        "greedy",
        Rendimiento,
        "Más simple a lo lejos",
        (
            "Unir caras iguales",
            "Solo con la luz suave y la mezcla de biomas apagadas.",
        ),
        "g.greedyMeshing",
        false,
        Ayuda,
    ),
    barra(
        "hilos",
        Rendimiento,
        "Procesador",
        (
            "Hilos de trabajo",
            "Los que crean, iluminan y construyen los chunks. Automático usa los de tu procesador.",
        ),
        "g.workers",
        "0",
        enteros(0., 32., 1., hilos),
        Nada,
    ),
    lista(
        "tick",
        Rendimiento,
        "Procesador",
        (
            "Mundo en varios hilos",
            "Reparte tu mundo entre los núcleos. Automático: solo cuando es más rápido.",
        ),
        "g.parallelTick",
        "off",
        &[("off", "No"), ("auto", "Automático"), ("on", "Sí")],
        Ayuda,
    ),
    lista(
        "construccion",
        Rendimiento,
        "Procesador",
        (
            "Chunks que espera cada fotograma",
            "Ninguno es lo más fluido; los cercanos, sin huecos al romper un bloque.",
        ),
        "o.prioritizeChunkUpdates",
        "0",
        &[("0", "Ninguno"), ("1", "Los tuyos"), ("2", "Los cercanos")],
        Bajo,
    ),
    barra(
        "subidas",
        Rendimiento,
        "Procesador",
        (
            "Chunks que se suben a la vez",
            "Menos es más fluido mientras carga el mundo.",
        ),
        "g.chunkUpdates",
        "0",
        enteros(0., 64., 4., por_fotograma),
        Bajo,
    ),
    lista(
        "presupuesto",
        Rendimiento,
        "Procesador",
        (
            "Datos a la gráfica por fotograma",
            "Menos es más fluido mientras carga el mundo.",
        ),
        "g.uploadBudgetKiB",
        "0",
        &[
            ("0", "Sin límite"),
            ("512", "512 KB"),
            ("1024", "1 MB"),
            ("2048", "2 MB"),
            ("4096", "4 MB"),
            ("8192", "8 MB"),
        ],
        Bajo,
    ),
    sino(
        "cache-sombras",
        Rendimiento,
        "Shaders",
        (
            "Reutilizar las sombras",
            "Con shaders, mientras no te mueves: las sombras con viento van a saltos.",
        ),
        "g.shadowCache",
        false,
        Ayuda,
    ),
    sino(
        "agua-junta",
        Rendimiento,
        "Motor",
        (
            "Agua y cristal juntos",
            "Menos órdenes a la gráfica, con algo más de memoria de vídeo.",
        ),
        "g.batchTranslucent",
        true,
        Ayuda,
    ),
    sino(
        "bateria",
        Rendimiento,
        "Motor",
        (
            "Modo batería",
            "60 FPS y la mitad de hilos: gasta menos en un portátil sin enchufar.",
        ),
        "g.batteryMode",
        false,
        Nada,
    ),
    // ---- HDR
    lista(
        "hdr",
        Hdr,
        "Salida",
        ("HDR", "La lava y el sol brillan más que el blanco. Pide una pantalla HDR."),
        "g.hdr",
        "false",
        &[("false", "No"), ("auto", "Automático"), ("true", "Sí")],
        Nada,
    ),
    lista(
        "hdr-aspecto",
        Hdr,
        "Salida",
        ("Aspecto", "Majestic: las luces pasan del blanco. Vanilla: como sin HDR."),
        "g.hdrLook",
        "horizon",
        &[("horizon", "Majestic"), ("vanilla", "Vanilla")],
        Nada,
    ),
    barra(
        "hdr-pico",
        Hdr,
        "Brillo",
        ("Brillo máximo", "Automático: el que dice tu pantalla."),
        "g.hdrPeak",
        "0",
        enteros(0., 2000., 100., nits),
        Nada,
    ),
    barra(
        "hdr-blanco",
        Hdr,
        "Brillo",
        ("Blanco del mundo", "Automático: el del escritorio."),
        "g.hdrPaperWhite",
        "0",
        enteros(0., 480., 20., nits),
        Nada,
    ),
    barra(
        "hdr-interfaz",
        Hdr,
        "Brillo",
        ("Brillo de la interfaz", "Los menús y la barra de objetos."),
        "g.hdrUiNits",
        "0",
        enteros(0., 480., 20., nits),
        Nada,
    ),
    barra(
        "hdr-negro",
        Hdr,
        "Brillo",
        ("Nivel de negro", "Levanta las sombras. 0: negro de verdad."),
        "g.hdrBlackLevel",
        "0",
        enteros(0., 100., 1., solo),
        Nada,
    ),
    barra(
        "hdr-color",
        Hdr,
        "Brillo",
        ("Color", "0 %: colores exactos; más, más vivos."),
        "g.hdrColorBoost",
        "0",
        enteros(0., 100., 5., pct),
        Nada,
    ),
    // ---- Sonido
    barra("v-general", Sonido, "Volumen", ("General", ""), "o.soundCategory_master", "1.0", VOLUMEN, Nada),
    barra("v-musica", Sonido, "Volumen", ("Música", ""), "o.soundCategory_music", "1.0", VOLUMEN, Nada),
    barra("v-discos", Sonido, "Volumen", ("Discos y bloques musicales", ""), "o.soundCategory_record", "1.0", VOLUMEN, Nada),
    barra("v-tiempo", Sonido, "Volumen", ("Tiempo", ""), "o.soundCategory_weather", "1.0", VOLUMEN, Nada),
    barra("v-bloques", Sonido, "Volumen", ("Bloques", ""), "o.soundCategory_block", "1.0", VOLUMEN, Nada),
    barra("v-hostiles", Sonido, "Volumen", ("Criaturas hostiles", ""), "o.soundCategory_hostile", "1.0", VOLUMEN, Nada),
    barra("v-amistosas", Sonido, "Volumen", ("Criaturas amistosas", ""), "o.soundCategory_neutral", "1.0", VOLUMEN, Nada),
    barra("v-jugadores", Sonido, "Volumen", ("Jugadores", ""), "o.soundCategory_player", "1.0", VOLUMEN, Nada),
    barra("v-ambiente", Sonido, "Volumen", ("Ambiente", ""), "o.soundCategory_ambient", "1.0", VOLUMEN, Nada),
    barra("v-voz", Sonido, "Volumen", ("Voz", ""), "o.soundCategory_voice", "1.0", VOLUMEN, Nada),
    barra("v-interfaz", Sonido, "Volumen", ("Interfaz", ""), "o.soundCategory_ui", "1.0", VOLUMEN, Nada),
    sino(
        "subtitulos",
        Sonido,
        "Ayuda",
        ("Subtítulos", "Escribe lo que suena y de dónde viene."),
        "o.showSubtitles",
        false,
        Nada,
    ),
    sino(
        "direccional",
        Sonido,
        "Ayuda",
        ("Sonido direccional", "Para auriculares."),
        "o.directionalAudio",
        false,
        Nada,
    ),
    // ---- Controles
    barra(
        "sensibilidad",
        Controles,
        "Ratón",
        ("Sensibilidad", "100 % es la de fábrica."),
        "o.mouseSensitivity",
        "0.5",
        Barra {
            min: 0.,
            max: 200.,
            paso: 1.,
            resta: 0.,
            escala: 200.,
            decimales: true,
            decir: pct,
        },
        Nada,
    ),
    sino(
        "invertir-y",
        Controles,
        "Ratón",
        ("Invertir arriba y abajo", ""),
        "o.invertYMouse",
        false,
        Nada,
    ),
    sino(
        "invertir-x",
        Controles,
        "Ratón",
        ("Invertir izquierda y derecha", ""),
        "o.invertXMouse",
        false,
        Nada,
    ),
    sino(
        "rueda",
        Controles,
        "Ratón",
        ("Rueda por pasos", "Un objeto por cada paso de la rueda."),
        "o.discrete_mouse_scroll",
        false,
        Nada,
    ),
    sino(
        "salto",
        Controles,
        "Movimiento",
        ("Salto automático", "Sube un bloque solo."),
        "o.autoJump",
        false,
        Nada,
    ),
    lista(
        "agacharse",
        Controles,
        "Movimiento",
        ("Agacharse", ""),
        "o.toggleCrouch",
        "false",
        &[("false", "Manteniendo"), ("true", "Con un toque")],
        Nada,
    ),
    lista(
        "correr",
        Controles,
        "Movimiento",
        ("Correr", ""),
        "o.toggleSprint",
        "false",
        &[("false", "Manteniendo"), ("true", "Con un toque")],
        Nada,
    ),
    lista(
        "mano",
        Controles,
        "Movimiento",
        ("Mano principal", ""),
        "o.mainHand",
        "right",
        &[("left", "Izquierda"), ("right", "Derecha")],
        Nada,
    ),
    // ---- Juego e interfaz
    lista(
        "idioma",
        Juego,
        "Idioma",
        ("Idioma del juego", ""),
        "o.lang",
        "en_us",
        &[
            ("es_es", "Español (España)"),
            ("es_mx", "Español (México)"),
            ("es_ar", "Español (Argentina)"),
            ("en_us", "English (US)"),
            ("en_gb", "English (UK)"),
            ("pt_br", "Português (Brasil)"),
            ("pt_pt", "Português (Portugal)"),
            ("fr_fr", "Français"),
            ("de_de", "Deutsch"),
            ("it_it", "Italiano"),
            ("ca_es", "Català"),
            ("gl_es", "Galego"),
            ("eu_es", "Euskara"),
        ],
        Nada,
    ),
    sino(
        "balanceo",
        Juego,
        "Cámara",
        ("Balanceo al andar", ""),
        "o.bobView",
        true,
        Nada,
    ),
    barra(
        "efectos",
        Juego,
        "Cámara",
        (
            "Efectos de distorsión",
            "El mareo de los portales y las pociones.",
        ),
        "o.screenEffectScale",
        "1.0",
        porciento(0., 100., 5.),
        Nada,
    ),
    barra(
        "dano",
        Juego,
        "Cámara",
        ("Temblor al recibir daño", ""),
        "o.damageTiltStrength",
        "1.0",
        porciento(0., 100., 5.),
        Nada,
    ),
    sino(
        "relampagos",
        Juego,
        "Cámara",
        ("Quitar los destellos de los rayos", ""),
        "o.hideLightningFlashes",
        false,
        Nada,
    ),
    lista(
        "ataque",
        Juego,
        "Interfaz",
        ("Indicador de ataque", ""),
        "o.attackIndicator",
        "1",
        &[
            ("0", "No"),
            ("1", "En la mira"),
            ("2", "En la barra"),
        ],
        Nada,
    ),
    barra(
        "desenfoque",
        Juego,
        "Interfaz",
        ("Desenfoque de los menús", ""),
        "o.menuBackgroundBlurriness",
        "5",
        enteros(0., 10., 1., solo),
        Bajo,
    ),
    sino(
        "autoguardado",
        Juego,
        "Interfaz",
        ("Avisar al guardar", ""),
        "o.showAutosaveIndicator",
        true,
        Nada,
    ),
    lista(
        "chat",
        Juego,
        "Chat",
        ("Chat", ""),
        "o.chatVisibility",
        "0",
        &[
            ("0", "Visible"),
            ("1", "Solo comandos"),
            ("2", "Oculto"),
        ],
        Nada,
    ),
    barra(
        "chat-tamano",
        Juego,
        "Chat",
        ("Tamaño del chat", ""),
        "o.chatScale",
        "1.0",
        porciento(0., 100., 5.),
        Nada,
    ),
    barra(
        "chat-opacidad",
        Juego,
        "Chat",
        ("Opacidad del texto", ""),
        "o.chatOpacity",
        "1.0",
        porciento(0., 100., 5.),
        Nada,
    ),
    sino(
        "chat-colores",
        Juego,
        "Chat",
        ("Colores en el chat", ""),
        "o.chatColors",
        true,
        Nada,
    ),
    // ---- Memoria y arranque
    lista(
        "memoria",
        Memoria,
        "Memoria de Majestic Edition",
        (
            "Memoria RAM",
            "El juego en Rust no reserva una cantidad fija como el de Java: usa la que necesita. \
             Automática devuelve al momento la que suelta; Rendimiento la guarda unos segundos para \
             los chunks siguientes, y ocupa más.",
        ),
        "l.ritmo",
        "auto",
        &[
            ("auto", "Automática"),
            ("fast", "Rendimiento"),
        ],
        Ayuda,
    ),
    barra(
        "vram-texturas",
        Memoria,
        "Memoria de Majestic Edition",
        (
            "Memoria de vídeo para texturas",
            "Automática se ajusta a tu tarjeta. Súbela con paquetes de 256× o más.",
        ),
        "g.textureBudgetMiB",
        "0",
        enteros(0., 8192., 256., mib),
        Nada,
    ),
    barra(
        "vram-materiales",
        Memoria,
        "Memoria de Majestic Edition",
        (
            "Memoria de vídeo para materiales",
            "Relieve y brillos (PBR) con shaders.",
        ),
        "g.pbrBudgetMiB",
        "0",
        enteros(0., 8192., 256., mib),
        Nada,
    ),
    lista(
        "lod-disco",
        Memoria,
        "Memoria de Majestic Edition",
        (
            "Disco para el terreno lejano",
            "Por dimensión: lo que ya se vio no se vuelve a calcular.",
        ),
        "g.lodDiskCacheMiB",
        "512",
        &[
            ("0", "No"),
            ("512", "512 MB"),
            ("2048", "2 GB"),
            ("8192", "8 GB"),
            ("unlimited", "Sin límite"),
        ],
        Nada,
    ),
    Ajuste {
        id: "ram-java",
        seccion: Memoria,
        grupo: "Minecraft de Java",
        nombre: "Memoria RAM",
        detalle: "La que puede usar el Minecraft de Java (-Xmx). De 4 a 8 GB va bien; demasiada empeora.",
        clave: Clave::Una("l.memoria"),
        control: Control::Ram,
        defecto: "4096",
        impacto: Medio,
    },
    Ajuste {
        id: "jvm",
        seccion: Memoria,
        grupo: "Minecraft de Java",
        nombre: "Argumentos de Java",
        detalle: "Para quien ya los usa, como -XX:+UseZGC.",
        clave: Clave::Una("l.jvm"),
        control: Control::Texto,
        defecto: "",
        impacto: Nada,
    },
    Ajuste {
        id: "argumentos",
        seccion: Memoria,
        grupo: "Arranque",
        nombre: "Argumentos del juego",
        detalle: "Se añaden al final de la orden que abre el juego.",
        clave: Clave::Una("l.argumentos"),
        control: Control::Texto,
        defecto: "",
        impacto: Nada,
    },
];

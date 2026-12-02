//! Lo que Fantastic Launcher lee de fuera, siempre en un hilo aparte: la web de Tierras Fantásticas
//! (la IP del servidor, quién está jugando, la tienda) y Modrinth (shaders y paquetes).
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;

/// La web del servidor (tierrasfantásticas.store).
pub const WEB: &str = "https://xn--tierrasfantsticas-hpb.store";
pub const WHATSAPP: &str = "https://chat.whatsapp.com/CqULG1UFixUJFuN3xwtXrm";
pub const DISCORD: &str = "https://discord.gg/tRrunHBZE";
const AGENTE: &str = "FantasticLauncher/0.1";

/// Las raíces de siempre más las de `SSL_CERT_FILE`, si lo hay: un proxy de empresa (o de pruebas)
/// que firma sus propios certificados.
fn tls() -> Option<Arc<rustls::ClientConfig>> {
    static TLS: std::sync::OnceLock<Option<Arc<rustls::ClientConfig>>> = std::sync::OnceLock::new();
    TLS.get_or_init(|| {
        use rustls_pki_types::pem::PemObject;
        let archivo = std::env::var_os("SSL_CERT_FILE")?;
        let mut raices = rustls::RootCertStore::empty();
        raices.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        for cert in rustls_pki_types::CertificateDer::pem_file_iter(archivo)
            .ok()?
            .flatten()
        {
            let _ = raices.add(cert);
        }
        let config = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .ok()?
        .with_root_certificates(raices)
        .with_no_client_auth();
        Some(Arc::new(config))
    })
    .clone()
}

fn pedir(url: &str) -> Result<ureq::Response, String> {
    let mut agente = ureq::AgentBuilder::new()
        .user_agent(AGENTE)
        .timeout(Duration::from_secs(12));
    if let Some(tls) = tls() {
        agente = agente.tls_config(tls);
    }
    // El proxy del jugador, si puso uno (como las descargas del launcher).
    horizon_launcher::proxy::agent(agente, url)
        .build()
        .get(url)
        .call()
        .map_err(|e| e.to_string())
}

fn json(url: &str) -> Result<serde_json::Value, String> {
    pedir(url)?.into_json().map_err(|e| e.to_string())
}

/// Una imagen de internet, lista para dibujar.
pub fn imagen(url: &str) -> Option<Arc<gpui::Image>> {
    let mut bytes = Vec::new();
    pedir(url)
        .ok()?
        .into_reader()
        .take(6 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .ok()?;
    let formato = match image::guess_format(&bytes).ok()? {
        image::ImageFormat::Png => gpui::ImageFormat::Png,
        image::ImageFormat::Jpeg => gpui::ImageFormat::Jpeg,
        image::ImageFormat::WebP => gpui::ImageFormat::Webp,
        image::ImageFormat::Gif => gpui::ImageFormat::Gif,
        _ => return None,
    };
    Some(Arc::new(gpui::Image::from_bytes(formato, bytes)))
}

#[derive(Clone, Default)]
pub struct Servidor {
    pub ip: String,
    pub discord: String,
    /// Jugadores conectados ahora, si el puente del servidor contestó hace poco.
    pub en_linea: Option<usize>,
    pub maximo: Option<usize>,
    pub jugadores: Vec<String>,
}

/// La IP y quién está jugando (`/api/config` y `/api/status` de la web).
pub fn servidor() -> Result<Servidor, String> {
    let config = json(&format!("{WEB}/api/config"))?;
    let mut s = Servidor {
        ip: config["serverIp"].as_str().unwrap_or_default().to_string(),
        discord: config["discordUrl"].as_str().unwrap_or(DISCORD).to_string(),
        ..Default::default()
    };
    if let Ok(status) = json(&format!("{WEB}/api/status")) {
        if status["online"].as_bool() == Some(true) {
            s.en_linea = status["players"]["online"].as_u64().map(|n| n as usize);
            s.maximo = status["players"]["max"].as_u64().map(|n| n as usize);
            s.jugadores = status["players"]["list"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .filter_map(|n| n.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
        }
    }
    Ok(s)
}

#[derive(Clone)]
pub struct Producto {
    pub id: String,
    pub nombre: String,
    pub descripcion: String,
    /// En centavos de la moneda de la tienda.
    pub precio: u64,
    pub categoria: String,
    pub imagen: Option<Arc<gpui::Image>>,
}

impl Producto {
    pub fn precio_texto(&self) -> String {
        format!("{},{:02} USD", self.precio / 100, self.precio % 100)
    }

    /// La compra se hace en la web: abre esta crate o este rango con su ventana de pago.
    pub fn enlace(&self) -> String {
        format!("{WEB}/tienda.html?buy={}", self.id)
    }

    /// La primera frase de la descripción, para las tarjetas.
    pub fn resumen(&self) -> String {
        let d = self.descripcion.trim();
        match d.find(". ") {
            Some(i) => d[..i + 1].to_string(),
            None => d.to_string(),
        }
    }
}

/// Las crates y los rangos de la tienda (`/api/products`), con sus imágenes.
pub fn tienda() -> Result<Vec<Producto>, String> {
    let todos = json(&format!("{WEB}/api/products"))?;
    let lista = todos.as_array().ok_or("La tienda no contestó bien")?;
    let mut productos: Vec<Producto> = lista
        .iter()
        .filter(|p| matches!(p["category"].as_str(), Some("crates" | "rangos")))
        .filter(|p| p["price"].as_u64().unwrap_or(0) > 0)
        .map(|p| Producto {
            id: p["id"].as_str().unwrap_or_default().to_string(),
            nombre: p["name"].as_str().unwrap_or_default().to_string(),
            descripcion: p["description"].as_str().unwrap_or_default().to_string(),
            precio: p["price"].as_u64().unwrap_or(0),
            categoria: p["category"].as_str().unwrap_or_default().to_string(),
            imagen: None,
        })
        .collect();
    // Solo las que se ven primero bajan su imagen: la destacada, 8 crates y los rangos.
    let rutas: Vec<Option<String>> = lista
        .iter()
        .filter(|p| matches!(p["category"].as_str(), Some("crates" | "rangos")))
        .filter(|p| p["price"].as_u64().unwrap_or(0) > 0)
        .map(|p| p["image"].as_str().map(str::to_string))
        .collect();
    let mut crates = 0;
    for (producto, ruta) in productos.iter_mut().zip(rutas) {
        let quiere = producto.categoria == "rangos" || {
            crates += 1;
            crates <= 9
        };
        if quiere {
            if let Some(ruta) = ruta {
                producto.imagen = imagen(&format!("{WEB}/{}", ruta.trim_start_matches('/')));
            }
        }
    }
    Ok(productos)
}

#[derive(Clone)]
pub struct Paquete {
    pub titulo: String,
    pub autor: String,
    pub descargas: u64,
    pub descripcion: String,
    pub slug: String,
    pub icono: Option<Arc<gpui::Image>>,
    pub captura: Option<Arc<gpui::Image>>,
    /// Uno de los shaders que Fantastic Edition probó ([`SHADERS_PROBADOS`]).
    pub probado: bool,
}

/// Los shaders de Modrinth que Fantastic Edition probó en el juego, en el orden en que salen
/// primero en la pestaña Shaders (antes de lo más descargado).
pub const SHADERS_PROBADOS: [&str; 13] = [
    "complementary-reimagined",
    "complementary-unbound",
    "photon-shader",
    "bsl-shaders",
    "super-duper-vanilla",
    "nostalgia-shader",
    "kappa-shader",
    "eclipseshaders",
    "solas-shader",
    "bliss-shader",
    "rethinking-voxels",
    "makeup-ultra-fast-shaders",
    "sildurs-vibrant-shaders",
];

impl Paquete {
    pub fn enlace(&self, tipo: &str) -> String {
        format!("https://modrinth.com/{tipo}/{}", self.slug)
    }

    pub fn descargas_texto(&self) -> String {
        let n = self.descargas as f64;
        if n >= 1_000_000. {
            format!("{:.1} M", n / 1_000_000.).replace('.', ",")
        } else if n >= 1_000. {
            format!("{:.0} mil", n / 1_000.)
        } else {
            self.descargas.to_string()
        }
    }
}

/// Los más descargados de Modrinth de un tipo (`shader`, `resourcepack`, `datapack`), o los que
/// encajan con `busqueda`. En los shaders, sin búsqueda, primero los que el juego probó
/// ([`SHADERS_PROBADOS`], en su orden) y después los más descargados que no estén ya.
pub fn modrinth(tipo: &str, busqueda: &str) -> Result<Vec<Paquete>, String> {
    let mas = mas_descargados(tipo, busqueda)?;
    if tipo != "shader" || !busqueda.trim().is_empty() {
        return Ok(mas);
    }
    let mut lista = probados().unwrap_or_default();
    for p in mas {
        if !lista.iter().any(|q| q.slug == p.slug) {
            lista.push(p);
        }
    }
    Ok(lista)
}

/// [`SHADERS_PROBADOS`] en Modrinth, en su orden: sus ids (la API de proyectos acepta los slugs)
/// y después la búsqueda filtrada por ellos, que trae el autor y la imagen de cada uno.
fn probados() -> Result<Vec<Paquete>, String> {
    let slugs = format!(
        "[{}]",
        SHADERS_PROBADOS
            .iter()
            .map(|s| format!("\"{s}\""))
            .collect::<Vec<_>>()
            .join(",")
    );
    let proyectos = json(&format!(
        "https://api.modrinth.com/v2/projects?ids={}",
        urlencode(&slugs)
    ))?;
    let ids: Vec<String> = proyectos
        .as_array()
        .ok_or("Modrinth no contestó bien")?
        .iter()
        .filter_map(|p| p["id"].as_str().map(|id| format!("\"project_id:{id}\"")))
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let facetas = format!("[[{}]]", ids.join(","));
    let r = json(&format!(
        "https://api.modrinth.com/v2/search?limit={}&facets={}",
        SHADERS_PROBADOS.len(),
        urlencode(&facetas)
    ))?;
    let mut lista = paquetes(&r)?;
    for p in &mut lista {
        p.probado = true;
    }
    lista.sort_by_key(|p| {
        SHADERS_PROBADOS
            .iter()
            .position(|s| *s == p.slug)
            .unwrap_or(usize::MAX)
    });
    Ok(lista)
}

fn mas_descargados(tipo: &str, busqueda: &str) -> Result<Vec<Paquete>, String> {
    // Los shaders, solo los de Iris u OptiFine: los que el juego sabe abrir (como el navegador de
    // mods del launcher); los demás (Canvas, shaders de núcleo) no funcionan.
    let facetas = if tipo == "shader" {
        r#"[["project_type:shader"],["categories:iris","categories:optifine"]]"#.to_string()
    } else {
        format!("[[\"project_type:{tipo}\"]]")
    };
    let mut url = format!(
        "https://api.modrinth.com/v2/search?limit=7&index=downloads&facets={}",
        urlencode(&facetas)
    );
    if !busqueda.trim().is_empty() {
        url.push_str("&query=");
        url.push_str(&urlencode(busqueda.trim()));
    }
    paquetes(&json(&url)?)
}

/// Los resultados (`hits`) de una búsqueda de Modrinth.
fn paquetes(r: &serde_json::Value) -> Result<Vec<Paquete>, String> {
    let hits = r["hits"].as_array().ok_or("Modrinth no contestó bien")?;
    Ok(hits
        .iter()
        .map(|h| {
            let galeria = h["featured_gallery"]
                .as_str()
                .map(str::to_string)
                .or_else(|| {
                    h["gallery"]
                        .as_array()
                        .and_then(|g| g.first())
                        .and_then(|g| g.as_str())
                        .map(str::to_string)
                });
            Paquete {
                titulo: h["title"].as_str().unwrap_or_default().to_string(),
                autor: h["author"].as_str().unwrap_or_default().to_string(),
                descargas: h["downloads"].as_u64().unwrap_or(0),
                descripcion: h["description"].as_str().unwrap_or_default().to_string(),
                slug: h["slug"].as_str().unwrap_or_default().to_string(),
                icono: h["icon_url"].as_str().and_then(imagen),
                captura: galeria.as_deref().and_then(imagen),
                probado: false,
            }
        })
        .collect())
}

fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

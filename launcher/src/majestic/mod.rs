//! Majestic Launcher: la interfaz propia sobre el launcher. Arriba, la barra con la M, las
//! secciones, tu cuenta y los botones de la ventana; debajo, la pantalla sobre el fondo. Usa el
//! mismo estado que el launcher de siempre (cuentas, versiones, el juego en marcha, su registro),
//! así que iniciar sesión, preparar y jugar son los de siempre. `MAJESTIC_CLASICO=1` abre la
//! interfaz clásica.
use super::*;
use estilo::*;
use gpui::{AnyElement, ClipboardItem};

mod acceso;
mod ajustes;
mod archivos;
mod avisos;
mod barra;
mod comunidad;
mod consola;
mod crear;
mod edicion;
mod encaje;
pub(crate) mod estilo;
mod explorar;
pub(crate) mod fondo;
mod inicio;
mod instalaciones;
mod juego;
mod jugar;
mod mods;
mod mods_instalados;
mod mods_majestic;
mod nativos;
mod novedades;
pub(crate) mod recursos;
mod skins;
pub(crate) mod tema;
mod ventana;
mod versiones;

pub(crate) use fondo::Pase;

/// Si la ventana usa esta interfaz (sí, salvo con `MAJESTIC_CLASICO`).
pub(crate) fn activo() -> bool {
    std::env::var_os("MAJESTIC_CLASICO").is_none()
}

/// La barra de arriba, en píxeles.
pub(crate) const ALTO_TITULO: f32 = 72.;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Pagina {
    #[default]
    Inicio,
    Instalaciones,
    Juego,
    Mods,
    Skins,
    Consola,
    Ajustes,
}

/// La que más tiene que dibujar (la configuración del juego), para `horizon-launcher benchmark`.
pub(crate) const PAGINA_LARGA: usize = 2;

impl Pagina {
    pub(crate) const TODAS: [Pagina; 7] = [
        Pagina::Inicio,
        Pagina::Instalaciones,
        Pagina::Juego,
        Pagina::Mods,
        Pagina::Skins,
        Pagina::Consola,
        Pagina::Ajustes,
    ];

    pub(crate) fn nombre(self) -> &'static str {
        match self {
            Pagina::Inicio => "Inicio",
            Pagina::Instalaciones => "Instancias",
            Pagina::Juego => "Juego",
            Pagina::Mods => "Mods y shaders",
            Pagina::Skins => "Skins",
            Pagina::Consola => "Consola",
            Pagina::Ajustes => "Ajustes",
        }
    }

    pub(crate) fn icono(self) -> &'static str {
        match self {
            Pagina::Inicio => "casa",
            Pagina::Instalaciones => "cubo",
            Pagina::Juego => "barras",
            Pagina::Mods => "pieza",
            Pagina::Skins => "camiseta",
            Pagina::Consola => "terminal",
            Pagina::Ajustes => "engranaje",
        }
    }
}

/// Algo que se pide a internet: lo último que llegó, si se está pidiendo y el último error.
pub(crate) struct Pedido<T> {
    pub dato: Option<T>,
    pub cargando: bool,
    pub error: Option<String>,
    pub cuando: Option<Instant>,
}

impl<T> Default for Pedido<T> {
    fn default() -> Self {
        Self {
            dato: None,
            cargando: false,
            error: None,
            cuando: None,
        }
    }
}

impl<T> Pedido<T> {
    /// Si toca pedirlo: nunca pedido, o pedido hace más de `cada`.
    fn toca(&self, cada: Duration) -> bool {
        !self.cargando && self.cuando.is_none_or(|t| t.elapsed() > cada)
    }
}

/// Lo pedido de `clave`, si se pidió.
pub(crate) fn pedido<'a, K: PartialEq, T>(de: &'a [(K, Pedido<T>)], clave: &K) -> Option<&'a Pedido<T>> {
    de.iter().find(|(k, _)| k == clave).map(|(_, p)| p)
}

/// Apunta que se está pidiendo `clave`; falso si ya se pidió (y no falló).
pub(crate) fn pedir<K: PartialEq, T>(de: &mut Vec<(K, Pedido<T>)>, clave: K) -> bool {
    if let Some(p) = pedido(de, &clave) {
        if p.cargando || p.error.is_none() {
            return false;
        }
        de.retain(|(k, _)| *k != clave);
    }
    let cargando = Pedido {
        cargando: true,
        ..Default::default()
    };
    de.push((clave, cargando));
    true
}

pub(crate) fn llego<K: PartialEq, T>(de: &mut [(K, Pedido<T>)], clave: &K, r: Result<T, String>) {
    if let Some((_, p)) = de.iter_mut().find(|(k, _)| k == clave) {
        p.cargando = false;
        match r {
            Ok(dato) => p.dato = Some(dato),
            Err(e) => p.error = Some(e),
        }
    }
}

#[derive(Default)]
pub(crate) struct Estado {
    pub pagina: Pagina,
    /// La sección abierta de Ajustes.
    pub ajustes: u8,
    /// La skin elegida en la biblioteca y si se ve con brazos finos.
    pub skin: usize,
    pub fino: bool,
    /// La pestaña de Mods (`mods::TIPOS`), y el catálogo y lo instalado en ella.
    pub mods_tipo: usize,
    pub explorar: explorar::Explorar,
    pub paquetes: mods_instalados::Paquetes,
    /// Todo, información, avisos o errores.
    pub filtro: usize,
    pub copiado: Option<(&'static str, Instant)>,
    /// Eligió jugar sin conexión en la pantalla de acceso.
    pub sin_cuenta: bool,
    /// Ya se quitó la bienvenida del launcher clásico y su aviso de «jugando ahora».
    pub preparado: bool,
    /// La consola: su desplazamiento y cuántas líneas tenía (para bajar al final con las nuevas).
    pub consola_scroll: gpui::ScrollHandle,
    pub consola_vistas: usize,
    /// Lo que pasó con el último mod de Majestic añadido, cambiado o quitado.
    pub aviso_hmod: Option<Result<String, String>>,
    /// El catálogo de la comunidad (`comunidad`): lo leído, el filtro elegido, el mod que se está
    /// instalando y lo que pasó con el último.
    pub comunidad: Pedido<Vec<comunidad::Comunidad>>,
    pub comunidad_filtro: usize,
    pub comunidad_instalando: Option<String>,
    /// El mod nativo del catálogo que se instala en cuanto se dé el permiso.
    pub nativo_tras_permiso: Option<String>,
    /// La instalación elegida tiene mods nativos sin compilar para su versión (lo mira JUGAR).
    pub nativos_por_compilar: bool,
    pub aviso_comunidad: Option<Result<String, String>>,
    /// No se pudo dejar de fijar la versión vieja de la instalación: no se vuelve a probar.
    pub sin_seguir: bool,
    /// Tus skins (las que subiste, guardadas en la carpeta del launcher) y lo que pasó al aplicar
    /// la última.
    pub skins_propias: Vec<skins::Propia>,
    pub skins_leidas: bool,
    /// Lo que Inicio cuenta de la instalación elegida (`inicio`): se vuelve a leer cada poco.
    pub shader: Pedido<(std::path::PathBuf, Option<String>)>,
    /// La lista de instalaciones de Inicio está abierta.
    pub elegir_instalacion: bool,
    pub aplicar: Option<skins::Aplicar>,
    /// La configuración del juego (`juego`).
    pub juego: juego::Juego,
    /// Los segundos que lleva la preparación, los del último dibujo.
    pub segundo: Option<u64>,
    /// Las versiones nuevas y sus notas (`novedades`).
    pub novedades: novedades::Novedades,
    /// Lo que se está haciendo con las instancias: renombrar, borrar (`instalaciones`).
    pub instancias: instalaciones::Instancias,
    /// La ventana de una instancia nueva (`crear`).
    pub crear: crear::Creacion,
    /// Los archivos de las instancias, que se bajan antes de jugar (`archivos`).
    pub archivos: archivos::Archivos,
}

impl Launcher {
    /// La ventana entera con la interfaz de Majestic Launcher.
    pub(crate) fn majestic(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.majestic_preparar(cx);
        self.majestic_seguir_ultima();
        self.majestic_adelantar(cx);
        let acceso = self.sign_in.is_some()
            || (self.accounts.accounts.is_empty() && !self.majestic.sin_cuenta);
        let pagina = self.majestic.pagina;
        // Lo de detrás lo dibuja `window_root::Backdrop`, aparte.
        let fondo = if acceso || pagina == Pagina::Inicio {
            window_root::Fondo::Inicio
        } else {
            window_root::Fondo::Trabajo
        };
        self.backdrop.update(cx, |b, cx| {
            b.set(
                window_root::Back {
                    side: c(FONDO),
                    sunset: false,
                    rains: false,
                    dim: false,
                    majestic: Some(fondo),
                    scene: self
                        .settings
                        .majestic_background
                        .as_deref()
                        .and_then(tema::escena),
                },
                cx,
            )
        });
        if window.focused(cx).is_none() {
            window.focus(&self.root_focus, cx);
        }
        let raiz = div()
            .id("majestic")
            .track_focus(&self.root_focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .font_family(LETRA)
            .text_color(c(TINTA));
        if acceso {
            return raiz
                .child(self.majestic_acceso(window, cx))
                .into_any_element();
        }
        let ventana = window.viewport_size();
        let (ancho, alto) = (f32::from(ventana.width), f32::from(ventana.height));
        let contenido: AnyElement = match pagina {
            Pagina::Inicio => self.majestic_inicio(ancho, alto, cx).into_any_element(),
            Pagina::Instalaciones => self.majestic_instalaciones(cx).into_any_element(),
            Pagina::Juego => self.majestic_juego(cx).into_any_element(),
            Pagina::Mods => self.majestic_mods(cx).into_any_element(),
            Pagina::Skins => self.majestic_skins(cx).into_any_element(),
            Pagina::Consola => self.majestic_consola(cx).into_any_element(),
            Pagina::Ajustes => self.majestic_ajustes(cx).into_any_element(),
        };
        let avisos = self.majestic_avisos(cx).map(|aviso| {
            div()
                .absolute()
                .bottom(px(20.))
                .left(px(32.))
                .right(px(32.))
                .flex()
                .justify_center()
                .child(aviso)
        });
        raiz.child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .flex_col()
                .child(self.majestic_barra(ancho, cx))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(contenido)
                        .children(avisos),
                ),
        )
        .children(self.majestic_novedades(ancho, alto, cx))
        .children(self.majestic_crear(ancho, alto, cx))
        .children(self.majestic_permiso_nativos(cx))
        .into_any_element()
    }

    pub(crate) fn majestic_ir(&mut self, pagina: Pagina) {
        self.majestic.pagina = pagina;
        self.majestic.elegir_instalacion = false;
        if pagina == Pagina::Juego {
            self.majestic.juego.releer();
        }
    }

    /// `horizon-launcher benchmark`: pasa a otra pantalla, sin pedir la cuenta.
    pub(crate) fn majestic_medir_pagina(&mut self, pagina: usize) {
        self.majestic.sin_cuenta = true;
        self.majestic_ir(Pagina::TODAS[pagina % Pagina::TODAS.len()]);
    }

    /// `horizon-launcher benchmark`: vuelve a dibujarla en cada fotograma, que es lo que cuesta
    /// desplazarla (GPUI dibuja la ventana entera en cada paso de la rueda).
    pub(crate) fn majestic_medir_lista(&mut self, window: &mut Window) {
        window.request_animation_frame();
    }

    /// Una sola vez: sin la bienvenida del launcher clásico ni su aviso de «jugando ahora» (iba a
    /// servicios que Majestic no tiene).
    fn majestic_preparar(&mut self, cx: &mut Context<Self>) {
        if self.majestic.preparado {
            return;
        }
        self.majestic.preparado = true;
        // Para revisar un color de botón y una escena (capturas): `MAJESTIC_TEMA=oro,portal`.
        if let Ok(t) = std::env::var("MAJESTIC_TEMA") {
            let (acento, escena) = t.split_once(',').unwrap_or((&t, ""));
            tema::usar(acento);
            if tema::escena(escena).is_some() {
                self.settings.majestic_background = Some(escena.to_string());
            }
        }
        // Para revisar una pantalla concreta (capturas): `MAJESTIC_PAGINA=mods`, y
        // `MAJESTIC_SIN_CUENTA=1` para pasar la de acceso sin iniciar sesión.
        if let Ok(p) = std::env::var("MAJESTIC_PAGINA") {
            self.majestic.pagina = match p.as_str() {
                "instalaciones" => Pagina::Instalaciones,
                "juego" => Pagina::Juego,
                "mods" => Pagina::Mods,
                "skins" => Pagina::Skins,
                "consola" => Pagina::Consola,
                "ajustes" => Pagina::Ajustes,
                _ => Pagina::Inicio,
            };
        }
        if std::env::var_os("MAJESTIC_SIN_CUENTA").is_some() {
            self.majestic.sin_cuenta = true;
        }
        if let Some(n) = std::env::var("MAJESTIC_AJUSTES")
            .ok()
            .and_then(|n| n.parse().ok())
        {
            self.majestic.ajustes = n;
        }
        if let Some(n) = std::env::var("MAJESTIC_JUEGO")
            .ok()
            .and_then(|n| n.parse().ok())
        {
            self.majestic.juego.seccion = n;
        }
        if let Some(n) = std::env::var("MAJESTIC_MODS")
            .ok()
            .and_then(|n| n.parse::<usize>().ok())
        {
            // Desde 10, lo instalado: `MAJESTIC_MODS=11`, los shaders que hay.
            self.majestic.mods_tipo = n % 10;
            self.majestic.explorar.instalados = n >= 10;
        }
        horizon_launcher::browser::curseforge::use_key(self.settings.curseforge_key.as_deref());
        // La ventana de una instancia nueva, abierta en una pestaña: `MAJESTIC_CREAR=2`.
        if let Some(n) = std::env::var("MAJESTIC_CREAR")
            .ok()
            .and_then(|n| n.parse().ok())
        {
            self.majestic_crear_en(n, cx);
        }
        if !self.settings.welcomed || !self.settings.ping_off || !self.settings.ping_notice_seen {
            self.settings.welcomed = true;
            self.settings.ping_off = true;
            self.settings.ping_notice_seen = true;
            self.save_settings();
        }
    }

    /// Copia `texto` y deja `que` marcado como copiado un momento.
    pub(crate) fn majestic_copiar(
        &mut self,
        que: &'static str,
        texto: String,
        cx: &mut Context<Self>,
    ) {
        copy_to_clipboard(cx, ClipboardItem::new_string(texto));
        self.majestic.copiado = Some((que, Instant::now()));
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2200))
                .await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub(crate) fn majestic_copiado(&self, que: &str) -> bool {
        self.majestic
            .copiado
            .is_some_and(|(q, t)| q == que && t.elapsed() < Duration::from_millis(2000))
    }

    /// La cuenta que juega: su nombre y su UUID.
    pub(crate) fn majestic_cuenta(&self) -> Option<(String, String)> {
        self.accounts
            .selected()
            .map(|a| (a.name.clone(), a.uuid.clone()))
    }

    /// La cabeza de la cuenta que juega, o un hueco con el icono de usuario si no hay cuenta.
    pub(crate) fn majestic_cabeza(&self, size: f32) -> AnyElement {
        match self.majestic_cuenta() {
            Some((_, uuid)) => self
                .profile_heads
                .draw(Some(&uuid), size, 0., self.scale, &self.theme)
                .into_any_element(),
            None => div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(size))
                .bg(degradado_suave(0.35))
                .child(icono("usuario", size * 0.55, c(TINTA)))
                .into_any_element(),
        }
    }

    /// La cabecera de una pantalla: título, subtítulo y lo que vaya a la derecha.
    pub(crate) fn majestic_cabecera(titulo: &str, subtitulo: String, derecha: Option<Div>) -> Div {
        div()
            .flex_shrink_0()
            .flex()
            .items_end()
            .gap(px(14.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(titular(30., c(TINTA)).child(titulo.to_string()))
                    .children((!subtitulo.is_empty()).then(|| {
                        texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(subtitulo)
                    })),
            )
            .children(derecha)
    }
}

/// El cuerpo de una pantalla, con su margen y desplazable si no cabe.
pub(crate) fn cuerpo(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .px(px(48.))
        .pt(px(32.))
        .pb(px(32.))
        .flex()
        .flex_col()
        .gap(px(20.))
}

/// Abrir un enlace en el navegador.
pub(crate) fn abrir(url: String) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| cx.open_url(&url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_lista_se_pide_una_vez_y_otra_si_fallo() {
        let mut de: Vec<(u8, Pedido<u32>)> = Vec::new();
        assert!(pedir(&mut de, 1));
        assert!(!pedir(&mut de, 1));
        llego(&mut de, &1, Err("sin red".into()));
        assert!(pedir(&mut de, 1));
        llego(&mut de, &1, Ok(7));
        assert!(!pedir(&mut de, 1));
        assert_eq!(pedido(&de, &1).and_then(|p| p.dato), Some(7));
    }
}

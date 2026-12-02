//! Fantastic Launcher: la interfaz de Tierras Fantásticas sobre el launcher (la barra de arriba, la
//! barra de juego de abajo con JUGAR y las pantallas del diseño aprobado). Usa el mismo estado
//! que la interfaz de Horizon (cuentas, versiones, el juego en marcha, su registro), así que
//! iniciar sesión, preparar y jugar son los de siempre. `FANTASTIC_CLASICO=1` abre la de Horizon.
use super::*;
use estilo::*;
use gpui::{AnyElement, ClipboardItem};

mod acceso;
mod ajustes;
mod consola;
mod dock;
pub(crate) mod estilo;
mod fondo;
mod inicio;
mod instalaciones;
mod mods;
mod mods_horizon;
mod nav;
pub(crate) mod recursos;
mod servidor;
mod skins;
mod tienda;
mod versiones;
pub(crate) mod web;

pub(crate) use fondo::fondo;

/// Si la ventana usa esta interfaz (sí, salvo con `FANTASTIC_CLASICO`).
pub(crate) fn activo() -> bool {
    std::env::var_os("FANTASTIC_CLASICO").is_none()
}

/// La barra de arriba y la de abajo, en píxeles.
pub(crate) const ALTO_NAV: f32 = 64.;
pub(crate) const ALTO_DOCK: f32 = 96.;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Pagina {
    #[default]
    Inicio,
    Servidor,
    Skins,
    Mods,
    Tienda,
    Consola,
    Instalaciones,
    Ajustes,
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

#[derive(Default)]
pub(crate) struct Estado {
    pub pagina: Pagina,
    /// La sección abierta de Ajustes.
    pub ajustes: u8,
    /// La skin elegida en la biblioteca y si se ve con brazos finos.
    pub skin: usize,
    pub fino: bool,
    /// La pestaña de Mods y paquetes: 0, los mods de Horizon; desde 1, los tipos de Modrinth
    /// (`mods::TIPOS[mods_tipo - 1]`).
    pub mods_tipo: usize,
    pub mods: [Pedido<Vec<web::Paquete>>; 3],
    /// Crates o rangos.
    pub tienda_tab: usize,
    pub tienda: Pedido<Vec<web::Producto>>,
    pub servidor: Pedido<web::Servidor>,
    /// Todo, información, avisos o errores.
    pub filtro: usize,
    pub copiado: Option<(&'static str, Instant)>,
    /// Eligió jugar sin conexión en la pantalla de acceso.
    pub sin_cuenta: bool,
    /// Ya se quitó la bienvenida de Horizon y su aviso de «jugando ahora».
    pub preparado: bool,
    /// La consola: su desplazamiento y cuántas líneas tenía (para bajar al final con las nuevas).
    pub consola_scroll: gpui::ScrollHandle,
    pub consola_vistas: usize,
    /// El paquete que se está bajando, los que ya se bajaron y lo que pasó con el último.
    pub instalando: Option<String>,
    pub instalados: std::collections::HashSet<String>,
    pub aviso_mods: Option<Result<String, String>>,
    /// Lo que pasó con el último mod de Horizon añadido, cambiado o quitado.
    pub aviso_hmod: Option<Result<String, String>>,
    /// No se pudo dejar de fijar la versión vieja de la instalación: no se vuelve a probar.
    pub sin_seguir: bool,
    /// Las skins que subiste y lo que pasó al aplicar la última.
    pub skins_propias: Vec<skins::Propia>,
    pub aplicar: Option<skins::Aplicar>,
}

impl Launcher {
    /// La ventana entera con la interfaz de Fantastic Launcher.
    pub(crate) fn fantastic(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.fantastic_preparar(cx);
        self.fantastic_seguir_ultima();
        self.fantastic_pedir(cx);
        let acceso = self.sign_in.is_some()
            || (self.accounts.accounts.is_empty() && !self.fantastic.sin_cuenta);
        let pagina = self.fantastic.pagina;
        // Lo de detrás (el paisaje, la nieve) lo dibuja `window_root::Backdrop`, aparte, para que
        // la nieve no vuelva a dibujar el launcher en cada fotograma.
        let nieve = !self.settings.reduce_motion.unwrap_or(false);
        let fondo = if acceso || pagina == Pagina::Inicio {
            window_root::Fondo::Escena { nieve }
        } else {
            window_root::Fondo::Borroso
        };
        self.backdrop.update(cx, |b, cx| {
            b.set(
                window_root::Back {
                    side: c(FONDO),
                    sunset: false,
                    rains: false,
                    dim: false,
                    fantastic: Some(fondo),
                },
                cx,
            )
        });
        if self.opening.is_none() && window.focused(cx).is_none() {
            window.focus(&self.root_focus, cx);
        }
        let raiz = div()
            .id("fantastic")
            .track_focus(&self.root_focus)
            .relative()
            .size_full()
            .overflow_hidden()
            .font_family(FIGTREE)
            .text_color(c(TINTA));
        if acceso {
            return raiz
                .child(self.fantastic_acceso(window, cx))
                .into_any_element();
        }
        let contenido: AnyElement = match pagina {
            Pagina::Inicio => self.fantastic_inicio(cx).into_any_element(),
            Pagina::Servidor => self.fantastic_servidor(cx).into_any_element(),
            Pagina::Skins => self.fantastic_skins(cx).into_any_element(),
            Pagina::Mods => self.fantastic_mods(cx).into_any_element(),
            Pagina::Tienda => self.fantastic_tienda(cx).into_any_element(),
            Pagina::Consola => self.fantastic_consola(cx).into_any_element(),
            Pagina::Instalaciones => self.fantastic_instalaciones(cx).into_any_element(),
            Pagina::Ajustes => self.fantastic_ajustes(cx).into_any_element(),
        };
        raiz.child(
            div()
                .absolute()
                .top(px(ALTO_NAV))
                .bottom(px(ALTO_DOCK))
                .left_0()
                .right_0()
                .child(contenido),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .child(self.fantastic_nav(pagina == Pagina::Inicio, window, cx)),
        )
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .child(self.fantastic_dock(cx)),
        )
        .children(self.fantastic_error(cx).map(|aviso| {
            div()
                .absolute()
                .bottom(px(ALTO_DOCK + 12.))
                .left(px(24.))
                .right(px(24.))
                .flex()
                .justify_center()
                .child(aviso)
        }))
        .into_any_element()
    }

    /// Lo último que falló al jugar, descargar o preparar, dicho encima de la barra de JUGAR (la
    /// interfaz no lo enseñaba en ninguna parte). Pulsarlo lo quita.
    fn fantastic_error(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let texto_error = self
            .client_error
            .clone()
            .map(|e| format!("No se pudo abrir el juego: {e}"))
            .or_else(|| {
                self.prepare_error
                    .clone()
                    .map(|e| format!("No se pudo preparar el juego: {e}"))
            })
            .or_else(|| {
                self.install_error.as_ref().map(|(tag, e)| {
                    format!(
                        "No se pudo descargar {}: {e}",
                        versiones::nombre_version(tag)
                    )
                })
            })?;
        Some(
            div()
                .id("fantastic-error")
                .max_w(px(900.))
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(18.))
                .py(px(12.))
                .rounded(px(12.))
                .bg(ca(0x2a0d0d, 0.94))
                .border_1()
                .border_color(ca(0xff9f9a, 0.5))
                .cursor_pointer()
                .child(icono("info", 16., c(0xff9f9a)))
                .child(
                    texto(13.5, FontWeight::BOLD, c(0xffd5d2))
                        .flex_1()
                        .line_height(px(19.))
                        .child(texto_error),
                )
                .child(icono("cerrar", 14., c(0xffd5d2)))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.client_error = None;
                    this.prepare_error = None;
                    this.install_error = None;
                    cx.notify();
                })),
        )
    }

    pub(crate) fn fantastic_ir(&mut self, pagina: Pagina) {
        self.fantastic.pagina = pagina;
    }

    /// Una sola vez: sin la bienvenida de Horizon ni su aviso de «jugando ahora» (iba a sus
    /// servidores, que ya no existen).
    fn fantastic_preparar(&mut self, _cx: &mut Context<Self>) {
        if self.fantastic.preparado {
            return;
        }
        self.fantastic.preparado = true;
        // Para revisar una pantalla concreta (capturas): `FANTASTIC_PAGINA=servidor`, y
        // `FANTASTIC_SIN_CUENTA=1` para pasar la de acceso sin iniciar sesión.
        if let Ok(p) = std::env::var("FANTASTIC_PAGINA") {
            self.fantastic.pagina = match p.as_str() {
                "servidor" => Pagina::Servidor,
                "skins" => Pagina::Skins,
                "mods" => Pagina::Mods,
                "tienda" => Pagina::Tienda,
                "consola" => Pagina::Consola,
                "instalaciones" => Pagina::Instalaciones,
                "ajustes" => Pagina::Ajustes,
                _ => Pagina::Inicio,
            };
        }
        if std::env::var_os("FANTASTIC_SIN_CUENTA").is_some() {
            self.fantastic.sin_cuenta = true;
        }
        if let Some(n) = std::env::var("FANTASTIC_AJUSTES")
            .ok()
            .and_then(|n| n.parse().ok())
        {
            self.fantastic.ajustes = n;
        }
        if !self.settings.welcomed || !self.settings.ping_off || !self.settings.ping_notice_seen {
            self.settings.welcomed = true;
            self.settings.ping_off = true;
            self.settings.ping_notice_seen = true;
            self.save_settings();
        }
    }

    /// Lo que la pantalla de ahora necesita de internet.
    fn fantastic_pedir(&mut self, cx: &mut Context<Self>) {
        if self.fantastic.servidor.toca(Duration::from_secs(60)) {
            self.fantastic.servidor.cargando = true;
            cx.spawn(async move |this, cx| {
                let r = cx.background_spawn(async move { web::servidor() }).await;
                let _ = this.update(cx, |this, cx| {
                    let p = &mut this.fantastic.servidor;
                    p.cargando = false;
                    p.cuando = Some(Instant::now());
                    match r {
                        Ok(s) => {
                            p.dato = Some(s);
                            p.error = None;
                        }
                        Err(e) => p.error = Some(e),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        if self.fantastic.pagina == Pagina::Tienda
            && self.fantastic.tienda.toca(Duration::from_secs(600))
        {
            self.fantastic.tienda.cargando = true;
            cx.spawn(async move |this, cx| {
                let r = cx.background_spawn(async move { web::tienda() }).await;
                let _ = this.update(cx, |this, cx| {
                    let p = &mut this.fantastic.tienda;
                    p.cargando = false;
                    p.cuando = Some(Instant::now());
                    match r {
                        Ok(s) => {
                            p.dato = Some(s);
                            p.error = None;
                        }
                        Err(e) => p.error = Some(e),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        let tipo = self.fantastic.mods_tipo.saturating_sub(1);
        if self.fantastic.pagina == Pagina::Mods
            && self.fantastic.mods_tipo > 0
            && self.fantastic.mods[tipo].toca(Duration::from_secs(1800))
        {
            self.fantastic.mods[tipo].cargando = true;
            let clase = mods::TIPOS[tipo].0;
            cx.spawn(async move |this, cx| {
                let r = cx
                    .background_spawn(async move { web::modrinth(clase, "") })
                    .await;
                let _ = this.update(cx, |this, cx| {
                    let p = &mut this.fantastic.mods[tipo];
                    p.cargando = false;
                    p.cuando = Some(Instant::now());
                    match r {
                        Ok(s) => {
                            p.dato = Some(s);
                            p.error = None;
                        }
                        Err(e) => p.error = Some(e),
                    }
                    cx.notify();
                });
            })
            .detach();
        }
    }

    /// Copia `texto` y deja `que` marcado como copiado un momento.
    pub(crate) fn fantastic_copiar(
        &mut self,
        que: &'static str,
        texto: String,
        cx: &mut Context<Self>,
    ) {
        copy_to_clipboard(cx, ClipboardItem::new_string(texto));
        self.fantastic.copiado = Some((que, Instant::now()));
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2200))
                .await;
            let _ = this.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    pub(crate) fn fantastic_copiado(&self, que: &str) -> bool {
        self.fantastic
            .copiado
            .is_some_and(|(q, t)| q == que && t.elapsed() < Duration::from_millis(2000))
    }

    /// La cuenta que juega: su nombre y su UUID.
    pub(crate) fn fantastic_cuenta(&self) -> Option<(String, String)> {
        self.accounts
            .selected()
            .map(|a| (a.name.clone(), a.uuid.clone()))
    }

    /// La cabeza de la cuenta que juega, o la del explorador si no hay cuenta.
    pub(crate) fn fantastic_cabeza(&self, size: f32) -> AnyElement {
        match self.fantastic_cuenta() {
            Some((_, uuid)) => self
                .profile_heads
                .draw(Some(&uuid), size, self.scale, &self.theme)
                .into_any_element(),
            None => imagen("cabeza-explorador.png")
                .size(px(size))
                .into_any_element(),
        }
    }

    /// La cabecera de una pantalla de trabajo: título, subtítulo y lo que vaya a la derecha.
    pub(crate) fn fantastic_cabecera(titulo: &str, subtitulo: String, derecha: Option<Div>) -> Div {
        div()
            .flex_shrink_0()
            .flex()
            .items_end()
            .gap(px(14.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(titular(26., c(TINTA)).child(titulo.to_string()))
                    .child(texto(14., FontWeight::NORMAL, c(SUAVE)).child(subtitulo)),
            )
            .children(derecha)
    }
}

/// El nombre de una instalación en pantalla: la que el launcher crea sola se llamaba «Horizon».
pub(crate) fn nombre_instalacion(nombre: &str) -> String {
    if nombre == "Horizon" {
        "Tierras Fantásticas".into()
    } else {
        nombre.to_string()
    }
}

/// El cuerpo de una pantalla de trabajo, con su margen y desplazable si no cabe.
pub(crate) fn cuerpo(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .px(px(56.))
        .pt(px(28.))
        .pb(px(24.))
        .flex()
        .flex_col()
        .gap(px(18.))
}

/// Abrir un enlace en el navegador.
pub(crate) fn abrir(url: String) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, _, cx| cx.open_url(&url)
}

//! Lo que pasó al jugar, encima de la barra de JUGAR, en español: los avisos que no paran el
//! juego (juegas sin conexión: se juega igual, en ámbar), los errores que sí (no se pudo abrir,
//! preparar o descargar, en rojo) y la tarjeta de cuando el juego se cerró de golpe, con su
//! informe. Antes todo salía en rojo como «No se pudo abrir el juego», también «Playing offline»,
//! que solo avisa, y un cierre de golpe no se veía: parecía que el launcher no dejaba jugar.
use super::*;

/// El nombre del proyecto del que sale este, que ningún texto enseña (partido, para que `marca.py` no
/// lo cambie por el nuestro).
pub(super) const ORIGEN: &str = concat!("Hori", "zon");

/// Los errores del navegador de mods y de las descargas, en español y sin lo que solo entiende un
/// programador; los demás, como vienen.
pub(super) fn en_espanol(e: &str) -> String {
    let e = e.trim();
    let hay = |que: &str| e.contains(que);
    if hay("No connection") || hay("Connection") || hay("Dns Failed") {
        return "Sin conexión a internet.".into();
    }
    if let Some((quien, resto)) = e.split_once(" has no version for Minecraft ") {
        let resto = resto.trim_end_matches('.').replace(" with ", " con ");
        return format!("{quien} no tiene versión para Minecraft {resto}.");
    }
    if let Some((quien, resto)) = e.split_once(" has no loader for Minecraft ") {
        return format!("{quien} no tiene versión para Minecraft {resto}");
    }
    if hay("needs version") {
        return "No va con la versión de otro mod que ya tienes instalado.".into();
    }
    if hay("doesn't match") || hay("is not the one") {
        return "Un archivo no llegó bien. Prueba otra vez.".into();
    }
    if hay("Wait for the current operation") {
        return "Espera a que termine lo que se está instalando.".into();
    }
    if hay("refused the launcher's API key") {
        return "CurseForge no acepta esa clave.".into();
    }
    if hay("No space left") || hay("os error 112") {
        return "No queda espacio en el disco.".into();
    }
    e.into()
}

/// Cómo se dice un mensaje: un aviso deja jugar, un error no.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Tipo {
    Aviso,
    Error,
}

/// Sin la app de Microsoft de Majestic Launcher no se renueva la sesión: el juego abre igual.
const SIN_APP: &str = "El launcher aún no puede renovar tu sesión de Microsoft. Tus mundos \
     funcionan; los servidores online piden la sesión.";

/// Si `texto` es el mensaje `ingles` del launcher de Majestic, traducido o no.
fn es(texto: &str, ingles: &str) -> bool {
    texto == ingles || texto == crate::i18n::tr(ingles)
}

/// Cómo se dice `e`, lo que el launcher de Majestic deja en `client_error` al jugar.
pub(super) fn del_juego(e: &str) -> (Tipo, String) {
    // `developer_play`: el juego se abre igual, sin la sesión.
    if let Some(por_que) = e.strip_prefix("Playing offline: ") {
        let por_que = if es(por_que, horizon_launcher::account::NOT_CONFIGURED) {
            SIN_APP
        } else {
            por_que
        };
        return (Tipo::Aviso, format!("Juegas sin conexión. {por_que}"));
    }
    if es(e, horizon_launcher::developer_offline::NOTICE) {
        return (
            Tipo::Aviso,
            "Juegas sin cuenta: solo un jugador, sin servidores.".into(),
        );
    }
    // `account::take_unsaved`: la sesión renovada no se guardó, pero se juega.
    if e.contains("couldn't be saved in the keychain") {
        return (
            Tipo::Aviso,
            "Juegas, pero tu sesión renovada no se pudo guardar: puede que la próxima vez \
             tengas que iniciar sesión otra vez."
                .into(),
        );
    }
    (Tipo::Error, format!("No se pudo abrir el juego: {e}"))
}

/// `resumen` de un cierre de golpe con su comienzo en español: «Exited with exit status: 1» es
/// «Se cerró con el código 1» (el resto, el error del informe, se deja como lo escribió el juego).
fn salida(resumen: &str) -> String {
    match resumen.strip_prefix("Exited with exit status: ") {
        Some(resto) => format!("Se cerró con el código {resto}"),
        None => resumen.to_string(),
    }
}

/// Lo primero de `s`, `n` caracteres como mucho.
fn corto(s: &str, n: usize) -> String {
    let mut chars = s.chars();
    let mut out: String = chars.by_ref().take(n).collect();
    if chars.next().is_some() {
        out.push('…');
    }
    out
}

impl Launcher {
    /// Los avisos de encima de la barra de JUGAR: el cierre de golpe primero, luego el último
    /// error (abrir, preparar, descargar) o, mientras se juega, el aviso de cómo se juega.
    pub(super) fn majestic_avisos(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let jugando = self.client.is_some() || self.starting_client.is_some();
        let crash = self.crash.clone();
        let mensaje = self
            .client_error
            .as_deref()
            .map(del_juego)
            // Un aviso es de la partida en marcha: cuando se cierra ya no dice nada.
            .filter(|(tipo, _)| *tipo == Tipo::Error || (jugando && crash.is_none()))
            .or_else(|| {
                self.prepare_error
                    .as_ref()
                    .map(|e| (Tipo::Error, format!("No se pudo preparar el juego: {e}")))
            })
            .or_else(|| {
                self.native_error.as_ref().map(|e| {
                    (
                        Tipo::Error,
                        format!("No se pudieron compilar los mods nativos: {e}"),
                    )
                })
            })
            .or_else(|| {
                self.install_error.as_ref().map(|(tag, e)| {
                    (
                        Tipo::Error,
                        format!(
                            "No se pudo descargar {}: {e}",
                            versiones::nombre_version(tag)
                        ),
                    )
                })
            });
        if crash.is_none() && mensaje.is_none() {
            return None;
        }
        let mut columna = div()
            .w_full()
            .max_w(px(900.))
            .flex()
            .flex_col()
            .gap(px(10.));
        if let Some(crash) = crash {
            columna = columna.child(self.majestic_cierre(crash, cx));
        }
        if let Some((tipo, texto_mensaje)) = mensaje {
            let (fondo, borde, letra) = match tipo {
                Tipo::Aviso => (0x2a1c08, AMBAR, 0xffe9b8),
                Tipo::Error => (0x2a0a18, ROJO, ROJO_TEXTO),
            };
            columna = columna.child(
                div()
                    .id("majestic-aviso")
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .px(px(18.))
                    .py(px(12.))
                    .rounded(px(4.))
                    .bg(ca(fondo, 0.94))
                    .border_1()
                    .border_color(ca(borde, 0.5))
                    .cursor_pointer()
                    .child(icono("info", 16., c(borde)))
                    .child(
                        texto(13.5, FontWeight::BOLD, c(letra))
                            .flex_1()
                            // Sin esto el texto no se parte en líneas y se sale de la caja.
                            .min_w_0()
                            .line_height(px(19.))
                            .child(texto_mensaje),
                    )
                    .child(icono("cerrar", 14., c(letra)))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.client_error = None;
                        this.prepare_error = None;
                        this.install_error = None;
                        this.native_error = None;
                        cx.notify();
                    })),
            );
        }
        Some(columna)
    }

    /// El juego se cerró de golpe: por qué (lo primero del informe) y el informe para mandarlo.
    fn majestic_cierre(&mut self, crash: Crash, cx: &mut Context<Self>) -> Div {
        let mut acciones = div().flex().flex_wrap().gap(px(10.)).mt(px(4.));
        if let Some(informe) = crash.report.clone() {
            let abrir = informe.clone();
            acciones = acciones
                .child(
                    boton("cierre-ver", Tono::Secundario, Tam::Chico)
                        .child(icono("ojo", 14., c(Tono::Secundario.letra())))
                        .child("Ver el informe")
                        .on_click(move |_, _, cx| crate::glass_toast::open(cx, &abrir)),
                )
                .child(
                    boton("cierre-copiar", Tono::Secundario, Tam::Chico)
                        .child(icono("copiar", 14., c(Tono::Secundario.letra())))
                        .child(if crash.copied {
                            "Copiado"
                        } else {
                            "Copiar el informe"
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Ok(texto) = std::fs::read_to_string(&informe) {
                                copy_to_clipboard(cx, ClipboardItem::new_string(texto));
                                if let Some(crash) = &mut this.crash {
                                    crash.copied = true;
                                }
                            }
                            cx.notify();
                        })),
                );
        }
        acciones = acciones
            .child(
                boton("cierre-registros", Tono::Secundario, Tam::Chico)
                    .child(icono("carpeta", 14., c(Tono::Secundario.letra())))
                    .child("Abrir los registros")
                    .on_click(|_, _, cx| {
                        let carpeta = backend::logs_dir();
                        let _ = std::fs::create_dir_all(&carpeta);
                        crate::glass_toast::open(cx, &carpeta);
                    }),
            )
            .child(
                boton("cierre-cerrar", Tono::Secundario, Tam::Chico)
                    .child("Cerrar")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.crash = None;
                        cx.notify();
                    })),
            );
        let por_que = if crash.leases_refused {
            "Otra partida o el launcher aún usaban la carpeta de la instancia. Cierra el juego \
             que siga abierto y pulsa JUGAR otra vez."
                .to_string()
        } else if crash.summary.is_empty() {
            "No dejó un motivo. Pulsa JUGAR otra vez; si se repite, copia el informe y mándalo."
                .to_string()
        } else {
            corto(&salida(&crash.summary), 320)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .px(px(20.))
            .py(px(16.))
            .rounded(px(4.))
            .bg(ca(0x2a0a18, 0.95))
            .border_1()
            .border_color(ca(ROJO, 0.5))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(icono("info", 17., c(ROJO)))
                    .child(
                        texto(15., FontWeight::EXTRA_BOLD, c(0xffe6ea))
                            .child("El juego se cerró de golpe"),
                    ),
            )
            .child(
                texto(13., FontWeight::NORMAL, c(ROJO_TEXTO))
                    .min_w_0()
                    .line_height(px(19.))
                    .child(por_que),
            )
            .child(acciones)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jugar_sin_la_app_de_microsoft_es_un_aviso_y_lo_demas_un_error() {
        let sin_app = format!(
            "Playing offline: {}",
            horizon_launcher::account::NOT_CONFIGURED
        );
        assert_eq!(
            del_juego(&sin_app),
            (Tipo::Aviso, format!("Juegas sin conexión. {SIN_APP}"))
        );
        assert_eq!(del_juego("Playing offline: no network").0, Tipo::Aviso);
        assert_eq!(
            del_juego("This instance no longer exists. Choose another instance to play."),
            (
                Tipo::Error,
                "No se pudo abrir el juego: This instance no longer exists. Choose another \
                 instance to play."
                    .into()
            )
        );
    }

    #[test]
    fn los_errores_de_mods_se_dicen_en_espanol() {
        assert_eq!(
            en_espanol("JEI has no version for Minecraft 1.20.1 with Forge."),
            "JEI no tiene versión para Minecraft 1.20.1 con Forge."
        );
        assert_eq!(
            en_espanol("No connection to Modrinth: Dns Failed"),
            "Sin conexión a internet."
        );
        assert_eq!(en_espanol("Falta espacio"), "Falta espacio");
    }
}

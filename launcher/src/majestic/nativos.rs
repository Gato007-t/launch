//! Los mods nativos en la interfaz de Majestic: código Rust que se compila con el juego.
//!
//! Se compilan en el PC del jugador con el SDK de la versión que juega, que Majestic Edition
//! publica con cada versión (`.github/workflows/juego-windows.yml`, `dist/majestic.rs`). El camino
//! es el del launcher de siempre (`native_mods`, `build_mode.rs`, `native_consent.rs`): aquí solo
//! cambia cómo se ve.
//!
//! - JUGAR, con mods nativos encendidos que aún no se han compilado para esta versión, dice
//!   «COMPILAR Y JUGAR»: los compila (la primera vez baja también el compilador) y abre el juego.
//! - Antes de instalar el primero, y antes de compilar un mod que aún no se permitió, se pide el
//!   permiso ([`Launcher::majestic_permiso_nativos`]): son programas que corren con los permisos
//!   del jugador.
//! - Un mod hecho para otra versión se compila si encaja (usa solo la API y nada de lo que usa
//!   cambió); si no, se queda instalado y fuera de la compilación, con el porqué en Mods.
//! - Un juego con mods nativos es el que se compila con el SDK, que va sin DLSS (el DLSS de NVIDIA
//!   se enlaza con una biblioteca de Microsoft que la cadena del SDK no enlaza): lo dice la página.
use super::*;
use crate::native_consent::PendingConsent;
use horizon_launcher::native_status::State;

impl Launcher {
    /// Si la instalación elegida tiene mods nativos encendidos que hay que compilar antes de
    /// jugar (ninguno compilado aún para esta versión, o alguno cambió).
    pub(super) fn majestic_nativos_por_compilar(&mut self, cx: &mut Context<Self>) -> bool {
        self.mods_load();
        let Some(instalacion) = self
            .selected_instance()
            .filter(|i| i.java.is_none())
            .cloned()
        else {
            return false;
        };
        matches!(
            self.native_state_of(&instalacion, cx),
            Some(State::NotBuilt | State::Outdated)
        )
    }

    /// Si se están compilando los mods nativos ahora, y por cuánto va (0-1).
    pub(super) fn majestic_compilando(&self) -> Option<(String, Option<f32>)> {
        self.native_step.as_ref()?;
        let texto = if self.native_stopping {
            "Parando la compilación…".to_string()
        } else {
            match self.native_progress {
                Some(p) => format!("Compilando mods {} %", crate::build_mode::percent(Some(p))),
                None => "Compilando mods…".to_string(),
            }
        };
        let p = self
            .native_progress
            .map(|p| crate::build_mode::percent(Some(p)) as f32 / 100.);
        Some((texto, p))
    }

    /// COMPILAR Y JUGAR: compila los mods nativos de la instalación elegida (pidiendo antes el
    /// permiso si hace falta) y, si salió bien, abre el juego.
    pub(super) fn majestic_compilar_y_jugar(&mut self) {
        if self.play_blocked_by_migration() {
            return;
        }
        self.native_error = None;
        self.play_after_build = self.selected_instance().map(|i| i.id.clone());
        if self.settings.native_mods_allowed_at.is_some() {
            self.build_native();
        } else {
            self.request_native_build_consent();
        }
    }

    /// Instalar un mod nativo del catálogo: si nunca se permitieron, primero el permiso.
    pub(super) fn majestic_instalar_nativo(&mut self, id: String, cx: &mut Context<Self>) {
        if self.settings.native_mods_allowed_at.is_none() {
            self.majestic.nativo_tras_permiso = Some(id.clone());
            self.pending_consent = Some(PendingConsent::Install(
                crate::mods_page::InstallRequest::Installed(
                    horizon_launcher::browser::SourceId::Horizon,
                    id,
                ),
            ));
            return;
        }
        self.majestic_instalar_comunidad(id, cx);
    }

    /// El permiso para los mods nativos, encima de todo, mientras se pide.
    pub(super) fn majestic_permiso_nativos(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let pendiente = self.pending_consent.as_ref()?;
        let compilar = matches!(pendiente, PendingConsent::Build(..));
        let nombres = match pendiente {
            PendingConsent::Install(_) => self
                .majestic
                .nativo_tras_permiso
                .as_ref()
                .and_then(|id| {
                    self.majestic
                        .comunidad
                        .dato
                        .as_ref()?
                        .iter()
                        .find(|m| &m.id == id)
                        .map(|m| m.titulo.clone())
                })
                .unwrap_or_else(|| pendiente.name()),
            _ => pendiente.name(),
        };
        let bytes = horizon_launcher::rust_toolchain::host().map(|h| h.download_bytes());
        let compilador = horizon_launcher::rust_toolchain::installed().is_none();
        let mut cuerpo = div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .size(px(48.))
                    .rounded(px(14.))
                    .bg(ca(AMBAR, 0.14))
                    .border_1()
                    .border_color(ca(AMBAR, 0.4))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icono("rayo", 24., c(AMBAR))),
            )
            .child(titular(26., c(TINTA)).child("¿Permitir mods nativos?"));
        if !nombres.trim().is_empty() {
            cuerpo = cuerpo.child(texto(15., FontWeight::BOLD, c(LILA)).child(nombres));
        }
        cuerpo = cuerpo.child(
            texto(14., FontWeight::NORMAL, c(SUAVE))
                .line_height(px(21.))
                .child(
                    "Los mods nativos son programas que corren dentro de tu juego, compilados con \
                     él. Como cualquier programa que instalas, pueden leer y cambiar tus archivos: \
                     permítelos solo si confías en quien los hizo.",
                ),
        );
        if compilar {
            let mut nota = String::from(
                "Se compilan una vez para esta versión del juego (unos minutos) y luego se abre \
                 el juego.",
            );
            if compilador {
                if let Some(bytes) = bytes {
                    nota.push_str(&format!(
                        " La primera vez Majestic baja el compilador de Rust ({}).",
                        crate::storage::format_bytes(bytes)
                    ));
                }
            }
            cuerpo = cuerpo.child(
                texto(13.5, FontWeight::NORMAL, c(TENUE))
                    .line_height(px(20.))
                    .child(nota),
            );
        }
        cuerpo = cuerpo.child(
            texto(13., FontWeight::NORMAL, c(AMBAR))
                .line_height(px(19.))
                .child(
                    "Con mods nativos el juego se compila sin DLSS por ahora (la generación de \
                     fotogramas y el escalado de NVIDIA vuelven al quitarlos).",
                ),
        );
        if let Some(error) = self.consent_error.clone() {
            cuerpo = cuerpo.child(texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO)).child(error));
        }
        if bytes.is_none() {
            cuerpo = cuerpo.child(
                texto(13.5, FontWeight::BOLD, c(ROJO_TEXTO))
                    .child("En este ordenador no se pueden compilar mods nativos."),
            );
        }
        let cancelar = boton("nativos-cancelar", Tono::Secundario, Tam::Normal)
            .child("Cancelar")
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.majestic.nativo_tras_permiso = None;
                this.cancel_native_consent();
                cx.notify();
            }));
        let permitir = boton("nativos-permitir", Tono::Principal, Tam::Normal).child(if compilar {
            "Permitir y compilar"
        } else {
            "Permitir"
        });
        let permitir = if bytes.is_none() {
            apagado(permitir)
        } else {
            permitir.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.majestic_permitir_nativos(cx);
                cx.notify();
            }))
        };
        cuerpo = cuerpo.child(
            div()
                .flex()
                .justify_end()
                .gap(px(12.))
                .mt(px(6.))
                .child(cancelar)
                .child(permitir),
        );
        Some(
            div()
                .id("nativos-permiso")
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(ca(FONDO, 0.72))
                .child(
                    div()
                        .w(px(540.))
                        .p(px(30.))
                        .rounded(px(20.))
                        .bg(c(PANEL))
                        .border_1()
                        .border_color(ca(VIOLETA, 0.45))
                        .shadow(vec![sombra(0., 18., 60., ca(0x000000, 0.6))])
                        .child(cuerpo),
                ),
        )
    }

    /// «Permitir»: lo mismo que el permiso del launcher de siempre (se guarda antes de hacer
    /// nada) y luego lo que se pidió: compilar, o instalar el mod del catálogo.
    fn majestic_permitir_nativos(&mut self, cx: &mut Context<Self>) {
        let home = self.mods.home();
        match crate::native_consent::resolve(
            &mut self.pending_consent,
            true,
            true,
            &mut self.settings,
            &home,
        ) {
            Err(error) => self.consent_error = Some(error),
            Ok(None) => {}
            Ok(Some(accion)) => {
                self.consent_error = None;
                self.storage_revoke_error = None;
                match accion {
                    PendingConsent::Build(..) => {
                        let (base, back_up) = self.native_consent_build.take().unwrap_or_default();
                        self.build_native_on(base, back_up);
                    }
                    PendingConsent::Install(request) => {
                        match self.majestic.nativo_tras_permiso.take() {
                            Some(id) => self.majestic_instalar_comunidad(id, cx),
                            None => self.mods_install(request),
                        }
                    }
                    PendingConsent::Toggle(entry) => self.mods_switch(&entry),
                    PendingConsent::Github(found, only) => self.github_install(found, only),
                    PendingConsent::Local(m) => {
                        self.mods.message =
                            horizon_launcher::browser::java::set_enabled(&home, &m.id, true)
                                .err()
                                .map(Err);
                        self.instance_mods_changed();
                    }
                }
            }
        }
    }

    /// Lo que dice un mod nativo instalado en Mods: cómo llega al juego de esta versión.
    pub(super) fn majestic_nota_nativo(&self, id: &str, cx: &mut Context<Self>) -> String {
        let foto = self.native_row_snapshot(cx);
        if let Some(refusal) = &foto.routes.unavailable {
            return format!("Sin SDK para esta versión todavía: {refusal}");
        }
        match foto
            .routes
            .mods
            .iter()
            .find(|(m, _)| m == id)
            .map(|(_, r)| r)
        {
            Some(horizon_launcher::native_mods::Route::Prebuilt) => match foto.mod_unbuilt(id) {
                Some(true) => "Hecho para esta versión. Se compila al pulsar JUGAR.".into(),
                Some(false) => "Hecho para esta versión. Compilado: listo para jugar.".into(),
                None => "Hecho para esta versión.".into(),
            },
            Some(horizon_launcher::native_mods::Route::Fits { line }) => {
                match foto.mod_unbuilt(id) {
                    Some(true) => format!("{line} Se compila al pulsar JUGAR."),
                    _ => line.clone(),
                }
            }
            // Hecho para otra versión: solo la compilación dice si sirve (si falla, se queda
            // fuera del juego), y la línea lo explica.
            Some(horizon_launcher::native_mods::Route::Untested { line }) => {
                match foto.mod_unbuilt(id) {
                    Some(true) => format!("{line} Se compila al pulsar JUGAR."),
                    _ => line.clone(),
                }
            }
            Some(horizon_launcher::native_mods::Route::Unfit { headline, line, .. }) => {
                format!("{headline} {line}")
            }
            Some(horizon_launcher::native_mods::Route::Invalid { reason }) => reason.clone(),
            None => "Mirando si encaja con esta versión…".into(),
        }
    }
}

//! Iniciar sesión (la primera vez, o al cambiar de cuenta): la tarjeta a un lado y el paisaje
//! libre. Es el inicio de sesión de Microsoft del launcher: un código que se escribe en
//! microsoft.com/link; la contraseña nunca pasa por aquí.
use super::*;
use horizon_launcher::account::SignInState;

impl Launcher {
    pub(super) fn fantastic_acceso(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let estado = self.sign_in_state.clone();
        let paso = match &estado {
            None | Some(SignInState::Starting) | Some(SignInState::Done(Err(_))) => 1,
            Some(SignInState::Code(_)) | Some(SignInState::Working(_)) => 2,
            Some(SignInState::Done(Ok(_))) => 3,
        };
        let marca = |n: usize, nombre: &str| {
            let color = if n < paso {
                c(VERDE_AGUA_TEXTO)
            } else if n == paso {
                c(ORO)
            } else {
                ca(0xffffff, 0.2)
            };
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(rombo(9., color))
                .child(
                    texto(
                        10.5,
                        FontWeight::EXTRA_BOLD,
                        if n <= paso { c(0xf3dca0) } else { c(0x6f7889) },
                    )
                    .child(espaciado(&nombre.to_uppercase())),
                )
        };
        let raya = || div().w(px(28.)).h(px(1.)).bg(ca(ORO, 0.35));
        // Sin app de Microsoft propia (la registra el dueño), esta compilación no puede iniciar sesión.
        let sin_app = horizon_launcher::account::client_id().is_none();
        let pasos = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .mt(px(20.))
            .mb(px(22.))
            .child(marca(1, "Cuenta"))
            .child(raya())
            .child(marca(2, "Código"))
            .child(raya())
            .child(marca(3, "Listo"));

        let cuerpo: Div = match estado {
            Some(SignInState::Code(codigo)) => {
                let url = codigo.verification_uri.clone();
                let user_code = codigo.user_code.clone();
                let copiado = self.fantastic_copiado("codigo");
                let mut letras = div().flex().gap(px(8.)).justify_center();
                for letra in user_code.chars() {
                    letras = letras.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(42.))
                            .h(px(56.))
                            .bg(ca(ORO, 0.06))
                            .border_1()
                            .border_color(ca(ORO, 0.45))
                            .font_family("Geist Mono")
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(26.))
                            .text_color(c(0xffe3a1))
                            .child(letra.to_string()),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(titular(24., c(0xffffff)).child("Confirma en tu navegador"))
                    .child(
                        texto(14.5, FontWeight::NORMAL, c(0xc3cad6))
                            .mt(px(10.))
                            .mb(px(22.))
                            .text_center()
                            .child(format!("Abre {url} y escribe este código:")),
                    )
                    .child(letras)
                    .child(
                        div()
                            .flex()
                            .gap(px(12.))
                            .mt(px(18.))
                            .child(
                                boton("acceso-abrir", PRINCIPAL, Tam::Chico)
                                    .child(icono("externo", 15., c(PRINCIPAL.letra)))
                                    .child("Abrir la página")
                                    .on_click(abrir(url)),
                            )
                            .child(
                                boton("acceso-copiar", NOCHE, Tam::Chico)
                                    .child(icono(if copiado { "check" } else { "copiar" }, 15., c(NOCHE.letra)))
                                    .child(if copiado { "Copiado" } else { "Copiar el código" })
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.fantastic_copiar("codigo", user_code.clone(), cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        texto(13.5, FontWeight::BOLD, c(SUAVE))
                            .mt(px(16.))
                            .child("Esperando a que confirmes…"),
                    )
                    .child(
                        div()
                            .id("acceso-cancelar")
                            .mt(px(10.))
                            .cursor_pointer()
                            .child(texto(13., FontWeight::BOLD, c(TENUE)).child("Cancelar"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.cancel_sign_in();
                                cx.notify();
                            })),
                    )
            }
            Some(SignInState::Working(_)) | Some(SignInState::Starting) => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.))
                .py(px(30.))
                .child(titular(22., c(0xffffff)).child("Un momento…"))
                .child(
                    texto(14., FontWeight::NORMAL, c(0xc3cad6))
                        .child("Comprobando tu cuenta de Minecraft con Microsoft."),
                ),
            Some(SignInState::Done(Ok(cuenta))) => div()
                .flex()
                .flex_col()
                .items_center()
                .child(div().size(px(120.)).child(self.fantastic_cabeza(120.)))
                .child(
                    titular(26., c(0xffffff))
                        .mt(px(18.))
                        .child(format!("¡Hola, {}!", cuenta.name)),
                )
                .child(
                    texto(14., FontWeight::NORMAL, c(0xc3cad6))
                        .mt(px(10.))
                        .mb(px(22.))
                        .text_center()
                        .line_height(px(21.))
                        .child("Todo listo. La primera vez, el launcher prepara el juego con tus archivos de Minecraft: tarda unos minutos y solo pasa una vez."),
                )
                .child(
                    boton("acceso-entrar", PRINCIPAL, Tam::Grande)
                        .w_full()
                        .child("Entrar")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.cancel_sign_in();
                            this.fantastic_ir(Pagina::Inicio);
                            cx.notify();
                        })),
                ),
            otro => {
                let error = match otro {
                    Some(SignInState::Done(Err(e))) => Some(e),
                    _ => None,
                };
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(
                        texto(11.5, FontWeight::EXTRA_BOLD, c(ORO))
                            .child(espaciado("BIENVENIDO A")),
                    )
                    .child(
                        titular(30., c(0xffffff))
                            .mt(px(8.))
                            .mb(px(12.))
                            .child("Fantastic Launcher"),
                    )
                    .child(
                        texto(15., FontWeight::NORMAL, c(0xc3cad6))
                            .mb(px(26.))
                            .text_center()
                            .line_height(px(23.))
                            .child("Entra con tu cuenta de Microsoft para jugar en Tierras Fantásticas."),
                    )
                    .children(error.map(|e| {
                        texto(13., FontWeight::BOLD, c(0xff9f9a))
                            .mb(px(14.))
                            .text_center()
                            .child(e)
                    }))
                    .child({
                        let b = boton(
                            "acceso-microsoft",
                            Tono {
                                luz: 0xffffff,
                                sombra: 0xd9e0ea,
                                contorno: 0x0a0e16,
                                letra: 0x14171c,
                                brillo: None,
                            },
                            Tam::Grande,
                        )
                        .w_full()
                        .child(imagen("microsoft.png").size(px(18.)))
                        .child("Iniciar sesión con Microsoft");
                        if sin_app {
                            apagado(b)
                        } else {
                            b.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.start_sign_in();
                                cx.notify();
                            }))
                        }
                    })
                    .children(sin_app.then(|| {
                        texto(13., FontWeight::BOLD, c(0xf3c969))
                            .mt(px(14.))
                            .text_center()
                            .line_height(px(19.))
                            .child("El inicio de sesión de Microsoft aún no está activado en esta versión. Mientras tanto, juega sin conexión.")
                    }))
                    .child(
                        texto(12.5, FontWeight::NORMAL, c(TENUE))
                            .mt(px(16.))
                            .text_center()
                            .line_height(px(19.))
                            .child("Necesitas Minecraft: Java Edition en esa cuenta. Tu contraseña la escribes en la página de Microsoft, nunca aquí."),
                    )
            }
        };

        let sin_conexion = (paso != 3).then(|| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .w_full()
                .child(div().w_full().h(px(1.)).my(px(20.)).bg(ca(ORO, 0.25)))
                .child(
                    div()
                        .id("acceso-sin-conexion")
                        .cursor_pointer()
                        .child(
                            texto(12.5, FontWeight::NORMAL, c(TENUE))
                                .text_center()
                                .child("¿Sin internet? Juega sin conexión en tus mundos."),
                        )
                        .hover(|s| s.text_color(c(ORO_CLARO)))
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.cancel_sign_in();
                            this.fantastic.sin_cuenta = true;
                            cx.notify();
                        })),
                )
        });

        let tarjeta = marco()
            .w(px(470.))
            .px(px(40.))
            .pt(px(34.))
            .pb(px(30.))
            .bg(ca(0x080c15, 0.84))
            .flex()
            .flex_col()
            .items_center()
            .child(imagen("logo.webp").size(px(78.)))
            .child(pasos)
            .child(cuerpo)
            .children(sin_conexion);

        // Arrastrar por arriba mueve la ventana (esta pantalla no tiene la barra de arriba).
        let arrastre = div()
            .id("acceso-arrastre")
            .absolute()
            .top_0()
            .left_0()
            .right(px(88.))
            .h(px(40.));
        #[cfg(target_os = "windows")]
        let arrastre = arrastre.window_control_area(gpui::WindowControlArea::Drag);
        #[cfg(not(target_os = "windows"))]
        let arrastre = arrastre.on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
            window.start_window_move()
        });
        let ventana = div()
            .absolute()
            .top_0()
            .right_0()
            .flex()
            .child(nav_control_simple("acceso-min", "minimizar", false))
            .child(nav_control_simple("acceso-cerrar", "cerrar", true));

        div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(0.66))
                    .bg(horizontal(ca(0x04070e, 0.9), ca(0x04070e, 0.))),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(relative(0.4))
                    .bg(vertical(ca(0x04070e, 0.), ca(0x04070e, 0.6))),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(px(96.))
                    .flex()
                    .items_center()
                    .child(tarjeta),
            )
            .child(
                texto(11.5, FontWeight::NORMAL, ca(0xd6dde8, 0.5))
                    .absolute()
                    .right(px(28.))
                    .bottom(px(18.))
                    .child("Minecraft es una marca de Mojang y Microsoft. Fantastic Launcher no es oficial."),
            )
            .child(arrastre)
            .child(ventana)
    }
}

/// Minimizar y cerrar en la pantalla de acceso, que no tiene la barra de arriba.
fn nav_control_simple(id: &'static str, nombre: &str, cerrar: bool) -> Stateful<Div> {
    let d = div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(44.))
        .h(px(40.))
        .text_color(c(0xc3cad6))
        .hover(move |s| {
            if cerrar {
                s.bg(c(0xc4302b)).text_color(c(0xffffff))
            } else {
                s.bg(ca(0xffffff, 0.07))
            }
        })
        .child(
            gpui::svg()
                .path(SharedString::from(format!("fantastic/iconos/{nombre}.svg")))
                .size(px(14.))
                .text_color(c(0xc3cad6)),
        );
    #[cfg(target_os = "windows")]
    {
        d.window_control_area(if cerrar {
            gpui::WindowControlArea::Close
        } else {
            gpui::WindowControlArea::Min
        })
    }
    #[cfg(not(target_os = "windows"))]
    {
        d.on_click(move |_, window, _| {
            if cerrar {
                window.remove_window()
            } else {
                window.minimize_window()
            }
        })
    }
}

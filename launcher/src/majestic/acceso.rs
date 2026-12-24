//! Iniciar sesión (la primera vez, o al cambiar de cuenta): el logo grande a la izquierda y la
//! tarjeta a la derecha. Es el inicio de sesión de Microsoft del launcher: un código que se
//! escribe en microsoft.com/link; la contraseña nunca pasa por aquí.
use super::*;
use horizon_launcher::account::SignInState;

impl Launcher {
    pub(super) fn majestic_acceso(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> Div {
        let estado = self.sign_in_state.clone();
        let paso = match &estado {
            None | Some(SignInState::Starting) | Some(SignInState::Done(Err(_))) => 1,
            Some(SignInState::Code(_)) | Some(SignInState::Working(_)) => 2,
            Some(SignInState::Done(Ok(_))) => 3,
        };
        let marca = |n: usize, nombre: &str| {
            let hecho = n < paso;
            let ahora = n == paso;
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(px(22.))
                        .rounded_full()
                        .when(ahora, |d| d.bg(degradado()))
                        .when(hecho, |d| {
                            d.bg(ca(VERDE, 0.18))
                                .border_1()
                                .border_color(ca(VERDE, 0.5))
                        })
                        .when(!hecho && !ahora, |d| {
                            d.border_1().border_color(ca(0xffffff, 0.18))
                        })
                        .child(if hecho {
                            icono("check", 12., c(VERDE_TEXTO)).into_any_element()
                        } else {
                            texto(
                                11.,
                                FontWeight::BOLD,
                                if ahora { c(0xffffff) } else { c(TENUE) },
                            )
                            .child(n.to_string())
                            .into_any_element()
                        }),
                )
                .child(
                    texto(
                        12.5,
                        FontWeight::SEMIBOLD,
                        if n <= paso { c(TINTA) } else { c(TENUE) },
                    )
                    .child(nombre.to_string()),
                )
        };
        let raya_pasos = || div().w(px(26.)).h(px(1.)).bg(ca(0xffffff, 0.16));
        // Sin app de Microsoft propia (la registra el dueño), esta compilación no puede iniciar sesión.
        let sin_app = horizon_launcher::account::client_id().is_none();
        let pasos = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .mb(px(26.))
            .child(marca(1, "Cuenta"))
            .child(raya_pasos())
            .child(marca(2, "Código"))
            .child(raya_pasos())
            .child(marca(3, "Listo"));

        let cuerpo: Div = match estado {
            Some(SignInState::Code(codigo)) => {
                let url = codigo.verification_uri.clone();
                let user_code = codigo.user_code.clone();
                let copiado = self.majestic_copiado("codigo");
                let mut letras = div().flex().gap(px(7.)).justify_center();
                for letra in user_code.chars() {
                    letras = letras.child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(40.))
                            .h(px(54.))
                            .rounded(px(10.))
                            .bg(degradado_suave(0.14))
                            .border_1()
                            .border_color(ca(VIOLETA, 0.5))
                            .font_family("Geist Mono")
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(25.))
                            .text_color(c(0xffffff))
                            .child(letra.to_string()),
                    );
                }
                div()
                    .flex()
                    .flex_col()
                    .child(titular(24., c(TINTA)).child("Confirma en tu navegador"))
                    .child(
                        texto(14.5, FontWeight::NORMAL, c(SUAVE))
                            .mt(px(8.))
                            .mb(px(20.))
                            .child(format!("Abre {url} y escribe este código:")),
                    )
                    .child(letras)
                    .child(
                        div()
                            .flex()
                            .gap(px(10.))
                            .mt(px(20.))
                            .child(
                                boton("acceso-abrir", Tono::Principal, Tam::Normal)
                                    .flex_1()
                                    .child(icono("externo", 15., c(0xffffff)))
                                    .child("Abrir la página")
                                    .on_click(abrir(url)),
                            )
                            .child(
                                boton("acceso-copiar", Tono::Secundario, Tam::Normal)
                                    .flex_1()
                                    .child(icono(
                                        if copiado { "check" } else { "copiar" },
                                        15.,
                                        c(TINTA),
                                    ))
                                    .child(if copiado {
                                        "Copiado"
                                    } else {
                                        "Copiar el código"
                                    })
                                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                        this.majestic_copiar("codigo", user_code.clone(), cx);
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .mt(px(18.))
                            .child(
                                texto(13., FontWeight::MEDIUM, c(SUAVE))
                                    .child("Esperando a que confirmes…"),
                            )
                            .child(
                                div()
                                    .id("acceso-cancelar")
                                    .cursor_pointer()
                                    .child(
                                        texto(13., FontWeight::SEMIBOLD, c(TENUE))
                                            .child("Cancelar"),
                                    )
                                    .hover(|s| s.text_color(c(0xffffff)))
                                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.cancel_sign_in();
                                        cx.notify();
                                    })),
                            ),
                    )
            }
            Some(SignInState::Working(_)) | Some(SignInState::Starting) => div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .py(px(26.))
                .child(titular(22., c(TINTA)).child("Un momento…"))
                .child(
                    texto(14., FontWeight::NORMAL, c(SUAVE))
                        .child("Comprobando tu cuenta de Minecraft con Microsoft."),
                )
                .child(div().mt(px(8.)).child(progreso(0.5))),
            Some(SignInState::Done(Ok(cuenta))) => div()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .size(px(104.))
                        .rounded(px(20.))
                        .overflow_hidden()
                        .border_2()
                        .border_color(ca(VIOLETA, 0.6))
                        .child(self.majestic_cabeza(104.)),
                )
                .child(
                    titular(26., c(TINTA))
                        .mt(px(18.))
                        .child(format!("¡Hola, {}!", cuenta.name)),
                )
                .child(
                    texto(14., FontWeight::NORMAL, c(SUAVE))
                        .mt(px(10.))
                        .mb(px(22.))
                        .text_center()
                        .line_height(px(21.))
                        .child(
                            "Todo listo. La primera vez, el launcher prepara el juego con los \
                             archivos de Minecraft: tarda unos minutos y solo pasa una vez.",
                        ),
                )
                .child(
                    boton("acceso-entrar", Tono::Principal, Tam::Grande)
                        .w_full()
                        .child("Entrar")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.cancel_sign_in();
                            this.majestic_ir(Pagina::Inicio);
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
                    .child(etiqueta("Bienvenido"))
                    .child(
                        titular(30., c(TINTA))
                            .mt(px(8.))
                            .mb(px(10.))
                            .child("Entra en Majestic"),
                    )
                    .child(
                        texto(15., FontWeight::NORMAL, c(SUAVE))
                            .mb(px(24.))
                            .line_height(px(23.))
                            .child("Inicia sesión con la cuenta de Microsoft que tiene Minecraft: Java Edition."),
                    )
                    .children(error.map(|e| {
                        div()
                            .mb(px(14.))
                            .px(px(14.))
                            .py(px(10.))
                            .rounded(px(10.))
                            .bg(ca(ROJO, 0.1))
                            .border_1()
                            .border_color(ca(ROJO, 0.35))
                            .child(texto(13., FontWeight::MEDIUM, c(ROJO_TEXTO)).child(e))
                    }))
                    .child({
                        let b = boton("acceso-microsoft", Tono::Principal, Tam::Grande)
                            .w_full()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(26.))
                                    .rounded(px(6.))
                                    .bg(c(0xffffff))
                                    .child(imagen("microsoft.png").size(px(16.))),
                            )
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
                        div()
                            .mt(px(14.))
                            .flex()
                            .gap(px(10.))
                            .px(px(14.))
                            .py(px(11.))
                            .rounded(px(10.))
                            .bg(ca(AMBAR, 0.08))
                            .border_1()
                            .border_color(ca(AMBAR, 0.3))
                            .child(icono("info", 16., c(AMBAR)))
                            .child(
                                texto(13., FontWeight::MEDIUM, c(0xffe2b3))
                                    .flex_1()
                                    .min_w_0()
                                    .line_height(px(19.))
                                    .child(
                                        "El inicio de sesión de Microsoft aún no está activado \
                                         en esta versión. Mientras tanto, juega sin conexión.",
                                    ),
                            )
                    }))
                    .child(
                        texto(12.5, FontWeight::NORMAL, c(TENUE))
                            .mt(px(16.))
                            .line_height(px(19.))
                            .child(
                                "Tu contraseña la escribes en la página de Microsoft, nunca \
                                 aquí.",
                            ),
                    )
            }
        };

        let sin_conexion = (paso != 3).then(|| {
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(raya().my(px(22.)))
                .child(
                    boton("acceso-sin-conexion", Tono::Secundario, Tam::Normal)
                        .w_full()
                        .child(icono("sin-red", 16., c(TINTA)))
                        .child("Jugar sin conexión en mis mundos")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.cancel_sign_in();
                            this.majestic.sin_cuenta = true;
                            cx.notify();
                        })),
                )
        });

        let tarjeta_acceso = tarjeta()
            .w(px(440.))
            .px(px(36.))
            .pt(px(32.))
            .pb(px(30.))
            .bg(ca(PANEL, 0.86))
            .border_color(ca(0xffffff, 0.09))
            .shadow(vec![sombra(0., 30., 80., ca(0x000000, 0.55))])
            .flex()
            .flex_col()
            .child(pasos)
            .child(cuerpo)
            .children(sin_conexion);

        let lado_logo = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(26.))
            .child(
                div()
                    .relative()
                    .w(px(480.))
                    .h(px(198.))
                    .child(
                        imagen("brillo.png")
                            .absolute()
                            .top(px(-140.))
                            .left(px(-80.))
                            .w(px(640.))
                            .h(px(480.))
                            .opacity(0.6),
                    )
                    .child(
                        imagen("logo-completo.png")
                            .absolute()
                            .top_0()
                            .left_0()
                            .w(px(480.))
                            .h(px(198.)),
                    ),
            )
            .child(
                texto(18., FontWeight::NORMAL, c(SUAVE))
                    .max_w(px(460.))
                    .line_height(px(28.))
                    .child(format!(
                        "Minecraft: Java Edition {} reescrito en Rust. Tu launcher, a tu medida.",
                        horizon_platform::version::VANILLA_VERSION
                    )),
            );

        // Arrastrar por arriba mueve la ventana.
        let arriba = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .flex()
            .child(ventana::arrastre(
                div().id("acceso-arrastre").flex_1().h(px(ALTO_TITULO)),
            ))
            .child(ventana::controles());

        div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(80.))
                    .px(px(64.))
                    .child(lado_logo)
                    .child(tarjeta_acceso),
            )
            .child(
                texto(11.5, FontWeight::NORMAL, ca(TINTA, 0.4))
                    .absolute()
                    .left(px(32.))
                    .bottom(px(18.))
                    .child(
                        "Minecraft es una marca de Mojang y Microsoft. Majestic Launcher no es \
                         oficial ni está afiliado a ellos.",
                    ),
            )
            .child(arriba)
    }
}

//! Servidor: solo el nuestro. La portada con su estado de verdad (lo cuenta la web), la IP para
//! copiar, cómo funciona, quién está jugando ahora y la comunidad.
use super::*;

const CABEZAS: [&str; 5] = [
    "cabeza-explorador.png",
    "cabeza-maga.png",
    "cabeza-guerrera.png",
    "cabeza-nordico.png",
    "cabeza-pirata.png",
];

impl Launcher {
    pub(super) fn fantastic_servidor(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let servidor = self.fantastic.servidor.dato.clone();
        let ip = servidor
            .as_ref()
            .map(|s| s.ip.clone())
            .filter(|ip| !ip.is_empty());
        let copiado = self.fantastic_copiado("ip");
        let (estado, color) = match &servidor {
            Some(s) if s.en_linea.is_some() => ("En línea", VERDE_AGUA),
            Some(_) => ("Sin conexión", 0x6b7385),
            None if self.fantastic.servidor.error.is_some() => ("Sin internet", 0x6b7385),
            None => ("Mirando…", 0x6b7385),
        };
        let mut linea = div().flex().items_center().gap(px(16.)).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(punto(color))
                .child(
                    texto(
                        14.,
                        FontWeight::EXTRA_BOLD,
                        c(if color == VERDE_AGUA {
                            VERDE_AGUA_TEXTO
                        } else {
                            SUAVE
                        }),
                    )
                    .child(estado),
                ),
        );
        if let Some(s) = &servidor {
            if let Some(n) = s.en_linea {
                linea = linea.child(texto(14., FontWeight::SEMIBOLD, c(0xd5dbe5)).child(format!(
                    "{n} jugadores{}",
                    s.maximo.map(|m| format!(" de {m}")).unwrap_or_default()
                )));
            }
        }
        linea = linea.child(texto(14., FontWeight::SEMIBOLD, c(0xd5dbe5)).child("Versión 26.3"));

        let copiar = {
            let ip = ip.clone();
            let b = boton("servidor-copiar", NOCHE, Tam::Normal)
                .child(icono(
                    if copiado { "check" } else { "copiar" },
                    16.,
                    c(NOCHE.letra),
                ))
                .child(if copiado {
                    "IP copiada"
                } else {
                    "Copiar la IP"
                });
            match ip {
                Some(ip) => b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic_copiar("ip", ip.clone(), cx);
                    cx.notify();
                })),
                None => apagado(b),
            }
        };
        let portada = div()
            .relative()
            .flex_none()
            .h(px(286.))
            .overflow_hidden()
            .child(
                imagen("navidad-recorte.webp")
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .bottom_0()
                    .w(relative(0.7))
                    .bg(horizontal(ca(0x04070e, 0.88), ca(0x04070e, 0.))),
            )
            .child(
                div()
                    .absolute()
                    .left(px(38.))
                    .bottom(px(30.))
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap(px(14.))
                    .child(sello("Servidor oficial", ORO))
                    .child(titular(44., c(0xffffff)).child("Tierras Fantásticas"))
                    .child(linea)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(16.))
                            .mt(px(4.))
                            .child(copiar)
                            .child(
                                texto(14., FontWeight::SEMIBOLD, c(SUAVE))
                                    .child("Dirección: ")
                                    .child(
                                        texto(14., FontWeight::EXTRA_BOLD, c(TINTA))
                                            .child(ip.unwrap_or_else(|| "—".into())),
                                    )
                                    .flex(),
                            ),
                    ),
            )
            .child(esquinas_encima());

        let punto_lista = |s: &'static str| {
            div()
                .flex()
                .gap(px(12.))
                .child(div().pt(px(6.)).child(rombo(7., c(ORO))))
                .child(
                    texto(14., FontWeight::NORMAL, c(0xd5dbe5))
                        .flex_1()
                        .min_w_0()
                        .line_height(px(21.))
                        .child(s),
                )
        };
        let como = marco()
            .flex_1()
            .min_w_0()
            .p(px(22.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(titulo("Cómo funciona"))
            .child(punto_lista("El juego es Minecraft: Java Edition 26.3 reescrito en Rust: mismas reglas y mismos mundos, otro motor."))
            .child(punto_lista("Entras con tu cuenta de Minecraft, como en el launcher oficial."))
            .child(punto_lista("No instalas mods: el servidor te manda sus objetos, menús y sonidos al entrar."));

        let jugadores = servidor
            .as_ref()
            .map(|s| s.jugadores.clone())
            .unwrap_or_default();
        let mut caras = div().flex().flex_wrap().gap(px(10.));
        for (i, nombre) in jugadores.iter().take(5).enumerate() {
            caras = caras.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .w(px(66.))
                    .child(imagen(CABEZAS[i % CABEZAS.len()]).size(px(52.)))
                    .child(
                        texto(11.5, FontWeight::BOLD, c(SUAVE))
                            .w_full()
                            .text_center()
                            .truncate()
                            .child(nombre.clone()),
                    ),
            );
        }
        if jugadores.len() > 5 {
            caras = caras.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(52.))
                    .bg(ca(0xffffff, 0.04))
                    .border_1()
                    .border_color(ca(0xffffff, 0.12))
                    .child(
                        texto(16., FontWeight::EXTRA_BOLD, c(TINTA))
                            .child(format!("+{}", jugadores.len() - 5)),
                    ),
            );
        }
        let ahora = marco()
            .flex_1()
            .min_w_0()
            .p(px(22.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(titulo("Jugando ahora"))
            .child(if jugadores.is_empty() {
                texto(14., FontWeight::NORMAL, c(TENUE)).child(match &servidor {
                    Some(s) if s.en_linea.is_some() => {
                        "Ahora mismo no hay nadie: entra el primero."
                    }
                    _ => "Cuando el servidor conteste, aquí salen los que están jugando.",
                })
            } else {
                caras
            });

        let enlace = |id: &'static str,
                      icono_nombre: &'static str,
                      color: u32,
                      nombre: &'static str,
                      url: String| {
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(14.))
                .mx(px(-10.))
                .px(px(10.))
                .py(px(10.))
                .cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0.04)))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .size(px(34.))
                        .border_1()
                        .border_color(ca(color, 0.4))
                        .child(icono(icono_nombre, 17., c(color))),
                )
                .child(
                    texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                        .flex_1()
                        .child(nombre),
                )
                .child(icono("externo", 15., c(TENUE)))
                .on_click(abrir(url))
        };
        let discord = servidor
            .as_ref()
            .map(|s| s.discord.clone())
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| web::DISCORD.to_string());
        let comunidad = marco()
            .flex_1()
            .min_w_0()
            .p(px(22.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(titulo("Comunidad").mb(px(4.)))
            .child(enlace(
                "servidor-discord",
                "chat",
                0x8fa2ff,
                "Discord",
                discord,
            ))
            .child(enlace(
                "servidor-whatsapp",
                "chat",
                0x6ee7a8,
                "Grupo de WhatsApp",
                web::WHATSAPP.to_string(),
            ))
            .child(enlace(
                "servidor-web",
                "globo",
                ORO,
                "La web y la tienda",
                web::WEB.to_string(),
            ));

        cuerpo("pantalla-servidor").child(portada).child(
            div()
                .flex_shrink_0()
                .flex()
                .gap(px(18.))
                .child(como)
                .child(ahora)
                .child(comunidad),
        )
    }
}

//! Consola: lo que dice el juego (y la preparación) mientras arranca y juegas, con filtros,
//! búsqueda, copiar y compartir el registro para pasárselo al staff.
use super::*;

const FILTROS: [&str; 4] = ["Todo", "Información", "Avisos", "Errores"];

/// 0 información, 1 aviso, 2 error.
fn nivel(linea: &str) -> usize {
    let l = linea.to_ascii_uppercase();
    if l.contains("ERROR") || l.contains("PANIC") || l.contains("FATAL") {
        2
    } else if l.contains("WARN") || l.contains("AVISO") {
        1
    } else {
        0
    }
}

impl Launcher {
    pub(super) fn majestic_consola(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let lineas: Vec<String> = self.prepare_log.iter().cloned().collect();
        let cuentas = [
            lineas.len(),
            lineas.iter().filter(|l| nivel(l) == 0).count(),
            lineas.iter().filter(|l| nivel(l) == 1).count(),
            lineas.iter().filter(|l| nivel(l) == 2).count(),
        ];
        let filtro = self.majestic.filtro;
        let jugando = self.client.is_some();
        let estado = if jugando {
            "El juego está en marcha".to_string()
        } else if lineas.is_empty() {
            "El juego no se ha abierto desde que arrancó el launcher".to_string()
        } else {
            "Registro de la última partida".to_string()
        };

        let mut derecha = div().flex().items_center().gap(px(12.)).child(
            boton("consola-carpeta", Tono::Secundario, Tam::Chico)
                .child(icono("carpeta", 15., c(Tono::Secundario.letra())))
                .child("Carpeta de registros")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    let home = this
                        .client_home
                        .clone()
                        .or_else(|| this.selected_instance().map(|i| i.home.clone()))
                        .unwrap_or_else(backend::game_home);
                    let logs = home.join("logs");
                    cx.open_with_system(if logs.is_dir() { &logs } else { &home });
                })),
        );
        if jugando {
            derecha = derecha.child(
                boton("consola-cerrar", Tono::Peligro, Tam::Chico)
                    .child(icono("cuadrado", 13., c(Tono::Peligro.letra())))
                    .child("Cerrar el juego")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        if let Some(client) = &this.client {
                            client.kill();
                        }
                        cx.notify();
                    })),
            );
        }
        let cabecera = Self::majestic_cabecera("Consola", estado, Some(derecha));

        let mut pestanas = pestanas();
        for (i, nombre) in FILTROS.iter().enumerate() {
            pestanas = pestanas.child(
                pestana(
                    ElementId::named_usize("consola-filtro", i),
                    nombre,
                    Some(cuentas[i].to_string()),
                    filtro == i,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.filtro = i;
                    cx.notify();
                })),
            );
        }
        let copiado = self.majestic_copiado("registro");
        let todo = lineas.join("\n");
        let compartido = match &self.console.shared {
            Some(Ok(s)) => Some(s.url.clone()),
            _ => None,
        };
        let compartir = if let Some(url) = compartido.clone() {
            boton("consola-enlace", Tono::Principal, Tam::Chico)
                .child(icono("externo", 15., c(Tono::Principal.letra())))
                .child("Abrir el enlace")
                .on_click(abrir(url))
        } else if self.console.sharing {
            apagado(boton("consola-compartir", Tono::Secundario, Tam::Chico).child("Subiendo…"))
        } else {
            boton("consola-compartir", Tono::Secundario, Tam::Chico)
                .child(icono("enlace", 15., c(Tono::Secundario.letra())))
                .child("Compartir registro")
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.share_log(cx);
                    cx.notify();
                }))
        };
        let barra = div()
            .flex()
            .items_center()
            .child(div().flex_1().flex().child(pestanas))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        boton("consola-copiar", Tono::Secundario, Tam::Chico)
                            .child(icono(
                                if copiado { "check" } else { "copiar" },
                                15.,
                                c(Tono::Secundario.letra()),
                            ))
                            .child(if copiado { "Copiado" } else { "Copiar" })
                            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                                this.majestic_copiar("registro", todo.clone(), cx);
                                cx.notify();
                            })),
                    )
                    .child(compartir),
            );

        let visibles: Vec<&String> = lineas
            .iter()
            .filter(|l| filtro == 0 || nivel(l) + 1 == filtro)
            .collect();
        let desde = visibles.len().saturating_sub(400);
        if visibles.len() != self.majestic.consola_vistas {
            self.majestic.consola_vistas = visibles.len();
            self.majestic.consola_scroll.scroll_to_bottom();
        }
        let mut registro = div()
            .id("consola-registro")
            .track_scroll(&self.majestic.consola_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .py(px(10.))
            .font_family("Geist Mono")
            .text_size(px(13.));
        if visibles.is_empty() {
            registro = registro.child(
                texto(14., FontWeight::NORMAL, c(TENUE))
                    .p(px(18.))
                    .child("Aquí sale lo que dice el juego cuando lo abras con JUGAR."),
            );
        }
        for linea in visibles.into_iter().skip(desde) {
            let n = nivel(linea);
            let color = match n {
                2 => c(ROJO_TEXTO),
                1 => c(AMBAR),
                _ => c(TINTA),
            };
            registro = registro.child(
                div()
                    .px(px(18.))
                    .py(px(2.))
                    .when(n == 2, |d| {
                        d.bg(ca(ROJO, 0.07)).border_l_2().border_color(c(ROJO))
                    })
                    .text_color(color)
                    .child(linea.clone()),
            );
        }
        let pie = div()
            .flex()
            .items_center()
            .px(px(18.))
            .py(px(12.))
            .border_t_1()
            .border_color(ca(0xffffff, 0.07))
            .child(
                texto(12.5, FontWeight::NORMAL, c(TENUE))
                    .flex_1()
                    .child(match compartido {
                        Some(url) => format!("Enlace del registro: {url} (pásaselo a quien te ayude)."),
                        None => "Si algo falla, pulsa «Compartir registro» y pasa el enlace a quien te ayude.".to_string(),
                    }),
            );
        cuerpo("pantalla-consola")
            .child(cabecera)
            .child(barra)
            .child(
                tarjeta()
                    .flex_1()
                    .min_h(px(320.))
                    .bg(ca(FONDO, 0.9))
                    .flex()
                    .flex_col()
                    .child(registro)
                    .child(pie),
            )
    }
}

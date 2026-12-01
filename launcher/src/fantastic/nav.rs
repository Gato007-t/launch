//! La barra de arriba: el logo una sola vez, las secciones escritas (la activa con un rombo
//! dorado debajo), las Fantastic Coins, Ajustes y los botones de la ventana. Hace de barra de
//! título: arrastrarla mueve la ventana.
use super::*;
use gpui::{svg, MouseButton, WindowControlArea};

const PESTANAS: [(Pagina, &str); 6] = [
    (Pagina::Inicio, "Inicio"),
    (Pagina::Servidor, "Servidor"),
    (Pagina::Skins, "Skins"),
    (Pagina::Mods, "Mods y paquetes"),
    (Pagina::Tienda, "Tienda"),
    (Pagina::Consola, "Consola"),
];

/// Lo que se arrastra para mover la ventana.
fn arrastre(d: Stateful<Div>) -> Stateful<Div> {
    #[cfg(target_os = "windows")]
    {
        d.window_control_area(WindowControlArea::Drag)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = WindowControlArea::Drag;
        d.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
    }
}

#[derive(Clone, Copy)]
enum Control {
    Minimizar,
    Maximizar,
    Cerrar,
}

fn control(que: Control) -> Stateful<Div> {
    let (id, icono_nombre, area) = match que {
        Control::Minimizar => ("ventana-min", "minimizar", WindowControlArea::Min),
        Control::Maximizar => ("ventana-max", "maximizar", WindowControlArea::Max),
        Control::Cerrar => ("ventana-cerrar", "cerrar", WindowControlArea::Close),
    };
    let cerrar = matches!(que, Control::Cerrar);
    let d = div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(44.))
        .h(px(ALTO_NAV))
        .text_color(c(0xc3cad6))
        .hover(move |s| {
            if cerrar {
                s.bg(c(0xc4302b)).text_color(c(0xffffff))
            } else {
                s.bg(ca(0xffffff, 0.07)).text_color(c(0xffffff))
            }
        })
        .child(
            svg()
                .path(SharedString::from(format!(
                    "fantastic/iconos/{icono_nombre}.svg"
                )))
                .size(px(if matches!(que, Control::Maximizar) {
                    12.
                } else {
                    14.
                }))
                .text_color(c(0xc3cad6)),
        );
    #[cfg(target_os = "windows")]
    {
        // Windows hace los clics (y Snap Layouts) por su cuenta: un `on_click` los haría dos veces.
        d.window_control_area(area)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = area;
        d.on_click(move |_, window, _| match que {
            Control::Minimizar => window.minimize_window(),
            Control::Maximizar => window.zoom_window(),
            Control::Cerrar => window.remove_window(),
        })
    }
}

impl Launcher {
    pub(super) fn fantastic_nav(
        &mut self,
        sobre_arte: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let actual = self.fantastic.pagina;
        let marca = arrastre(
            div()
                .id("nav-marca")
                .flex()
                .flex_none()
                .items_center()
                .gap(px(11.))
                .h_full()
                .pr(px(10.))
                .child(imagen("logo.webp").size(px(40.)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .font_family(UNBOUNDED)
                                .font_weight(FontWeight::EXTRA_BOLD)
                                .text_size(px(15.))
                                .text_color(c(0xffffff))
                                .child("FANTASTIC"),
                        )
                        .child(
                            texto(9.5, FontWeight::EXTRA_BOLD, c(ORO)).child(espaciado("LAUNCHER")),
                        ),
                ),
        );
        let mut pestanas = div().flex().items_center().h_full();
        for (pagina, nombre) in PESTANAS {
            let on = pagina == actual;
            pestanas = pestanas.child(
                div()
                    .id(SharedString::from(format!("nav-{nombre}")))
                    .relative()
                    .flex()
                    .items_center()
                    .h_full()
                    .px(px(15.))
                    .cursor_pointer()
                    .child(
                        texto(
                            14.5,
                            if on {
                                FontWeight::EXTRA_BOLD
                            } else {
                                FontWeight::SEMIBOLD
                            },
                            if on { c(0xffffff) } else { c(0xa3adbd) },
                        )
                        .child(nombre),
                    )
                    .when(on, |d| {
                        d.child(
                            div()
                                .absolute()
                                .bottom(px(9.))
                                .left_0()
                                .right_0()
                                .flex()
                                .justify_center()
                                .child(rombo(7., c(ORO_CLARO))),
                        )
                    })
                    .hover(|s| s.opacity(0.85))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.fantastic_ir(pagina);
                        cx.notify();
                    })),
            );
        }
        let monedas = div()
            .id("nav-monedas")
            .flex()
            .items_center()
            .gap(px(8.))
            .cursor_pointer()
            .child(imagen("moneda.png").size(px(22.)))
            .child(texto(14., FontWeight::EXTRA_BOLD, c(0xf6d57e)).child("Fantastic Coins"))
            .hover(|s| s.opacity(0.85))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.fantastic_ir(Pagina::Tienda);
                cx.notify();
            }));
        let ajustes_on = actual == Pagina::Ajustes;
        let ajustes = div()
            .id("nav-ajustes")
            .flex()
            .items_center()
            .justify_center()
            .size(px(40.))
            .rounded(px(10.))
            .cursor_pointer()
            .text_color(if ajustes_on { c(ORO_CLARO) } else { c(SUAVE) })
            .hover(|s| s.bg(ca(0xffffff, 0.08)).text_color(c(0xffffff)))
            .child(
                svg()
                    .path(SharedString::from("fantastic/iconos/engranaje.svg"))
                    .size(px(19.))
                    .text_color(if ajustes_on { c(ORO_CLARO) } else { c(SUAVE) }),
            )
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.fantastic_ir(Pagina::Ajustes);
                cx.notify();
            }));
        div()
            .flex()
            .items_center()
            .h(px(ALTO_NAV))
            .pl(px(28.))
            .when(sobre_arte, |d| {
                d.bg(vertical(ca(0x04070e, 0.9), ca(0x04070e, 0.)))
            })
            .when(!sobre_arte, |d| {
                d.bg(c(0x070b14))
                    .border_b_1()
                    .border_color(ca(0xffffff, 0.06))
            })
            .child(marca)
            .child(separador(28.).mx(px(14.)))
            .child(pestanas)
            .child(arrastre(div().id("nav-arrastre").flex_1().h_full()))
            .child(monedas)
            .child(div().w(px(14.)))
            .child(ajustes)
            .child(separador(24.).mx(px(14.)))
            .child(control(Control::Minimizar))
            .child(control(Control::Maximizar))
            .child(control(Control::Cerrar))
    }
}

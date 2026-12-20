//! La barra de título: dónde estás, el espacio para arrastrar la ventana y sus botones (minimizar,
//! maximizar, cerrar). Arrastrarla mueve la ventana.
use super::*;
use gpui::{MouseButton, WindowControlArea};

/// Lo que se arrastra para mover la ventana.
pub(super) fn arrastre(d: Stateful<Div>) -> Stateful<Div> {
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
        .w(px(46.))
        .h(px(ALTO_TITULO))
        .hover(move |s| {
            if cerrar {
                s.bg(c(0xc4253a))
            } else {
                s.bg(ca(0xffffff, 0.07))
            }
        })
        .child(icono(
            icono_nombre,
            if matches!(que, Control::Maximizar) {
                12.
            } else {
                14.
            },
            c(SUAVE),
        ));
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

/// Los tres botones de la ventana.
pub(super) fn controles() -> Div {
    div()
        .flex()
        .flex_none()
        .items_start()
        .child(control(Control::Minimizar))
        .child(control(Control::Maximizar))
        .child(control(Control::Cerrar))
}

impl Launcher {
    pub(super) fn majestic_titulo(&mut self, _cx: &mut Context<Self>) -> Div {
        let pagina = self.majestic.pagina;
        let migas = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(texto(13., FontWeight::SEMIBOLD, c(TENUE)).child("Majestic Launcher"))
            .child(icono("chevron", 12., c(TENUE)))
            .child(texto(13., FontWeight::SEMIBOLD, c(SUAVE)).child(pagina.nombre()));
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(ALTO_TITULO))
            .child(
                arrastre(
                    div()
                        .id("titulo-arrastre")
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .pl(px(40.)),
                )
                .child(migas),
            )
            .child(controles())
    }
}

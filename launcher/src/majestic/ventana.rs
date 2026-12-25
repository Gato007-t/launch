//! Los botones de la ventana (minimizar, maximizar, cerrar) y lo que se arrastra para moverla. Van
//! en la barra de arriba (`barra`) y en la pantalla de acceso.
use super::*;
#[cfg(not(target_os = "windows"))]
use gpui::MouseButton;
use gpui::WindowControlArea;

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

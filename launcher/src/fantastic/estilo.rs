//! El estilo de Fantastic Launcher (el diseño aprobado por el dueño): noche azul, oro, y los botones
//! en píldora con contorno grueso, canto debajo y un degradado limpio (paleta «Oro real").
use gpui::{
    div, img, linear_color_stop, linear_gradient, point, prelude::*, px, svg, Background,
    BoxShadow, Div, ElementId, FontWeight, Hsla, ObjectFit, SharedString, Stateful, Svg,
};

/// Las letras del diseño, que el launcher trae dentro (`assets/fantastic/fuentes`).
pub const FIGTREE: &str = "Figtree";
pub const UNBOUNDED: &str = "Unbounded";

pub fn c(hex: u32) -> Hsla {
    gpui::rgb(hex).into()
}

pub fn ca(hex: u32, alpha: f32) -> Hsla {
    let mut color: Hsla = gpui::rgb(hex).into();
    color.a = alpha;
    color
}

pub const FONDO: u32 = 0x05080f;
pub const TINTA: u32 = 0xeef2f8;
pub const SUAVE: u32 = 0xa9b3c3;
pub const TENUE: u32 = 0x8d97a8;
pub const ORO: u32 = 0xe8c36a;
pub const ORO_CLARO: u32 = 0xf3c969;
pub const ORO_TEXTO: u32 = 0xdcc386;
pub const VERDE_AGUA: u32 = 0x48e5c2;
pub const VERDE_AGUA_TEXTO: u32 = 0x7ff3d8;

/// Texto en Figtree.
pub fn texto(size: f32, weight: FontWeight, color: Hsla) -> Div {
    div()
        .font_family(FIGTREE)
        .text_size(px(size))
        .font_weight(weight)
        .text_color(color)
}

/// Títulos en Unbounded.
pub fn titular(size: f32, color: Hsla) -> Div {
    div()
        .font_family(UNBOUNDED)
        .text_size(px(size))
        .font_weight(FontWeight::BOLD)
        .text_color(color)
}

/// Letras separadas (las versalitas del diseño): GPUI no tiene `letter-spacing`, así que va un
/// espacio fino entre cada letra.
pub fn espaciado(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 {
            out.push('\u{2009}');
        }
        out.push(ch);
    }
    out
}

/// Un icono de línea (`assets/fantastic/iconos`).
pub fn icono(nombre: &str, size: f32, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("fantastic/iconos/{nombre}.svg")))
        .flex_none()
        .size(px(size))
        .text_color(color)
}

/// Una imagen del diseño (`assets/fantastic/img`).
pub fn imagen(nombre: &str) -> gpui::Img {
    img(SharedString::from(format!("fantastic/img/{nombre}"))).object_fit(ObjectFit::Cover)
}

/// El rombo dorado de los títulos y de la pestaña activa.
pub fn rombo(size: f32, color: Hsla) -> Svg {
    icono("rombo", size, color)
}

/// Degradado de arriba abajo.
pub fn vertical(arriba: Hsla, abajo: Hsla) -> Background {
    linear_gradient(
        180.,
        linear_color_stop(arriba, 0.),
        linear_color_stop(abajo, 1.),
    )
}

pub fn horizontal(izquierda: Hsla, derecha: Hsla) -> Background {
    linear_gradient(
        90.,
        linear_color_stop(izquierda, 0.),
        linear_color_stop(derecha, 1.),
    )
}

fn sombra(x: f32, y: f32, blur: f32, color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(x), px(y)),
        blur_radius: px(blur),
        spread_radius: px(0.),
        inset: false,
    }
}

/// Los colores de un botón: luz arriba, sombra abajo, contorno (y canto) y letra.
#[derive(Clone, Copy)]
pub struct Tono {
    pub luz: u32,
    pub sombra: u32,
    pub contorno: u32,
    pub letra: u32,
    /// El resplandor al pasar el ratón; ninguno en los botones oscuros.
    pub brillo: Option<u32>,
}

/// JUGAR, Instalar, Entrar, Aplicar: dorado como los marcos.
pub const PRINCIPAL: Tono = Tono {
    luz: 0xffe9a3,
    sombra: 0xd68f10,
    contorno: 0x3a2200,
    letra: 0x2a1700,
    brillo: Some(0xf6bd3d),
};
/// Comprar y pagar: verde esmeralda (la web también separa pagar del resto).
pub const COMPRAR: Tono = Tono {
    luz: 0x8ef0be,
    sombra: 0x178c5c,
    contorno: 0x03301d,
    letra: 0xffffff,
    brillo: Some(0x34c487),
};
/// Instalado, Aplicada: un estado, no una acción.
pub const ESTADO: Tono = Tono {
    luz: 0x5a6f8f,
    sombra: 0x334263,
    contorno: 0x0a1120,
    letra: 0xcfe0ff,
    brillo: None,
};
/// Los secundarios: azul noche.
pub const NOCHE: Tono = Tono {
    luz: 0x48557a,
    sombra: 0x283048,
    contorno: 0x060a13,
    letra: 0xeef2f8,
    brillo: None,
};
/// Cerrar el juego, Borrar.
pub const PELIGRO: Tono = Tono {
    luz: 0xff8f86,
    sombra: 0xb3222c,
    contorno: 0x36050a,
    letra: 0xffffff,
    brillo: Some(0xe5484d),
};
/// Mientras juegas.
pub const JUGANDO: Tono = Tono {
    luz: 0x8ef0be,
    sombra: 0x178c5c,
    contorno: 0x03301d,
    letra: 0xffffff,
    brillo: Some(0x34c487),
};

#[derive(Clone, Copy, PartialEq)]
pub enum Tam {
    Chico,
    Normal,
    Grande,
}

impl Tam {
    fn alto(self) -> f32 {
        match self {
            Tam::Chico => 38.,
            Tam::Normal => 44.,
            Tam::Grande => 54.,
        }
    }
    fn canto(self) -> f32 {
        match self {
            Tam::Chico => 4.,
            Tam::Normal => 5.,
            Tam::Grande => 6.,
        }
    }
    fn letra(self) -> f32 {
        match self {
            Tam::Chico => 14.,
            Tam::Normal => 15.,
            Tam::Grande => 17.,
        }
    }
    fn relleno(self) -> f32 {
        match self {
            Tam::Chico => 17.,
            Tam::Normal => 22.,
            Tam::Grande => 32.,
        }
    }
}

/// Sube un poco la luz de un color (el botón al pasar el ratón).
fn aclarar(hex: u32, cuanto: f32) -> Hsla {
    let mut color = c(hex);
    color.l = (color.l + cuanto).min(0.97);
    color
}

/// Un botón en píldora: contorno grueso, el canto debajo (sube al pasar el ratón y se hunde al
/// pulsar) y un degradado limpio de la luz a la sombra.
pub fn boton(id: impl Into<ElementId>, tono: Tono, tam: Tam) -> Stateful<Div> {
    let canto = tam.canto();
    let reposo = vec![
        sombra(0., canto, 0., c(tono.contorno)),
        sombra(0., canto + 8., 16., ca(0x000000, 0.38)),
    ];
    let mut encima = vec![
        sombra(0., canto + 2., 0., c(tono.contorno)),
        sombra(0., canto + 12., 20., ca(0x000000, 0.42)),
    ];
    if let Some(brillo) = tono.brillo {
        encima.push(sombra(0., 0., 28., ca(brillo, 0.32)));
    }
    let pulsado = vec![sombra(0., 1., 0., c(tono.contorno))];
    let (luz, sombra_baja) = (tono.luz, tono.sombra);
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .gap(px(9.))
        .h(px(tam.alto()))
        .px(px(tam.relleno()))
        .mb(px(canto))
        .rounded_full()
        .border_3()
        .border_color(c(tono.contorno))
        .bg(vertical(c(luz), c(sombra_baja)))
        .shadow(reposo)
        .cursor_pointer()
        .font_family(FIGTREE)
        .font_weight(FontWeight::BLACK)
        .text_size(px(tam.letra()))
        .text_color(c(tono.letra))
        .whitespace_nowrap()
        .hover(move |s| {
            s.bg(vertical(aclarar(luz, 0.05), aclarar(sombra_baja, 0.05)))
                .top(px(-2.))
                .shadow(encima.clone())
        })
        .active(move |s| s.top(px(canto - 1.)).shadow(pulsado.clone()))
}

/// Un botón apagado (sin acción posible ahora): el mismo dibujo, sin reaccionar.
pub fn apagado(boton: Stateful<Div>) -> Stateful<Div> {
    boton.opacity(0.55).cursor_default()
}

/// Las ocho rayitas doradas de las esquinas de un marco.
pub fn esquinas(largo: f32, color: Hsla) -> Vec<Div> {
    let linea = |w: f32, h: f32| div().absolute().w(px(w)).h(px(h)).bg(color);
    vec![
        linea(largo, 1.).top_0().left_0(),
        linea(1., largo).top_0().left_0(),
        linea(largo, 1.).top_0().right_0(),
        linea(1., largo).top_0().right_0(),
        linea(largo, 1.).bottom_0().left_0(),
        linea(1., largo).bottom_0().left_0(),
        linea(largo, 1.).bottom_0().right_0(),
        linea(1., largo).bottom_0().right_0(),
    ]
}

/// Un marco: panel oscuro con un filo fino y las esquinas en oro.
pub fn marco() -> Div {
    div()
        .relative()
        .bg(ca(0x0a0f19, 0.86))
        .border_1()
        .border_color(ca(0xffffff, 0.07))
        .children(esquinas(12., c(ORO)))
}

/// Un panel sin esquinas.
pub fn plano() -> Div {
    div()
        .relative()
        .bg(ca(0xffffff, 0.025))
        .border_1()
        .border_color(ca(0xffffff, 0.07))
}

/// Las esquinas por encima de una imagen que llena su marco.
pub fn esquinas_encima() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .children(esquinas(12., c(ORO)))
}

/// El título de una sección: rombo, versalitas doradas y una raya que se apaga.
pub fn titulo(s: &str) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(rombo(7., c(ORO)))
        .child(
            texto(11.5, FontWeight::EXTRA_BOLD, c(ORO_TEXTO))
                .whitespace_nowrap()
                .child(espaciado(&s.to_uppercase())),
        )
        .child(
            div()
                .flex_1()
                .h(px(1.))
                .bg(horizontal(ca(ORO, 0.45), ca(ORO, 0.))),
        )
}

/// Una etiqueta pequeña en píldora.
pub fn sello(s: &str, color: u32) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(22.))
        .px(px(10.))
        .rounded_full()
        .border_1()
        .border_color(ca(color, 0.45))
        .child(texto(10., FontWeight::EXTRA_BOLD, c(color)).child(espaciado(&s.to_uppercase())))
}

/// Un interruptor dorado.
pub fn interruptor(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(44.))
        .h(px(24.))
        .p(px(3.))
        .rounded_full()
        .cursor_pointer()
        .bg(if on { c(ORO) } else { ca(0xffffff, 0.16) })
        .child(
            div()
                .size(px(18.))
                .rounded_full()
                .ml(px(if on { 20. } else { 0. }))
                .bg(if on { c(0x1a1206) } else { c(0xffffff) }),
        )
}

/// Un punto de estado (en línea, sin conexión).
pub fn punto(color: u32) -> Div {
    div()
        .flex_none()
        .size(px(8.))
        .rounded_full()
        .bg(c(color))
        .border_2()
        .border_color(ca(color, 0.25))
}

/// Una pestaña subrayada con rombo, como en Mods y Consola.
pub fn pestana(
    id: impl Into<ElementId>,
    nombre: &str,
    cuenta: Option<String>,
    on: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.))
        .h(px(40.))
        .mr(px(22.))
        .cursor_pointer()
        .child(
            texto(
                14.5,
                if on {
                    FontWeight::EXTRA_BOLD
                } else {
                    FontWeight::BOLD
                },
                if on { c(0xffffff) } else { c(SUAVE) },
            )
            .child(nombre.to_string()),
        )
        .children(cuenta.map(|n| texto(12., FontWeight::EXTRA_BOLD, c(TENUE)).child(n)))
        .when(on, |d| {
            d.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(2.))
                    .bg(c(ORO)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-4.))
                    .left_0()
                    .right_0()
                    .flex()
                    .justify_center()
                    .child(rombo(8., c(ORO))),
            )
        })
        .hover(|s| s.opacity(0.92))
}

/// El fondo de las pantallas de trabajo: el paisaje de Navidad desenfocado y oscuro.
pub fn fondo_borroso() -> Div {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .bg(c(FONDO))
        .child(
            imagen("fondo-borroso.webp")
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
                .size_full()
                .bg(vertical(ca(FONDO, 0.), ca(FONDO, 0.45))),
        )
}

/// Separador vertical.
pub fn separador(alto: f32) -> Div {
    div()
        .flex_none()
        .w(px(1.))
        .h(px(alto))
        .bg(ca(0xffffff, 0.12))
}

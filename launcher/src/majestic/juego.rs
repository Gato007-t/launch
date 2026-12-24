//! Juego: toda la configuración del juego desde el launcher, sin abrirlo. «Todas» es la global, que
//! siguen las instancias; «Solo …» es la de la instancia elegida, que puede tener la suya propia.
//! Lo elegido se escribe en los archivos del juego justo antes de abrirlo, y lo que se cambia
//! dentro del juego vuelve aquí (`horizon_launcher::ajustes_juego`).
use super::*;
use gpui::{
    canvas, Bounds, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
};
use horizon_launcher::ajustes_juego::{
    self as aj, Ajuste, Barra, Control, Guardado, Impacto, Valores, AJUSTES, DE_FABRICA, SECCIONES,
};
use horizon_launcher::instances::Instance;
use servers_page::Field;
use std::{cell::Cell, collections::HashMap, path::Path, rc::Rc};

/// Hasta cuántas letras caben los valores de una lista en una fila de botones; con más, la lista se
/// abre debajo.
const LETRAS_EN_FILA: usize = 34;

#[derive(Default)]
pub(crate) struct Juego {
    guardado: Guardado,
    /// Lo que se ve: los valores de la global o de la instancia.
    valores: Valores,
    /// Solo la instancia elegida.
    solo: bool,
    /// De quién son `valores` (y si es solo suya); `None`: hay que leerlos.
    de: Option<(bool, Option<String>)>,
    /// 0, los perfiles; desde 1, `SECCIONES[seccion - 1]`.
    pub(super) seccion: usize,
    /// La lista desplegada.
    abierta: Option<&'static str>,
    /// La barra que se arrastra y por dónde va.
    arrastre: Option<(&'static str, f64)>,
    carriles: HashMap<&'static str, Rc<Cell<Option<Bounds<Pixels>>>>>,
    /// Lo que pasó con el último cambio que hay que contar.
    aviso: Option<Result<String, String>>,
    /// La memoria del ordenador, leída una vez.
    ram: Option<u32>,
    /// El juego estaba abierto: al cerrarse se vuelve a leer lo que se cambió dentro.
    jugaba: bool,
}

impl Juego {
    /// Que la próxima vez que se vea se lea de nuevo del disco.
    pub(super) fn releer(&mut self) {
        self.de = None;
        self.abierta = None;
        self.arrastre = None;
        self.aviso = None;
    }

    /// Que se vea la de la instancia elegida, no la de todas.
    pub(super) fn solo_esta(&mut self) {
        self.solo = true;
        self.releer();
    }
}

/// Si ese ajuste sirve para `instancia` (`None`: la global, donde están todos).
fn sirve(a: &Ajuste, instancia: Option<&Instance>) -> bool {
    let clave = a.clave.archivo().unwrap_or("");
    let de_java = matches!(clave, "l.memoria" | "l.jvm");
    match instancia {
        None => true,
        Some(i) if i.java.is_some() => {
            de_java || clave == "l.argumentos" || clave.starts_with("o.") || a.id == "ventana"
        }
        Some(_) => !de_java,
    }
}

fn sin_tildes(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|ch| match ch {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            _ => ch,
        })
        .collect()
}

/// Un botón pequeño cuadrado con un icono o un signo.
fn cuadrito(id: impl Into<ElementId>, signo: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(28.))
        .rounded(px(4.))
        .cursor_pointer()
        .bg(ca(0xffffff, 0.06))
        .hover(|s| s.bg(ca(0xffffff, 0.14)))
        .child(texto(16., FontWeight::BOLD, c(TINTA)).child(signo))
}

impl Launcher {
    /// La instancia de la que se ve la configuración: ninguna, en la global.
    fn juego_instancia(&self) -> Option<Instance> {
        if self.majestic.juego.solo {
            self.selected_instance().cloned()
        } else {
            None
        }
    }

    /// Lee (y si `f` lo pide, cambia) la configuración guardada, y deja la pantalla al día.
    fn juego_cambiar(
        &mut self,
        f: impl FnOnce(&mut Guardado, Option<(&str, &Path)>) -> Result<(), String>,
    ) {
        let instancia = self.juego_instancia();
        let quien = instancia
            .as_ref()
            .map(|i| (i.id.as_str(), i.home.as_path()));
        let siguen: Vec<_> = self
            .instances
            .list
            .iter()
            .map(|i| (i.id.clone(), i.home.clone()))
            .collect();
        let ((hecho, guardado, valores), escrito) = aj::cambiar(|g| {
            for (id, home) in &siguen {
                g.adoptar(id, home);
            }
            let hecho = f(g, quien);
            let valores = g.valores(quien);
            (hecho, g.clone(), valores)
        });
        let juego = &mut self.majestic.juego;
        juego.aviso = hecho.and(escrito).err().map(Err);
        juego.guardado = guardado;
        juego.valores = valores;
        juego.de = Some((juego.solo, instancia.map(|i| i.id)));
    }

    /// Lee la configuración si aún no se ha leído, si se eligió otra instancia o si se acaba de
    /// cerrar el juego.
    fn juego_al_dia(&mut self) {
        let jugando = self.client.is_some();
        let cerrado = std::mem::replace(&mut self.majestic.juego.jugaba, jugando) && !jugando;
        let de = Some((
            self.majestic.juego.solo,
            self.juego_instancia().map(|i| i.id),
        ));
        if !cerrado && self.majestic.juego.de == de {
            return;
        }
        self.juego_cambiar(|_, _| Ok(()));
        for (campo, clave) in [
            (Field::JuegoArgumentos, "l.argumentos"),
            (Field::JuegoJvm, "l.jvm"),
        ] {
            let valor = self.majestic.juego.valores.get(clave).cloned();
            self.servers.text(campo).set(valor.unwrap_or_default());
        }
    }

    fn juego_poner(&mut self, a: &'static Ajuste, valor: String) {
        self.juego_cambiar(|g, quien| g.poner(quien, a, &valor));
    }

    /// Guarda lo escrito en los argumentos (Intro o «Guardar»).
    pub(crate) fn juego_guardar_textos(&mut self) {
        for (campo, id) in [
            (Field::JuegoArgumentos, "argumentos"),
            (Field::JuegoJvm, "jvm"),
        ] {
            let valor = self.servers.value(campo).trim().to_string();
            let a = aj::ajuste(id).expect("está en la tabla");
            if a.leer(&self.majestic.juego.valores) != valor {
                self.juego_poner(a, valor);
            }
        }
    }

    /// Guarda lo que hay puesto como un perfil del jugador, con el nombre escrito.
    pub(crate) fn juego_guardar_perfil(&mut self) {
        let nombre = self.servers.value(Field::PerfilNombre).trim().to_string();
        if nombre.is_empty() {
            self.servers.focus_soon = Some(Field::PerfilNombre);
            return;
        }
        self.juego_cambiar(|g, quien| {
            let perfil = aj::Perfil::de(&nombre, &g.valores(quien));
            g.perfiles.retain(|p| p.nombre != perfil.nombre);
            g.perfiles.push(perfil);
            Ok(())
        });
        self.servers.text(Field::PerfilNombre).set(String::new());
        self.juego_contar(format!("Perfil «{nombre}» guardado."));
    }

    /// Cuenta que salió bien, si no hubo un error que contar.
    fn juego_contar(&mut self, que: String) {
        if self.majestic.juego.aviso.is_none() {
            self.majestic.juego.aviso = Some(Ok(que));
        }
    }

    /// Un campo de texto con el dibujo de Majestic.
    pub(super) fn majestic_campo(
        &mut self,
        f: Field,
        hueco: &'static str,
        ancho: f32,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let con_foco = self.servers.has_focus(f);
        self.field(f, hueco, ancho, cx)
            .flex_none()
            .h(px(40.))
            .px(px(14.))
            .rounded(px(4.))
            .font_family(LETRA)
            .text_size(px(14.))
            .text_color(c(TINTA))
            .bg(ca(0xffffff, if con_foco { 0.1 } else { 0.05 }))
            .border_1()
            .border_color(if con_foco {
                c(VIOLETA)
            } else {
                ca(0xffffff, 0.1)
            })
    }

    /// El valor de una barra bajo el ratón.
    fn juego_arrastrar(
        &mut self,
        id: &'static str,
        b: Barra,
        en: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let Some(zona) = self.majestic.juego.carriles.get(id).and_then(|z| z.get()) else {
            return;
        };
        let ancho = f32::from(zona.size.width);
        if ancho <= 0. {
            return;
        }
        let parte = (f32::from(en.x - zona.origin.x) / ancho).clamp(0., 1.);
        let visto = b.min + parte as f64 * (b.max - b.min);
        let visto = b.min + ((visto - b.min) / b.paso).round() * b.paso;
        self.majestic.juego.arrastre = Some((id, visto.min(b.max)));
        cx.notify();
    }

    fn juego_soltar(&mut self, a: &'static Ajuste, b: Barra, cx: &mut Context<Self>) {
        let Some((id, visto)) = self.majestic.juego.arrastre else {
            return;
        };
        if id != a.id {
            return;
        }
        self.majestic.juego.arrastre = None;
        self.juego_poner(a, b.a(visto));
        cx.notify();
    }

    fn juego_barra(
        &mut self,
        a: &'static Ajuste,
        b: Barra,
        guardado: &str,
        vivo: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let visto = match self.majestic.juego.arrastre {
            Some((id, v)) if id == a.id => v,
            _ => b.de(guardado).or_else(|| b.de(a.defecto)).unwrap_or(b.min),
        };
        let parte = ((visto - b.min) / (b.max - b.min)).clamp(0., 1.) as f32;
        let zona = self
            .majestic
            .juego
            .carriles
            .entry(a.id)
            .or_default()
            .clone();
        let carril = div()
            .id(ElementId::Name(format!("juego-barra-{}", a.id).into()))
            .relative()
            .flex_none()
            .w(px(190.))
            .h(px(28.))
            .child(
                canvas(
                    move |limites, _, _| zona.set(Some(limites)),
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top(px(11.))
                    .h(px(6.))
                    .rounded_full()
                    .bg(ca(0xffffff, 0.1))
                    .child(
                        div()
                            .h_full()
                            .w(relative(parte))
                            .rounded_full()
                            .bg(degradado()),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .top(px(6.))
                    .left(relative(parte))
                    .ml(px(-8.))
                    .size(px(16.))
                    .rounded_full()
                    .bg(c(0xffffff))
                    .border_2()
                    .border_color(c(VIOLETA)),
            )
            .when(vivo, |d| {
                d.cursor_pointer()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                            this.juego_arrastrar(a.id, b, ev.position, cx);
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, _: &MouseUpEvent, _, cx| {
                            this.juego_soltar(a, b, cx)
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(move |this, _: &MouseUpEvent, _, cx| {
                            this.juego_soltar(a, b, cx)
                        }),
                    )
            });
        let paso = |signo: &'static str, cuanto: f64| {
            cuadrito(
                ElementId::Name(format!("juego-paso-{}{signo}", a.id).into()),
                signo,
            )
            .when(vivo, |d| {
                d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    let nuevo = (visto + cuanto).clamp(b.min, b.max);
                    this.juego_poner(a, b.a(nuevo));
                    cx.notify();
                }))
            })
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .child(
                texto(14., FontWeight::BOLD, c(LILA))
                    .w(px(104.))
                    .text_right()
                    .whitespace_nowrap()
                    .child(b.decir(visto)),
            )
            .child(paso("−", -b.paso))
            .child(carril)
            .child(paso("+", b.paso))
    }

    /// Una fila: el nombre, cuánto se nota, qué hace y su control.
    fn juego_fila(&mut self, a: &'static Ajuste, vivo: bool, cx: &mut Context<Self>) -> Div {
        let valor = a.leer(&self.majestic.juego.valores);
        let tocado = !a.de_fabrica(&self.majestic.juego.valores);
        let abierta = self.majestic.juego.abierta == Some(a.id);
        let mut debajo: Option<Div> = None;
        let control: AnyElement = match a.control {
            Control::Interruptor => {
                let on = valor == "true";
                let i = interruptor(ElementId::Name(format!("juego-{}", a.id).into()), on);
                if vivo {
                    i.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.juego_poner(a, if on { "false" } else { "true" }.into());
                        cx.notify();
                    }))
                    .into_any_element()
                } else {
                    i.into_any_element()
                }
            }
            Control::Lista(opciones) => {
                let opcion = |(i, (v, nombre)): (usize, &(&'static str, &'static str))| {
                    let v = *v;
                    pestana(
                        ElementId::Name(format!("juego-{}-{i}", a.id).into()),
                        nombre,
                        None,
                        valor == v,
                    )
                    .h(px(30.))
                    .px(px(11.))
                    .when(vivo, |d| {
                        d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.majestic.juego.abierta = None;
                            this.juego_poner(a, v.into());
                            cx.notify();
                        }))
                    })
                };
                let letras: usize = opciones.iter().map(|(_, n)| n.chars().count() + 3).sum();
                if letras <= LETRAS_EN_FILA + 3 * opciones.len() {
                    pestanas()
                        .children(opciones.iter().enumerate().map(opcion))
                        .into_any_element()
                } else {
                    if abierta {
                        debajo = Some(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(px(6.))
                                .p(px(8.))
                                .rounded(px(5.))
                                .bg(ca(0xffffff, 0.04))
                                .children(opciones.iter().enumerate().map(opcion)),
                        );
                    }
                    let nombre = opciones
                        .iter()
                        .find(|(v, _)| *v == valor)
                        .map_or(valor.as_str(), |(_, n)| n);
                    boton(
                        ElementId::Name(format!("juego-{}", a.id).into()),
                        Tono::Secundario,
                        Tam::Chico,
                    )
                    .child(nombre.to_string())
                    .child(icono("chevron", 12., c(SUAVE)))
                    .when(vivo, |d| {
                        d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            let abierta = &mut this.majestic.juego.abierta;
                            *abierta = (*abierta != Some(a.id)).then_some(a.id);
                            cx.notify();
                        }))
                    })
                    .into_any_element()
                }
            }
            Control::Barra(b) => self.juego_barra(a, b, &valor, vivo, cx).into_any_element(),
            Control::Ram => {
                let total = *self
                    .majestic
                    .juego
                    .ram
                    .get_or_insert_with(horizon_launcher::launch::total_memory_mb);
                self.juego_barra(a, Barra::ram(total), &valor, vivo, cx)
                    .into_any_element()
            }
            Control::Texto => {
                let (campo, hueco) = if a.id == "jvm" {
                    (Field::JuegoJvm, "-XX:+UseZGC")
                } else {
                    (Field::JuegoArgumentos, "Ninguno")
                };
                let cambiado = self.servers.value(campo).trim() != valor;
                let entrada = self.majestic_campo(campo, hueco, 300., cx);
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .child(entrada)
                    .children((cambiado && vivo).then(|| {
                        boton(
                            ElementId::Name(format!("juego-guardar-{}", a.id).into()),
                            Tono::Principal,
                            Tam::Chico,
                        )
                        .child("Guardar")
                        .on_click(cx.listener(
                            |this, _: &ClickEvent, _, cx| {
                                this.juego_guardar_textos();
                                cx.notify();
                            },
                        ))
                    }))
                    .into_any_element()
            }
        };
        let impacto = match a.impacto {
            Impacto::Alto => Some(("Se nota mucho", ROJO_TEXTO)),
            Impacto::Medio => Some(("Se nota", AMBAR)),
            Impacto::Ayuda => Some(("Da FPS", VERDE_TEXTO)),
            Impacto::Bajo | Impacto::Nada => None,
        };
        let volver = (tocado && vivo && !matches!(a.control, Control::Texto)).then(|| {
            div()
                .id(ElementId::Name(format!("juego-volver-{}", a.id).into()))
                .flex_none()
                .cursor_pointer()
                .opacity(0.7)
                .hover(|s| s.opacity(1.))
                .child(icono("girar", 14., c(LILA)))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.juego_poner(a, a.defecto.into());
                    cx.notify();
                }))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .py(px(12.))
            .border_b_1()
            .border_color(ca(0xffffff, 0.06))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(3.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(9.))
                                    .child(texto(14.5, FontWeight::BOLD, c(TINTA)).child(a.nombre))
                                    .children(impacto.map(|(s, color)| {
                                        texto(11.5, FontWeight::BOLD, c(color))
                                            .whitespace_nowrap()
                                            .child(s)
                                    }))
                                    .children(volver),
                            )
                            .children((!a.detalle.is_empty()).then(|| {
                                texto(12.5, FontWeight::NORMAL, c(TENUE))
                                    .line_height(px(18.))
                                    .child(a.detalle)
                            })),
                    )
                    .child(
                        div()
                            .flex_none()
                            .when(!vivo, |d| d.opacity(0.5))
                            .child(control),
                    ),
            )
            .children(debajo)
    }

    /// Los ajustes de `cuales`, juntos por grupos.
    fn juego_grupos(
        &mut self,
        cuales: Vec<&'static Ajuste>,
        vivo: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut fuera = div().flex().flex_col().gap(px(18.));
        let mut vistos: Vec<&'static str> = Vec::new();
        for a in &cuales {
            if !vistos.contains(&a.grupo) {
                vistos.push(a.grupo);
            }
        }
        for grupo in vistos {
            let mut caja = div().flex().flex_col().child(titulo(grupo));
            for a in cuales.iter().filter(|a| a.grupo == grupo) {
                caja = caja.child(self.juego_fila(a, vivo, cx));
            }
            fuera = fuera.child(caja);
        }
        fuera
    }

    /// Los perfiles: los de fábrica, los tuyos y guardar uno con lo que hay puesto.
    fn juego_perfiles(
        &mut self,
        instancia: Option<&Instance>,
        vivo: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let java = instancia.is_some_and(|i| i.java.is_some());
        let valores = self.majestic.juego.valores.clone();
        let tarjeta_de =
            |id: ElementId, icono_: &str, nombre: String, detalle: String, on: bool| {
                let base = if on { tarjeta_elegida() } else { tarjeta() };
                base.id(id)
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .w(relative(0.488))
                    .p(px(16.))
                    .when(vivo, |d| {
                        d.cursor_pointer()
                            .when(!on, |d| d.hover(|s| s.border_color(ca(LILA, 0.4))))
                    })
                    .when(!vivo, |d| d.opacity(0.5))
                    .child(hueco_icono(icono_, 42., if on { VERDE } else { VIOLETA }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(9.))
                                    .child(
                                        texto(15., FontWeight::BOLD, c(TINTA))
                                            .truncate()
                                            .child(nombre),
                                    )
                                    .children(on.then(|| sello("Puesto", VERDE_TEXTO))),
                            )
                            .child(
                                texto(12.5, FontWeight::NORMAL, c(SUAVE))
                                    .line_height(px(18.))
                                    .child(detalle),
                            ),
                    )
            };
        let mut fabrica = div().flex().flex_wrap().justify_between().gap_y(px(12.));
        for p in DE_FABRICA
            .iter()
            .filter(|p| !java || !matches!(p.id, "rtx" | "rtx-shaders" | "competitivo"))
        {
            fabrica = fabrica.child(
                tarjeta_de(
                    ElementId::Name(format!("perfil-{}", p.id).into()),
                    p.icono,
                    p.nombre.into(),
                    p.detalle.into(),
                    p.puesto(&valores),
                )
                .when(vivo, |d| {
                    d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.juego_cambiar(|g, quien| {
                            let mut v = g.valores(quien);
                            p.poner(&mut v);
                            g.reemplazar(quien, v)
                        });
                        this.juego_contar(format!(
                            "«{}» puesto. Se aplica al abrir el juego.",
                            p.nombre
                        ));
                        cx.notify();
                    }))
                }),
            );
        }
        let suyos = self.majestic.juego.guardado.perfiles.clone();
        let mut mios = div().flex().flex_wrap().justify_between().gap_y(px(12.));
        for (i, p) in suyos.iter().enumerate() {
            let (nombre, borrar) = (p.nombre.clone(), p.nombre.clone());
            let on = p.valores.iter().all(|(k, v)| valores.get(k) == Some(v));
            mios = mios.child(
                tarjeta_de(
                    ElementId::named_usize("perfil-mio", i),
                    "usuario",
                    p.nombre.clone(),
                    "Tuyo.".into(),
                    on,
                )
                .child(
                    div()
                        .id(ElementId::named_usize("perfil-borrar", i))
                        .flex_none()
                        .p(px(8.))
                        .cursor_pointer()
                        .child(icono("papelera", 16., c(TENUE)))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            cx.stop_propagation();
                            this.juego_cambiar(|g, _| {
                                g.perfiles.retain(|p| p.nombre != borrar);
                                Ok(())
                            });
                            cx.notify();
                        })),
                )
                .when(vivo, |d| {
                    d.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.juego_cambiar(|g, quien| {
                            let Some(p) = g.perfiles.iter().find(|p| p.nombre == nombre).cloned()
                            else {
                                return Ok(());
                            };
                            let mut v = g.valores(quien);
                            v.extend(p.valores);
                            g.reemplazar(quien, v)
                        });
                        this.juego_contar(format!(
                            "«{nombre}» puesto. Se aplica al abrir el juego."
                        ));
                        cx.notify();
                    }))
                }),
            );
        }
        let campo = self.majestic_campo(Field::PerfilNombre, "Nombre del perfil", 260., cx);
        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(titulo("De fábrica"))
            .child(fabrica)
            .child(titulo("Los tuyos"))
            .children((!suyos.is_empty()).then_some(mios))
            .child(
                div().flex().items_center().gap(px(10.)).child(campo).child(
                    boton("perfil-guardar", Tono::Secundario, Tam::Chico)
                        .h(px(40.))
                        .child(icono("mas", 14., c(Tono::Secundario.letra())))
                        .child("Guardar lo que hay ahora")
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.juego_guardar_perfil();
                            cx.notify();
                        })),
                ),
            )
    }

    /// De quién es la configuración que se ve: todas las instancias o solo la elegida.
    fn juego_de_quien(&mut self, cx: &mut Context<Self>) -> Div {
        let solo = self.majestic.juego.solo;
        let nombre = self
            .selected_instance()
            .map_or_else(|| "esta instancia".to_string(), |i| i.name.clone());
        let corto: String = if nombre.chars().count() > 22 {
            nombre.chars().take(21).chain(['…']).collect()
        } else {
            nombre
        };
        let opcion = |id: &'static str, nombre: &str, suya: bool| {
            pestana(id, nombre, None, solo == suya).on_click(cx.listener(
                move |this, _: &ClickEvent, _, cx| {
                    this.majestic.juego.solo = suya;
                    this.majestic.juego.releer();
                    cx.notify();
                },
            ))
        };
        pestanas()
            .child(opcion("juego-global", "Todas las instancias", false))
            .child(opcion("juego-solo", &format!("Solo {corto}"), true))
    }

    pub(super) fn majestic_juego(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        self.juego_al_dia();
        let instancia = self.juego_instancia();
        let propia = instancia
            .as_ref()
            .is_some_and(|i| self.majestic.juego.guardado.es_propia(&i.id));
        let jugando = self.client.is_some();
        // La de una instancia abierta la escribe el juego al cerrarse: se cambia desde dentro.
        let vivo = match &instancia {
            Some(_) => propia && !jugando,
            None => true,
        };
        let seccion = self.majestic.juego.seccion.min(SECCIONES.len());

        let entradas = std::iter::once(("estrella", "Perfiles")).chain(
            SECCIONES
                .iter()
                .map(|(_, icono_, nombre, _)| (*icono_, *nombre)),
        );
        let mut lateral = div().w(px(230.)).flex_none().flex().flex_col().gap(px(4.));
        let buscador = self.majestic_campo(Field::JuegoBuscar, "Buscar un ajuste", 230., cx);
        lateral = lateral.child(div().pb(px(8.)).child(buscador));
        let buscado = sin_tildes(self.servers.value(Field::JuegoBuscar).trim());
        for (i, (icono_, nombre)) in entradas.enumerate() {
            let on = i == seccion && buscado.is_empty();
            lateral = lateral.child(
                div()
                    .id(ElementId::named_usize("juego-seccion", i))
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(44.))
                    .px(px(16.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .when(on, |d| {
                        d.bg(degradado_suave(0.22))
                            .border_1()
                            .border_color(ca(VIOLETA, 0.5))
                    })
                    .when(!on, |d| d.hover(|s| s.bg(ca(0xffffff, 0.03))))
                    .child(icono(icono_, 17., if on { c(LILA) } else { c(TENUE) }))
                    .child(
                        texto(
                            14.,
                            FontWeight::BOLD,
                            if on { c(0xffffff) } else { c(SUAVE) },
                        )
                        .child(nombre),
                    )
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.majestic.juego.seccion = i;
                        this.majestic.juego.abierta = None;
                        this.servers.text(Field::JuegoBuscar).set(String::new());
                        cx.notify();
                    })),
            );
        }

        // Una instancia sin la suya: se dice, y se le da con un botón.
        let aviso_de = instancia.clone().map(|i| {
            let (nombre, detalle, etiqueta) = if propia {
                (
                    "Tiene su propia configuración",
                    if jugando {
                        "El juego está abierto: cámbiala dentro, o ciérralo para cambiarla aquí."
                    } else {
                        "Lo que cambies aquí solo es de esta instancia."
                    },
                    "Volver a la de todas",
                )
            } else {
                (
                    "Sigue la configuración de todas",
                    "Dale la suya para cambiarla sin tocar las demás.",
                    "Darle la suya",
                )
            };
            let b = boton(
                "juego-propia",
                if propia {
                    Tono::Secundario
                } else {
                    Tono::Principal
                },
                Tam::Chico,
            )
            .child(etiqueta);
            plano()
                .flex()
                .items_center()
                .gap(px(16.))
                .px(px(18.))
                .py(px(14.))
                .child(hueco_icono("cubo", 38., VIOLETA))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(3.))
                        .child(texto(14.5, FontWeight::BOLD, c(TINTA)).child(nombre))
                        .child(texto(12.5, FontWeight::NORMAL, c(SUAVE)).child(detalle)),
                )
                .child(if jugando {
                    apagado(b)
                } else {
                    b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        let i = i.clone();
                        this.juego_cambiar(move |g, _| g.separar(&i, !propia));
                        cx.notify();
                    }))
                })
        });

        let mut panel = tarjeta()
            .flex_1()
            .min_w_0()
            .px(px(28.))
            .py(px(22.))
            .flex()
            .flex_col()
            .gap(px(16.));
        let contenido = if !buscado.is_empty() {
            let hallados: Vec<_> = AJUSTES
                .iter()
                .filter(|a| sirve(a, instancia.as_ref()))
                .filter(|a| {
                    [a.nombre, a.grupo, a.detalle]
                        .iter()
                        .any(|s| sin_tildes(s).contains(&buscado))
                })
                .collect();
            if hallados.is_empty() {
                texto(14., FontWeight::NORMAL, c(SUAVE)).child("Ningún ajuste se llama así.")
            } else {
                self.juego_grupos(hallados, vivo, cx)
            }
        } else if seccion == 0 {
            self.juego_perfiles(instancia.as_ref(), vivo, cx)
        } else {
            let (cual, _, nombre, detalle) = SECCIONES[seccion - 1];
            let cuales: Vec<_> = AJUSTES
                .iter()
                .filter(|a| a.seccion == cual && sirve(a, instancia.as_ref()))
                .collect();
            let grupos = if cuales.is_empty() {
                texto(14., FontWeight::NORMAL, c(SUAVE))
                    .child("El Minecraft de Java no tiene estos ajustes.")
            } else {
                self.juego_grupos(cuales, vivo, cx)
            };
            div()
                .flex()
                .flex_col()
                .gap(px(18.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(titular(20., c(0xffffff)).child(nombre))
                        .child(texto(13.5, FontWeight::NORMAL, c(TENUE)).child(detalle)),
                )
                .child(grupos)
        };
        let aviso = match &self.majestic.juego.aviso {
            Some(Ok(bien)) => Some((bien.clone(), VERDE_TEXTO)),
            Some(Err(mal)) => Some((format!("No se pudo guardar: {mal}"), ROJO_TEXTO)),
            None if jugando && instancia.is_none() => Some((
                "El juego está abierto: lo que cambies aquí se aplica la próxima vez que lo abras."
                    .into(),
                AMBAR,
            )),
            None => None,
        };
        panel = panel
            .children(aviso_de)
            .children(aviso.map(|(s, color)| {
                texto(13.5, FontWeight::SEMIBOLD, c(color))
                    .line_height(px(20.))
                    .child(s)
            }))
            .child(contenido)
            .when(vivo, |d| {
                d.child(
                    div().flex().child(
                        boton("juego-fabrica", Tono::Secundario, Tam::Chico)
                            .child(icono("girar", 14., c(Tono::Secundario.letra())))
                            .child("Dejarlo todo como de fábrica")
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                this.juego_cambiar(|g, quien| {
                                    let mut v = g.valores(quien);
                                    aj::de_serie_todo(&mut v);
                                    g.reemplazar(quien, v)
                                });
                                this.juego_contar("Todo como de fábrica.".into());
                                cx.notify();
                            })),
                    ),
                )
            });
        let selector = self.juego_de_quien(cx);
        cuerpo("pantalla-juego")
            // La barra que se arrastra sigue al ratón aunque se salga de su carril.
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                let Some((id, _)) = this.majestic.juego.arrastre else {
                    return;
                };
                if ev.pressed_button != Some(MouseButton::Left) {
                    return;
                }
                let barra = match aj::ajuste(id).map(|a| a.control) {
                    Some(Control::Barra(b)) => b,
                    _ => Barra::ram(this.majestic.juego.ram.unwrap_or(8192)),
                };
                this.juego_arrastrar(id, barra, ev.position, cx);
            }))
            .child(Self::majestic_cabecera(
                "Configuración del juego",
                "Se guarda sola y se aplica al abrir el juego. Lo que cambies dentro del juego \
                 también queda aquí."
                    .into(),
                Some(selector),
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .gap(px(22.))
                    .items_start()
                    .child(lateral)
                    .child(panel),
            )
    }
}

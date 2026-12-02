//! Mods y paquetes: los mods de Horizon de la instalación (`mods_horizon`) y lo más descargado de
//! Modrinth con sus imágenes de verdad. «Instalar» usa el instalador del launcher
//! (`browser::installed::install`): la versión que el juego lee (para los shaders, una de Iris u
//! OptiFine), su suma comprobada y apuntada en `mod-browser.json`, en la carpeta de la instalación
//! (`shaderpacks` o `resourcepacks`). Los paquetes de datos van dentro de un mundo, así que esos
//! se abren en Modrinth.
use super::*;
use horizon_launcher::browser::{installed, modrinth::Modrinth, Source};

/// Las pestañas: la primera, los mods de Horizon; las demás, los tipos de Modrinth de [`TIPOS`].
pub(crate) const PESTANAS: [&str; 4] = [
    "Mods de Horizon",
    "Shaders",
    "Paquetes de recursos",
    "Paquetes de datos",
];

/// Tipo de Modrinth, nombre en pantalla, carpeta de la instalación (ninguna: va en un mundo) y la
/// página de Modrinth con todos.
pub(crate) const TIPOS: [(&str, &str, Option<&str>, &str); 3] = [
    (
        "shader",
        "Shaders",
        Some("shaderpacks"),
        "https://modrinth.com/shaders",
    ),
    (
        "resourcepack",
        "Paquetes de recursos",
        Some("resourcepacks"),
        "https://modrinth.com/resourcepacks",
    ),
    (
        "datapack",
        "Paquetes de datos",
        None,
        "https://modrinth.com/datapacks",
    ),
];

impl Launcher {
    pub(super) fn fantastic_carpeta_juego(&self) -> std::path::PathBuf {
        self.selected_instance()
            .map(|i| i.home.clone())
            .unwrap_or_else(backend::game_home)
    }

    fn fantastic_instalar(&mut self, slug: String, cx: &mut Context<Self>) {
        let Some(m) = self.fantastic.mods_tipo.checked_sub(1) else {
            return;
        };
        let Some(carpeta) = TIPOS[m].2 else {
            return;
        };
        if self.fantastic.instalando.is_some() {
            return;
        }
        let home = self.fantastic_carpeta_juego();
        let shader = carpeta == "shaderpacks";
        let donde = if shader {
            "Ya está activado: se ve al entrar en un mundo. Para cambiarlo o quitarlo: Opciones → \
             Ajustes de vídeo → Shaders."
        } else {
            "Actívalo en el juego: Opciones → Paquetes de recursos."
        };
        self.fantastic.instalando = Some(slug.clone());
        self.fantastic.aviso_mods = None;
        cx.spawn(async move |this, cx| {
            let s = slug.clone();
            // La versión que el juego lee, comprobada por su suma antes de quedarse en la carpeta.
            let r = cx
                .background_spawn(async move {
                    let proyecto = Modrinth.project(&s)?;
                    let puestos =
                        installed::install(&Modrinth, &proyecto, true, &home, &|_, _| {})?;
                    // Un shader queda elegido en el juego: solo corre uno a la vez.
                    if shader {
                        if let Some(archivo) = puestos
                            .iter()
                            .find(|e| e.project == proyecto.id)
                            .and_then(|e| e.file.strip_prefix("shaderpacks/"))
                        {
                            activar_shader(&home, archivo)?;
                        }
                    }
                    Ok::<_, String>(proyecto.title)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.fantastic.instalando = None;
                match r {
                    Ok(nombre) => {
                        this.fantastic.instalados.insert(slug.clone());
                        this.fantastic.aviso_mods =
                            Some(Ok(format!("Instalado: {nombre}. {donde}")));
                    }
                    Err(e) => {
                        this.fantastic.aviso_mods = Some(Err(format!("No se pudo instalar: {e}")))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn fantastic_boton_instalar(
        &self,
        id: String,
        slug: &str,
        ya: &std::collections::HashSet<String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tipo = self.fantastic.mods_tipo.saturating_sub(1);
        if TIPOS[tipo].2.is_none() {
            let url = format!("https://modrinth.com/datapack/{slug}");
            return boton(SharedString::from(id), NOCHE, Tam::Chico)
                .child("Ver en Modrinth")
                .on_click(abrir(url));
        }
        if self.fantastic.instalados.contains(slug) || ya.contains(slug) {
            return boton(SharedString::from(id), ESTADO, Tam::Chico)
                .child(icono("check", 15., c(ESTADO.letra)))
                .child("Instalado");
        }
        if self.fantastic.instalando.as_deref() == Some(slug) {
            return apagado(
                boton(SharedString::from(id), PRINCIPAL, Tam::Chico).child("Instalando…"),
            );
        }
        let slug = slug.to_string();
        let b = boton(SharedString::from(id), PRINCIPAL, Tam::Chico).child("Instalar");
        if self.fantastic.instalando.is_some() {
            return apagado(b);
        }
        b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.fantastic_instalar(slug.clone(), cx);
            cx.notify();
        }))
    }

    pub(super) fn fantastic_mods(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let pestana_elegida = self.fantastic.mods_tipo;
        let tipo = pestana_elegida.saturating_sub(1);
        let (clase, _, _, todos) = TIPOS[tipo];
        let derecha = (pestana_elegida > 0).then(|| {
            div().child(
                boton("mods-explorar", NOCHE, Tam::Chico)
                    .child(icono("buscar", 15., c(NOCHE.letra)))
                    .child("Explorar en Modrinth")
                    .on_click(abrir(todos.to_string())),
            )
        });
        let cabecera = Self::fantastic_cabecera(
            "Mods y paquetes",
            if pestana_elegida == 0 {
                "Los mods de Horizon (.hmod) de esta instalación.".into()
            } else if clase == "shader" {
                "Primero los probados en Fantastic Edition; después, lo más descargado de Modrinth."
                    .into()
            } else {
                "Desde Modrinth: lo más descargado de cada tipo.".into()
            },
            derecha,
        );
        let mut pestanas = div()
            .flex_shrink_0()
            .flex()
            .items_center()
            .border_b_1()
            .border_color(ca(0xffffff, 0.07));
        for (i, nombre) in PESTANAS.iter().enumerate() {
            pestanas = pestanas.child(
                pestana(
                    ElementId::named_usize("mods-tipo", i),
                    nombre,
                    None,
                    i == pestana_elegida,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.fantastic.mods_tipo = i;
                    cx.notify();
                })),
            );
        }
        let mut pagina = cuerpo("pantalla-mods").child(cabecera).child(pestanas);
        if pestana_elegida == 0 {
            return pagina.child(self.fantastic_mods_horizon(cx));
        }
        let pedido = &self.fantastic.mods[tipo];
        let lista = pedido.dato.clone();
        let error = pedido.error.clone();
        // Lo que el instalador ya puso en esta instalación (por su slug de Modrinth).
        let ya: std::collections::HashSet<String> =
            installed::Installed::load(&self.fantastic_carpeta_juego())
                .entries
                .into_iter()
                .filter(|e| e.source == horizon_launcher::browser::SourceId::Modrinth)
                .map(|e| e.slug)
                .collect();
        if let Some(aviso) = self.fantastic.aviso_mods.clone() {
            let (color, texto_aviso) = match aviso {
                Ok(t) => (VERDE_AGUA_TEXTO, t),
                Err(t) => (0xff9f9a, t),
            };
            pagina = pagina.child(texto(13.5, FontWeight::BOLD, c(color)).child(texto_aviso));
        }
        let Some(lista) = lista.filter(|l| !l.is_empty()) else {
            return pagina.child(marco().p(px(28.)).child(
                texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(match error {
                    Some(e) => format!("No se pudo hablar con Modrinth: {e}"),
                    None => "Cargando lo más descargado de Modrinth…".into(),
                }),
            ));
        };

        // El destacado: el más descargado.
        let primero = lista[0].clone();
        let mut destacado = marco().flex_shrink_0().flex().h(px(220.)).overflow_hidden();
        destacado = destacado.child(
            div()
                .relative()
                .w(relative(0.52))
                .h_full()
                .flex_none()
                .overflow_hidden()
                .bg(c(0x0d121d))
                .children(primero.captura.clone().map(|i| {
                    gpui::img(i)
                        .object_fit(gpui::ObjectFit::Cover)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                }))
                .child(
                    div()
                        .absolute()
                        .top(px(12.))
                        .left(px(12.))
                        .flex()
                        .gap(px(8.))
                        .child(sello("Destacado", ORO))
                        .children(primero.probado.then(|| sello("Probado", VERDE_AGUA_TEXTO))),
                ),
        );
        let icono_destacado = |i: &web::Paquete, size: f32| {
            div()
                .flex_none()
                .size(px(size))
                .bg(c(0x0d121d))
                .border_1()
                .border_color(ca(0xffffff, 0.14))
                .children(i.icono.clone().map(|im| gpui::img(im).size_full()))
        };
        destacado = destacado.child(
            div()
                .flex_1()
                .min_w_0()
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(14.))
                        .child(icono_destacado(&primero, 52.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.))
                                .min_w_0()
                                .child(
                                    texto(19., FontWeight::EXTRA_BOLD, c(TINTA))
                                        .truncate()
                                        .child(primero.titulo.clone()),
                                )
                                .child(texto(13., FontWeight::SEMIBOLD, c(TENUE)).child(format!(
                                    "de {} · {} descargas",
                                    primero.autor,
                                    primero.descargas_texto()
                                ))),
                        ),
                )
                .child(
                    texto(14., FontWeight::NORMAL, c(0xc3cad6))
                        .line_height(px(21.))
                        .line_clamp(3)
                        .child(primero.descripcion.clone()),
                )
                .child(div().flex_1())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(self.fantastic_boton_instalar(
                            "mods-destacado".into(),
                            &primero.slug,
                            &ya,
                            cx,
                        ))
                        .child(
                            boton("mods-destacado-ver", NOCHE, Tam::Chico)
                                .child("Ver en Modrinth")
                                .on_click(abrir(primero.enlace(clase))),
                        ),
                ),
        );
        destacado = destacado.child(esquinas_encima());

        // Los siguientes, en tarjetas de tres en tres.
        let mut filas = div().flex_shrink_0().flex().flex_col().gap(px(16.));
        for (n, fila) in lista[1..].chunks(3).enumerate() {
            let mut f = div().flex().gap(px(16.));
            for (j, p) in fila.iter().enumerate() {
                let i = 1 + n * 3 + j;
                f = f.child(
                    marco()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .child(
                            div()
                                .relative()
                                .h(px(112.))
                                .overflow_hidden()
                                .bg(c(0x0d121d))
                                .children(p.captura.clone().map(|im| {
                                    gpui::img(im)
                                        .object_fit(gpui::ObjectFit::Cover)
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .size_full()
                                }))
                                .children(p.probado.then(|| {
                                    div()
                                        .absolute()
                                        .top(px(10.))
                                        .left(px(10.))
                                        .child(sello("Probado", VERDE_AGUA_TEXTO))
                                })),
                        )
                        .child(
                            div()
                                .px(px(16.))
                                .pt(px(14.))
                                .pb(px(12.))
                                .flex()
                                .flex_col()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(10.))
                                        .child(icono_destacado(p, 36.))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.))
                                                .min_w_0()
                                                .child(
                                                    texto(15., FontWeight::EXTRA_BOLD, c(TINTA))
                                                        .truncate()
                                                        .child(p.titulo.clone()),
                                                )
                                                .child(
                                                    texto(12., FontWeight::SEMIBOLD, c(TENUE))
                                                        .truncate()
                                                        .child(format!(
                                                            "de {} · {}",
                                                            p.autor,
                                                            p.descargas_texto()
                                                        )),
                                                ),
                                        ),
                                )
                                .child(div().flex().child(self.fantastic_boton_instalar(
                                    format!("mods-{i}"),
                                    &p.slug,
                                    &ya,
                                    cx,
                                ))),
                        )
                        .child(esquinas_encima()),
                );
            }
            filas = filas.child(f);
        }
        let pagina = pagina.child(destacado).child(filas);
        if clase != "shader" {
            return pagina;
        }
        // SEUS no está en Modrinth y su licencia no deja que el launcher lo reparta: se baja de
        // la web de Sonic Ether y se deja en la carpeta de shaders, donde el juego lo encuentra.
        let carpeta = self.fantastic_carpeta_juego().join("shaderpacks");
        pagina.child(
            marco()
                .flex_shrink_0()
                .p(px(22.))
                .flex()
                .items_center()
                .gap(px(18.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .child(
                                    texto(16., FontWeight::EXTRA_BOLD, c(TINTA))
                                        .child("SEUS Renewed y SEUS PTGI"),
                                )
                                .child(sello("Probado", VERDE_AGUA_TEXTO)),
                        )
                        .child(
                            texto(13., FontWeight::NORMAL, c(0xc3cad6))
                                .line_height(px(19.))
                                .child(
                                    "De Sonic Ether, fuera de Modrinth: su licencia no deja que el \
                                     launcher lo reparta. Bájalo de su web y deja el .zip en la \
                                     carpeta de shaders; el juego lo encuentra solo.",
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(10.))
                        .child(
                            boton("mods-seus", NOCHE, Tam::Chico)
                                .child("Web de SEUS")
                                .on_click(abrir("https://www.sonicether.com/seus/".to_string())),
                        )
                        .child(
                            boton("mods-seus-carpeta", NOCHE, Tam::Chico)
                                .child("Carpeta de shaders")
                                .on_click(move |_, _, cx| {
                                    let _ = std::fs::create_dir_all(&carpeta);
                                    cx.open_with_system(&carpeta);
                                }),
                        ),
                )
                .child(esquinas_encima()),
        )
    }
}

/// El archivo de ajustes gráficos del juego, junto a `options.txt` (`graphics::FILE` del juego).
const GRAFICOS: &str = "horizon-graphics.txt";

/// Deja `archivo` (en `shaderpacks/`) como el shader elegido del juego: la línea
/// `pickedShaderPack:<archivo>` de `horizon-graphics.txt`, la que escribe Opciones > Ajustes de
/// vídeo > Shaders. El resto del archivo queda como estaba.
pub(crate) fn activar_shader(home: &std::path::Path, archivo: &str) -> Result<(), String> {
    let ruta = home.join(GRAFICOS);
    let antes = std::fs::read_to_string(&ruta).unwrap_or_default();
    let mut lineas: Vec<String> = antes
        .lines()
        .filter(|l| {
            l.split_once(':')
                .is_none_or(|(k, _)| k.trim() != "pickedShaderPack")
        })
        .map(str::to_owned)
        .collect();
    lineas.push(format!("pickedShaderPack:{archivo}"));
    let temporal = home.join(format!(".{GRAFICOS}.nuevo"));
    std::fs::write(&temporal, lineas.join("\n") + "\n")
        .and_then(|()| std::fs::rename(&temporal, &ruta))
        .map_err(|e| format!("No se pudo elegir el shader: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activar_un_shader_cambia_solo_su_linea() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join(GRAFICOS);
        // Sin archivo: lo crea con la línea.
        activar_shader(dir.path(), "BSL_v10.zip").unwrap();
        assert_eq!(
            std::fs::read_to_string(&ruta).unwrap(),
            "pickedShaderPack:BSL_v10.zip\n"
        );
        // Con otros ajustes: los deja y cambia el elegido.
        std::fs::write(
            &ruta,
            "preset:custom\npickedShaderPack:BSL_v10.zip\nhdr:off\n",
        )
        .unwrap();
        activar_shader(dir.path(), "ComplementaryReimagined_r5.10.zip").unwrap();
        assert_eq!(
            std::fs::read_to_string(&ruta).unwrap(),
            "preset:custom\nhdr:off\npickedShaderPack:ComplementaryReimagined_r5.10.zip\n"
        );
    }
}

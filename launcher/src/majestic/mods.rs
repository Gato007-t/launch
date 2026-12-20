//! Mods y shaders: los mods de Majestic de la instalación (`mods_majestic`) y lo más descargado de
//! Modrinth con sus imágenes de verdad. «Instalar» usa el instalador del launcher
//! (`browser::installed::install`): la versión que el juego lee (para los shaders, una de Iris u
//! OptiFine), su suma comprobada y apuntada en `mod-browser.json`, en la carpeta de la instalación
//! (`shaderpacks` o `resourcepacks`). Los paquetes de datos van dentro de un mundo, así que esos
//! se abren en Modrinth.
use super::*;
use horizon_launcher::browser::{installed, modrinth::Modrinth, Source};

/// Las pestañas: la primera, los mods de Majestic; las demás, los tipos de Modrinth de [`TIPOS`].
pub(crate) const PESTANAS: [&str; 4] = [
    "Mods de Majestic",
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
    pub(super) fn majestic_carpeta_juego(&self) -> std::path::PathBuf {
        self.selected_instance()
            .map(|i| i.home.clone())
            .unwrap_or_else(backend::game_home)
    }

    fn majestic_instalar(&mut self, slug: String, cx: &mut Context<Self>) {
        let Some(m) = self.majestic.mods_tipo.checked_sub(1) else {
            return;
        };
        let Some(carpeta) = TIPOS[m].2 else {
            return;
        };
        if self.majestic.instalando.is_some() {
            return;
        }
        let home = self.majestic_carpeta_juego();
        let shader = carpeta == "shaderpacks";
        let donde = if shader {
            "Ya está activado: se ve al entrar en un mundo. Para cambiarlo o quitarlo: Opciones → \
             Ajustes de vídeo → Shaders."
        } else {
            "Actívalo en el juego: Opciones → Paquetes de recursos."
        };
        self.majestic.instalando = Some(slug.clone());
        self.majestic.aviso_mods = None;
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
                this.majestic.instalando = None;
                match r {
                    Ok(nombre) => {
                        this.majestic.instalados.insert(slug.clone());
                        this.majestic.aviso_mods =
                            Some(Ok(format!("Instalado: {nombre}. {donde}")));
                    }
                    Err(e) => {
                        this.majestic.aviso_mods = Some(Err(format!("No se pudo instalar: {e}")))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn majestic_boton_instalar(
        &self,
        id: String,
        slug: &str,
        ya: &std::collections::HashSet<String>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let tipo = self.majestic.mods_tipo.saturating_sub(1);
        if TIPOS[tipo].2.is_none() {
            let url = format!("https://modrinth.com/datapack/{slug}");
            return boton(SharedString::from(id), Tono::Secundario, Tam::Chico)
                .child("Ver en Modrinth")
                .on_click(abrir(url));
        }
        if self.majestic.instalados.contains(slug) || ya.contains(slug) {
            return boton(SharedString::from(id), Tono::Estado, Tam::Chico)
                .child(icono("check", 15., c(Tono::Estado.letra())))
                .child("Instalado");
        }
        if self.majestic.instalando.as_deref() == Some(slug) {
            return apagado(
                boton(SharedString::from(id), Tono::Principal, Tam::Chico).child("Instalando…"),
            );
        }
        let slug = slug.to_string();
        let b = boton(SharedString::from(id), Tono::Principal, Tam::Chico).child("Instalar");
        if self.majestic.instalando.is_some() {
            return apagado(b);
        }
        b.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.majestic_instalar(slug.clone(), cx);
            cx.notify();
        }))
    }

    pub(super) fn majestic_mods(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let pestana_elegida = self.majestic.mods_tipo;
        let tipo = pestana_elegida.saturating_sub(1);
        let (clase, _, _, todos) = TIPOS[tipo];
        let derecha = (pestana_elegida > 0).then(|| {
            div().child(
                boton("mods-explorar", Tono::Secundario, Tam::Chico)
                    .child(icono("buscar", 15., c(Tono::Secundario.letra())))
                    .child("Explorar en Modrinth")
                    .on_click(abrir(todos.to_string())),
            )
        });
        let cabecera = Self::majestic_cabecera(
            "Mods y shaders",
            if pestana_elegida == 0 {
                "Los mods de esta instalación y el catálogo de la comunidad, que se actualiza solo."
                    .into()
            } else if clase == "shader" {
                "Primero los probados en Majestic Edition; después, lo más descargado de Modrinth."
                    .into()
            } else {
                "Desde Modrinth: lo más descargado de cada tipo.".into()
            },
            derecha,
        );
        let mut carril = pestanas();
        for (i, nombre) in PESTANAS.iter().enumerate() {
            carril = carril.child(
                pestana(
                    ElementId::named_usize("mods-tipo", i),
                    nombre,
                    None,
                    i == pestana_elegida,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.mods_tipo = i;
                    cx.notify();
                })),
            );
        }
        let mut pagina = cuerpo("pantalla-mods")
            .child(cabecera)
            .child(div().flex_shrink_0().flex().child(carril));
        if pestana_elegida == 0 {
            return pagina.child(self.majestic_mods_majestic(cx));
        }
        let pedido = &self.majestic.mods[tipo];
        let lista = pedido.dato.clone();
        let error = pedido.error.clone();
        // Lo que el instalador ya puso en esta instalación (por su slug de Modrinth).
        let ya: std::collections::HashSet<String> =
            installed::Installed::load(&self.majestic_carpeta_juego())
                .map(|i| i.entries)
                .unwrap_or_default()
                .into_iter()
                .filter(|e| e.source == horizon_launcher::browser::SourceId::Modrinth)
                .map(|e| e.slug)
                .collect();
        if let Some(aviso) = self.majestic.aviso_mods.clone() {
            let (color, texto_aviso) = match aviso {
                Ok(t) => (VERDE_TEXTO, t),
                Err(t) => (ROJO, t),
            };
            pagina = pagina.child(texto(13.5, FontWeight::BOLD, c(color)).child(texto_aviso));
        }
        let Some(lista) = lista.filter(|l| !l.is_empty()) else {
            return pagina.child(tarjeta().p(px(28.)).child(
                texto(14.5, FontWeight::NORMAL, c(SUAVE)).child(match error {
                    Some(e) => format!("No se pudo hablar con Modrinth: {e}"),
                    None => "Cargando lo más descargado de Modrinth…".into(),
                }),
            ));
        };

        // El destacado: el más descargado.
        let primero = lista[0].clone();
        let mut destacado = tarjeta()
            .flex_shrink_0()
            .flex()
            .h(px(220.))
            .overflow_hidden();
        destacado = destacado.child(
            div()
                .relative()
                .w(relative(0.52))
                .h_full()
                .flex_none()
                .overflow_hidden()
                .bg(c(PANEL))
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
                        .child(sello_encima("Destacado", LILA))
                        .children(
                            primero
                                .probado
                                .then(|| sello_encima("Probado", VERDE_TEXTO)),
                        ),
                ),
        );
        let icono_destacado = |i: &web::Paquete, size: f32| {
            div()
                .flex_none()
                .size(px(size))
                .rounded(px(size * 0.26))
                .overflow_hidden()
                .bg(degradado_suave(0.3))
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
                    texto(14., FontWeight::NORMAL, c(SUAVE))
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
                        .child(self.majestic_boton_instalar(
                            "mods-destacado".into(),
                            &primero.slug,
                            &ya,
                            cx,
                        ))
                        .child(
                            boton("mods-destacado-ver", Tono::Secundario, Tam::Chico)
                                .child("Ver en Modrinth")
                                .on_click(abrir(primero.enlace(clase))),
                        ),
                ),
        );

        // Los siguientes, en tarjetas de tres en tres.
        let mut filas = div().flex_shrink_0().flex().flex_col().gap(px(16.));
        for (n, fila) in lista[1..].chunks(3).enumerate() {
            let mut f = div().flex().gap(px(16.));
            for (j, p) in fila.iter().enumerate() {
                let i = 1 + n * 3 + j;
                f = f.child(
                    tarjeta()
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
                                .bg(c(PANEL))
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
                                        .child(sello_encima("Probado", VERDE_TEXTO))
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
                                .child(div().flex().child(self.majestic_boton_instalar(
                                    format!("mods-{i}"),
                                    &p.slug,
                                    &ya,
                                    cx,
                                ))),
                        ),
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
        let carpeta = self.majestic_carpeta_juego().join("shaderpacks");
        pagina.child(
            tarjeta()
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
                                .child(sello("Probado", VERDE_TEXTO)),
                        )
                        .child(
                            texto(13., FontWeight::NORMAL, c(SUAVE))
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
                            boton("mods-seus", Tono::Secundario, Tam::Chico)
                                .child("Web de SEUS")
                                .on_click(abrir("https://www.sonicether.com/seus/".to_string())),
                        )
                        .child(
                            boton("mods-seus-carpeta", Tono::Secundario, Tam::Chico)
                                .child("Carpeta de shaders")
                                .on_click(move |_, _, cx| {
                                    let _ = std::fs::create_dir_all(&carpeta);
                                    cx.open_with_system(&carpeta);
                                }),
                        ),
                ),
        )
    }
}

/// El archivo de ajustes gráficos del juego, junto a `options.txt` (`graphics::FILE` del juego).
const GRAFICOS: &str = "majestic-graphics.txt";

/// Deja `archivo` (en `shaderpacks/`) como el shader elegido del juego: la línea
/// `pickedShaderPack:<archivo>` de `majestic-graphics.txt`, la que escribe Opciones > Ajustes de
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

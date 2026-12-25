//! La página «Mods y shaders» de la instancia elegida. En una de Java (Forge, Fabric, NeoForge,
//! Quilt), todo lo de Modrinth y CurseForge que funciona en su versión (`explorar`); en una de
//! Majestic, los mods de Majestic (`comunidad`) y los shaders y paquetes de recursos. A un lado, lo
//! que ya tiene instalado (`mods_instalados`, y `mods_majestic` para los `.hmod`).
use super::*;
use horizon_launcher::browser::Kind;
use horizon_launcher::packs;
use std::path::Path;

/// Lo que se busca y se instala en la página, una pestaña cada uno.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tipo {
    Mods,
    Shaders,
    Recursos,
}

impl Tipo {
    pub const TODOS: [Tipo; 3] = [Tipo::Mods, Tipo::Shaders, Tipo::Recursos];

    fn nombre(self) -> &'static str {
        match self {
            Tipo::Mods => "Mods",
            Tipo::Shaders => "Shaders",
            Tipo::Recursos => "Paquetes de recursos",
        }
    }

    pub fn clase(self) -> Kind {
        match self {
            Tipo::Mods => Kind::Mod,
            Tipo::Shaders => Kind::Shader,
            Tipo::Recursos => Kind::ResourcePack,
        }
    }

    /// La carpeta de la instancia donde va.
    pub fn carpeta(self, majestic: bool) -> &'static str {
        match self {
            Tipo::Mods if majestic => horizon_launcher::browser::java::MODS_DIR,
            Tipo::Mods => "mods",
            Tipo::Shaders => "shaderpacks",
            Tipo::Recursos => "resourcepacks",
        }
    }
}

/// Las pestañas de una instancia: el Minecraft de siempre no carga mods ni shaders.
fn tipos(java_sin_cargador: bool) -> &'static [Tipo] {
    if java_sin_cargador {
        &Tipo::TODOS[2..]
    } else {
        &Tipo::TODOS
    }
}

impl Launcher {
    pub(super) fn majestic_carpeta_juego(&self) -> std::path::PathBuf {
        self.selected_instance()
            .map(|i| i.home.clone())
            .unwrap_or_else(backend::game_home)
    }

    /// Si la instancia elegida es de Majestic (y no de Java).
    pub(super) fn majestic_elegida(&self) -> bool {
        self.selected_instance().is_none_or(|i| i.java.is_none())
    }

    fn majestic_tipos(&self) -> &'static [Tipo] {
        tipos(
            self.selected_instance()
                .and_then(|i| i.java.as_ref())
                .is_some_and(|j| j.loader.is_none()),
        )
    }

    /// La pestaña abierta, de las que tiene la instancia.
    pub(super) fn majestic_tipo(&self) -> Tipo {
        let pedida = Tipo::TODOS[self.majestic.mods_tipo.min(Tipo::TODOS.len() - 1)];
        let hay = self.majestic_tipos();
        if hay.contains(&pedida) {
            pedida
        } else {
            hay[0]
        }
    }

    pub(super) fn majestic_mods(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let tipo = self.majestic_tipo();
        let hay = self.majestic_tipos();
        let instalados = self.majestic.explorar.instalados;
        let mut carril = pestanas();
        for (i, t) in Tipo::TODOS.into_iter().enumerate() {
            if !hay.contains(&t) {
                continue;
            }
            carril = carril.child(
                pestana(
                    ElementId::named_usize("mods-tipo", i),
                    t.nombre(),
                    None,
                    t == tipo,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.mods_tipo = i;
                    this.majestic.explorar.cambiar_de_tipo();
                    cx.notify();
                })),
            );
        }
        let cuantos = self
            .instalados_cuantos(tipo, cx)
            .filter(|n| *n > 0)
            .map(|n| n.to_string());
        let mut vista = pestanas();
        for (i, (nombre, cuenta)) in [("Explorar", None), ("Instalados", cuantos)]
            .into_iter()
            .enumerate()
        {
            vista = vista.child(
                pestana(
                    ElementId::named_usize("mods-vista", i),
                    nombre,
                    cuenta,
                    (i == 1) == instalados,
                )
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.majestic.explorar.instalados = i == 1;
                    cx.notify();
                })),
            );
        }
        let pagina = cuerpo("pantalla-mods")
            .child(Self::majestic_cabecera(
                "Mods y shaders",
                String::new(),
                Some(self.majestic_mods_instancia(cx)),
            ))
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.))
                    .child(carril)
                    .child(vista),
            );
        let majestic = self.majestic_elegida();
        pagina.child(match (majestic && tipo == Tipo::Mods, instalados) {
            (true, false) => self.majestic_comunidad(cx),
            (true, true) => self.majestic_mods_majestic(cx),
            (false, false) => self.majestic_explorar(cx),
            (false, true) => self.majestic_instalados(tipo, cx),
        })
    }

    /// La instancia de la que se ven los mods; al pulsarla se cambia a otra.
    fn majestic_mods_instancia(&mut self, cx: &mut Context<Self>) -> Div {
        let elegida = self.selected_instance().map(|i| i.id.clone());
        let nombre = |inst: &crate::instances::Instance, corta: String| {
            // «Majestic 26.4.1», y no «Majestic · Majestic 26.4.1».
            if corta.starts_with(inst.name.trim()) {
                corta
            } else {
                format!("{} · {corta}", inst.name)
            }
        };
        let actual = self
            .selected_instance()
            .cloned()
            .map(|i| nombre(&i, self.majestic_edicion().corta()))
            .unwrap_or_else(|| "Majestic".into());
        let tag = self.selected().cloned();
        let opciones = self
            .instances
            .list
            .iter()
            .map(|i| {
                let corta = edicion::Edicion::de(i, i.version.as_deref().or(tag.as_deref())).corta();
                (nombre(i, corta), Some(&i.id) == elegida.as_ref())
            })
            .collect();
        self.explorar_menu(
            "mods-instancia",
            actual,
            opciones,
            true,
            |this, i| {
                if let Some(inst) = this.instances.list.get(i).cloned() {
                    this.select_instance(&inst);
                }
            },
            cx,
        )
    }
}

/// Deja `archivo` (en `shaderpacks/`) como el shader puesto en el juego de `home`.
pub(crate) fn activar_shader(home: &Path, archivo: &str) -> Result<(), String> {
    let pack = packs::find(home, packs::Kind::Shader, archivo)?;
    packs::set_enabled(home, &pack, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activar_un_shader_lo_deja_puesto_en_el_juego() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        // El archivo que lee el juego.
        let ruta = home.join("horizon-graphics.txt");
        for nombre in ["BSL_v10.zip", "ComplementaryReimagined_r5.10.zip"] {
            std::fs::create_dir_all(home.join("shaderpacks")).unwrap();
            let archivo = std::fs::File::create(home.join("shaderpacks").join(nombre)).unwrap();
            let mut zip = zip::ZipWriter::new(archivo);
            zip.start_file(
                "shaders/final.fsh",
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
            zip.finish().unwrap();
        }
        activar_shader(home, "BSL_v10.zip").unwrap();
        assert_eq!(
            std::fs::read_to_string(&ruta).unwrap().trim(),
            "pickedShaderPack:BSL_v10.zip"
        );
        // Con otros ajustes: los deja y cambia el elegido.
        std::fs::write(
            &ruta,
            "preset:custom\npickedShaderPack:BSL_v10.zip\nhdr:off\n",
        )
        .unwrap();
        activar_shader(home, "ComplementaryReimagined_r5.10.zip").unwrap();
        assert_eq!(
            std::fs::read_to_string(&ruta).unwrap(),
            "preset:custom\npickedShaderPack:ComplementaryReimagined_r5.10.zip\nhdr:off\n"
        );
        assert!(activar_shader(home, "otro.zip").is_err());
    }

    #[test]
    fn el_minecraft_de_siempre_solo_lleva_paquetes_de_recursos() {
        assert_eq!(tipos(true), [Tipo::Recursos]);
        assert_eq!(tipos(false), Tipo::TODOS);
    }
}

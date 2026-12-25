//! Qué juega una instancia, dicho igual en todas partes: «Majestic Edition 26.4.1», «Forge Edition
//! 1.20.1», «Java Edition 1.21.4»… El título de Inicio, las tarjetas de Instancias y Mods salen de
//! aquí.
use horizon_launcher::backend;
use horizon_launcher::instances::Instance;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Edicion {
    /// Quién la hace: «Majestic», «Forge», «Fabric»…; Minecraft sin mods, «Minecraft».
    pub quien: &'static str,
    /// La versión de Minecraft que juega.
    pub minecraft: String,
    /// La versión del cargador de mods, si lleva uno.
    pub cargador: Option<String>,
}

impl Edicion {
    /// La de `inst`; `tag`, la versión de Majestic con la que juega (la que le toca ahora).
    pub fn de(inst: &Instance, tag: Option<&str>) -> Edicion {
        match &inst.java {
            Some(j) => Edicion {
                quien: j.loader.as_ref().map_or("Minecraft", |l| l.kind.name()),
                minecraft: j.minecraft.clone(),
                cargador: j.loader.as_ref().map(|l| l.version.clone()),
            },
            None => Edicion::majestic(tag),
        }
    }

    pub fn majestic(tag: Option<&str>) -> Edicion {
        Edicion {
            quien: "Majestic",
            minecraft: tag.map_or_else(
                || horizon_platform::version::VANILLA_VERSION.into(),
                minecraft_de,
            ),
            cargador: None,
        }
    }

    /// El título en grande de Inicio, sin la versión.
    pub fn titulo(&self) -> String {
        match self.quien {
            "Minecraft" => "Java Edition".into(),
            quien => format!("{quien} Edition"),
        }
    }

    /// «Majestic 26.4.1», «Forge 1.20.1», «Minecraft 1.21.4».
    pub fn corta(&self) -> String {
        format!("{} {}", self.quien, self.minecraft)
    }

    /// Con la versión del cargador: «Minecraft 1.20.1 · Forge 47.4.0».
    pub fn larga(&self) -> String {
        match &self.cargador {
            Some(v) => format!("Minecraft {} · {} {v}", self.minecraft, self.quien),
            None => self.corta(),
        }
    }
}

/// La versión de Minecraft que juega la versión `tag` de Majestic. Se lee una vez: no cambia.
pub(crate) fn minecraft_de(tag: &str) -> String {
    static LEIDAS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
    let mut leidas = LEIDAS.lock().unwrap_or_else(|e| e.into_inner());
    let leidas = leidas.get_or_insert_with(HashMap::new);
    if let Some(v) = leidas.get(tag) {
        return v.clone();
    }
    let version = backend::game_version(tag);
    // Una que aún no se ha descargado se vuelve a mirar: entonces lo dice ella.
    if backend::version_dir(tag).is_dir() {
        leidas.insert(tag.to_string(), version.clone());
    }
    version
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_instancia_dice_lo_que_juega() {
        let forge = Edicion {
            quien: "Forge",
            minecraft: "1.20.1".into(),
            cargador: Some("47.4.0".into()),
        };
        assert_eq!(forge.titulo(), "Forge Edition");
        assert_eq!(forge.corta(), "Forge 1.20.1");
        assert_eq!(forge.larga(), "Minecraft 1.20.1 · Forge 47.4.0");
        let vanilla = Edicion {
            quien: "Minecraft",
            minecraft: "1.21.4".into(),
            cargador: None,
        };
        assert_eq!(vanilla.titulo(), "Java Edition");
        assert_eq!(vanilla.larga(), "Minecraft 1.21.4");
        let majestic = Edicion::majestic(None);
        assert_eq!(majestic.titulo(), "Majestic Edition");
        assert_eq!(
            majestic.corta(),
            format!("Majestic {}", horizon_platform::version::VANILLA_VERSION)
        );
    }
}

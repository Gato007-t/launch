//! Lo que Majestic Launcher trae dentro: el logo, las escenas del fondo (`tema`), los iconos
//! de línea y sus letras (Chakra Petch y Outfit, con licencia SIL OFL 1.1:
//! `assets/majestic/fuentes/OFL-*.txt`).
//! `blocks::Assets` sirve las rutas que empiezan por `majestic/`.

/// Rutas y bytes de cada archivo.
pub static ARCHIVOS: &[(&str, &[u8])] = &[
    (
        "majestic/img/fondo-portal.webp",
        include_bytes!("../../assets/majestic/img/fondo-portal.webp"),
    ),
    (
        "majestic/img/fondo-pelea.webp",
        include_bytes!("../../assets/majestic/img/fondo-pelea.webp"),
    ),
    (
        "majestic/img/fondo-emblema.webp",
        include_bytes!("../../assets/majestic/img/fondo-emblema.webp"),
    ),
    (
        "majestic/img/fondo-salon.webp",
        include_bytes!("../../assets/majestic/img/fondo-salon.webp"),
    ),
    (
        "majestic/img/fondo-cristales.webp",
        include_bytes!("../../assets/majestic/img/fondo-cristales.webp"),
    ),
    (
        "majestic/img/mini-portal.webp",
        include_bytes!("../../assets/majestic/img/mini-portal.webp"),
    ),
    (
        "majestic/img/mini-pelea.webp",
        include_bytes!("../../assets/majestic/img/mini-pelea.webp"),
    ),
    (
        "majestic/img/mini-emblema.webp",
        include_bytes!("../../assets/majestic/img/mini-emblema.webp"),
    ),
    (
        "majestic/img/mini-salon.webp",
        include_bytes!("../../assets/majestic/img/mini-salon.webp"),
    ),
    (
        "majestic/img/mini-cristales.webp",
        include_bytes!("../../assets/majestic/img/mini-cristales.webp"),
    ),
    (
        "majestic/img/logo-m.png",
        include_bytes!("../../assets/majestic/img/logo-m.png"),
    ),
    (
        "majestic/img/marca-texto.png",
        include_bytes!("../../assets/majestic/img/marca-texto.png"),
    ),
    (
        "majestic/img/microsoft.png",
        include_bytes!("../../assets/majestic/img/microsoft.png"),
    ),
    (
        "majestic/iconos/abajo.svg",
        include_bytes!("../../assets/majestic/iconos/abajo.svg"),
    ),
    (
        "majestic/iconos/actualizar.svg",
        include_bytes!("../../assets/majestic/iconos/actualizar.svg"),
    ),
    (
        "majestic/iconos/barras.svg",
        include_bytes!("../../assets/majestic/iconos/barras.svg"),
    ),
    (
        "majestic/iconos/buscar.svg",
        include_bytes!("../../assets/majestic/iconos/buscar.svg"),
    ),
    (
        "majestic/iconos/calendario.svg",
        include_bytes!("../../assets/majestic/iconos/calendario.svg"),
    ),
    (
        "majestic/iconos/camiseta.svg",
        include_bytes!("../../assets/majestic/iconos/camiseta.svg"),
    ),
    (
        "majestic/iconos/campana.svg",
        include_bytes!("../../assets/majestic/iconos/campana.svg"),
    ),
    (
        "majestic/iconos/carpeta-abierta.svg",
        include_bytes!("../../assets/majestic/iconos/carpeta-abierta.svg"),
    ),
    (
        "majestic/iconos/carpeta.svg",
        include_bytes!("../../assets/majestic/iconos/carpeta.svg"),
    ),
    (
        "majestic/iconos/casa.svg",
        include_bytes!("../../assets/majestic/iconos/casa.svg"),
    ),
    (
        "majestic/iconos/cerrar.svg",
        include_bytes!("../../assets/majestic/iconos/cerrar.svg"),
    ),
    (
        "majestic/iconos/chat.svg",
        include_bytes!("../../assets/majestic/iconos/chat.svg"),
    ),
    (
        "majestic/iconos/check.svg",
        include_bytes!("../../assets/majestic/iconos/check.svg"),
    ),
    (
        "majestic/iconos/chevron.svg",
        include_bytes!("../../assets/majestic/iconos/chevron.svg"),
    ),
    (
        "majestic/iconos/circulo.svg",
        include_bytes!("../../assets/majestic/iconos/circulo.svg"),
    ),
    (
        "majestic/iconos/copiar.svg",
        include_bytes!("../../assets/majestic/iconos/copiar.svg"),
    ),
    (
        "majestic/iconos/cuadrado.svg",
        include_bytes!("../../assets/majestic/iconos/cuadrado.svg"),
    ),
    (
        "majestic/iconos/cubo.svg",
        include_bytes!("../../assets/majestic/iconos/cubo.svg"),
    ),
    (
        "majestic/iconos/descargar.svg",
        include_bytes!("../../assets/majestic/iconos/descargar.svg"),
    ),
    (
        "majestic/iconos/engranaje.svg",
        include_bytes!("../../assets/majestic/iconos/engranaje.svg"),
    ),
    (
        "majestic/iconos/enlace.svg",
        include_bytes!("../../assets/majestic/iconos/enlace.svg"),
    ),
    (
        "majestic/iconos/estrella.svg",
        include_bytes!("../../assets/majestic/iconos/estrella.svg"),
    ),
    (
        "majestic/iconos/externo.svg",
        include_bytes!("../../assets/majestic/iconos/externo.svg"),
    ),
    (
        "majestic/iconos/filtro.svg",
        include_bytes!("../../assets/majestic/iconos/filtro.svg"),
    ),
    (
        "majestic/iconos/flecha.svg",
        include_bytes!("../../assets/majestic/iconos/flecha.svg"),
    ),
    (
        "majestic/iconos/girar.svg",
        include_bytes!("../../assets/majestic/iconos/girar.svg"),
    ),
    (
        "majestic/iconos/globo.svg",
        include_bytes!("../../assets/majestic/iconos/globo.svg"),
    ),
    (
        "majestic/iconos/info.svg",
        include_bytes!("../../assets/majestic/iconos/info.svg"),
    ),
    (
        "majestic/iconos/jugar.svg",
        include_bytes!("../../assets/majestic/iconos/jugar.svg"),
    ),
    (
        "majestic/iconos/mas.svg",
        include_bytes!("../../assets/majestic/iconos/mas.svg"),
    ),
    (
        "majestic/iconos/maximizar.svg",
        include_bytes!("../../assets/majestic/iconos/maximizar.svg"),
    ),
    (
        "majestic/iconos/microsoft.svg",
        include_bytes!("../../assets/majestic/iconos/microsoft.svg"),
    ),
    (
        "majestic/iconos/mira.svg",
        include_bytes!("../../assets/majestic/iconos/mira.svg"),
    ),
    (
        "majestic/iconos/minimizar.svg",
        include_bytes!("../../assets/majestic/iconos/minimizar.svg"),
    ),
    (
        "majestic/iconos/ojo.svg",
        include_bytes!("../../assets/majestic/iconos/ojo.svg"),
    ),
    (
        "majestic/iconos/papelera.svg",
        include_bytes!("../../assets/majestic/iconos/papelera.svg"),
    ),
    (
        "majestic/iconos/paquete.svg",
        include_bytes!("../../assets/majestic/iconos/paquete.svg"),
    ),
    (
        "majestic/iconos/pausa.svg",
        include_bytes!("../../assets/majestic/iconos/pausa.svg"),
    ),
    (
        "majestic/iconos/pieza.svg",
        include_bytes!("../../assets/majestic/iconos/pieza.svg"),
    ),
    (
        "majestic/iconos/rayo.svg",
        include_bytes!("../../assets/majestic/iconos/rayo.svg"),
    ),
    (
        "majestic/iconos/recargar.svg",
        include_bytes!("../../assets/majestic/iconos/recargar.svg"),
    ),
    (
        "majestic/iconos/reloj.svg",
        include_bytes!("../../assets/majestic/iconos/reloj.svg"),
    ),
    (
        "majestic/iconos/sin-red.svg",
        include_bytes!("../../assets/majestic/iconos/sin-red.svg"),
    ),
    (
        "majestic/iconos/subir.svg",
        include_bytes!("../../assets/majestic/iconos/subir.svg"),
    ),
    (
        "majestic/iconos/terminal.svg",
        include_bytes!("../../assets/majestic/iconos/terminal.svg"),
    ),
    (
        "majestic/iconos/usuario.svg",
        include_bytes!("../../assets/majestic/iconos/usuario.svg"),
    ),
];

/// Las letras, para `cx.text_system().add_fonts`.
pub static FUENTES: &[&[u8]] = &[
    include_bytes!("../../assets/majestic/fuentes/chakra-500.ttf"),
    include_bytes!("../../assets/majestic/fuentes/chakra-600.ttf"),
    include_bytes!("../../assets/majestic/fuentes/chakra-700.ttf"),
    include_bytes!("../../assets/majestic/fuentes/outfit-400.ttf"),
    include_bytes!("../../assets/majestic/fuentes/outfit-500.ttf"),
    include_bytes!("../../assets/majestic/fuentes/outfit-600.ttf"),
    include_bytes!("../../assets/majestic/fuentes/outfit-700.ttf"),
    include_bytes!("../../assets/majestic/fuentes/outfit-800.ttf"),
];

pub fn cargar(ruta: &str) -> Option<&'static [u8]> {
    ARCHIVOS
        .iter()
        .find(|(r, _)| *r == ruta)
        .map(|(_, bytes)| *bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada icono y cada imagen que nombra una pantalla tiene que venir dentro del launcher: si no,
    /// GPUI dibuja un hueco sin decir nada.
    #[test]
    fn cada_icono_que_se_usa_esta_dentro() {
        let carpeta = concat!(env!("CARGO_MANIFEST_DIR"), "/src/majestic");
        for entrada in std::fs::read_dir(carpeta).unwrap() {
            let ruta = entrada.unwrap().path();
            let codigo = std::fs::read_to_string(&ruta).unwrap();
            for (llamada, carpeta, ext) in [
                ("icono(\"", "iconos", ".svg"),
                ("hueco_icono(\"", "iconos", ".svg"),
                ("imagen(\"", "img", ""),
            ] {
                for trozo in codigo.split(llamada).skip(1) {
                    let nombre = trozo.split('"').next().unwrap();
                    let archivo = format!("majestic/{carpeta}/{nombre}{ext}");
                    assert!(
                        cargar(&archivo).is_some(),
                        "{} pide {archivo}, que no está en ARCHIVOS",
                        ruta.display()
                    );
                }
            }
        }
    }
}

# La marca de Majestic

El logo es una **M** en degradado violeta → índigo sobre negro, con **MAJESTIC** en blanco debajo. Los colores se
midieron del logo original con PIL (19 dic 2026):

| Nombre | Color | Dónde |
|---|---|---|
| Violeta | `#AE2AFB` | el lado izquierdo de la M |
| Violeta vivo | `#9109FA` | el centro |
| Índigo | `#6202D5` | el lado derecho |
| Índigo hondo | `#5201B4` | la V de dentro |
| Negro | `#000000` | el fondo |
| Blanco | `#FEFEFE` | el texto |

## Archivos

| Archivo | Qué |
|---|---|
| `majestic-m.png` | la M sola, fondo transparente (256 px de ancho) |
| `majestic-logo.png` | la M con MAJESTIC debajo, fondo transparente (880 px de ancho) |
| `../../../launcher/assets/majestic/img/` | lo mismo dentro del launcher, más el fondo (`fondo.webp`) y el resplandor |
| `../../../packaging/icons/` | el icono de la app: `majestic.ico` (Windows, 16–256), `majestic.icns` (macOS) y `hicolor/` (Linux) |
| `../../../crates/majestic-theme/icons/majestic-64.png` | el icono de la ventana del juego |
| `../../../crates/majestic-client/assets/majestic/textures/gui/mark.png` | la M de 8×8 del juego (junto al nombre) |

Los iconos salen de `majestic-m.png` (la M centrada en un cuadrado transparente). `cargo run -p xtask -- icons` era
del proyecto original (dibujaba su H desde SVG) y ya no se usa.

## Letras del launcher

Chakra Petch (títulos) y Outfit (texto), las dos con licencia SIL OFL 1.1: `launcher/assets/majestic/fuentes/`.

<p align="center">
  <img src="docs/media/readme/majestic-logo.png" alt="Majestic" width="360">
</p>

<p align="center">
  <b>Majestic Launcher y Majestic Edition: Minecraft 26.3 reescrito en Rust.</b><br>
  Tus mundos y los servidores de siempre, con un launcher propio.
</p>

<p align="center">
  <a href="https://github.com/Gato007-t/launch/releases/download/majestic-launcher/MajesticLauncher.exe"><b>Descargar Majestic Launcher para Windows</b></a><br>
  <sub>Necesitas tu propia copia de Minecraft: Java Edition.</sub>
</p>

<p align="center">
  <img src="launcher/docs/inicio.webp" alt="Majestic Launcher: la pantalla de inicio, con el logo violeta y el botón JUGAR" width="100%">
</p>

## Qué es

- **Majestic Launcher** (`launcher/`): inicia sesión con Microsoft, instala y actualiza el juego, instalaciones con
  sus propios mundos, shaders y paquetes de recursos de Modrinth, los mods del catálogo de la comunidad (se
  actualiza solo), skins y la consola del juego.
- **Majestic Edition** (`crates/`): el juego. Minecraft: Java Edition 26.3 en Rust: supervivencia, creativo y
  extremo en todas las dimensiones, multijugador con servidores vanilla y LAN, shaders, mods y servidor dedicado.
  Con lo nuestro encima: NVIDIA DLSS, DLSS Frame Generation (x2, x3, x4), los arreglos de shaders y el rótulo
  MAJESTIC EDITION. Se mantiene al día con Horizon (`tools/majestic/LEEME.md`).

Majestic no trae archivos de Minecraft: los prepara desde el juego que compraste.

## Descargas

| Qué | Enlace fijo (siempre la última) |
|---|---|
| El launcher (Windows x64) | `https://github.com/Gato007-t/launch/releases/download/majestic-launcher/MajesticLauncher.exe` |
| El juego (Windows x64) | `https://github.com/Gato007-t/launch/releases/download/nightly/horizon-windows-x64.zip` |

El launcher descarga el juego solo; el zip (Majestic Edition, con el nombre interno de Horizon para que los mods y el
launcher lo reconozcan) es para instalarlo a mano.

## Cómo se compila y se publica

Siempre con GitHub Actions, nunca a mano:

- `.github/workflows/launcher-windows.yml` compila el launcher; desde `main` publica la Release `majestic-launcher`.
- `.github/workflows/juego-windows.yml` compila el juego; desde `main` publica la Release `nightly`.

Lo que falta para la sesión de Microsoft (la app de Azure de Majestic) y lo demás pendiente está en
[`LEEME.md`](LEEME.md).

## Licencia

Majestic está basado en **[Horizon](https://github.com/horizon-rust/horizon)**, de Ludovic Marie y los colaboradores
de Horizon. Se publica bajo la [GNU LGPL, versión 3 o posterior](LICENSE); el código que Horizon fusionó antes de
pasar de MIT sigue disponible también bajo la [licencia MIT](LICENSES/MIT.txt). Las dependencias conservan sus
licencias: [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).

Majestic no es un producto oficial de Minecraft ni está aprobado por Mojang ni Microsoft ni asociado con ellos.
Minecraft es una marca de Mojang Synergies AB; su código y sus recursos son de Mojang y Microsoft según el
[EULA de Minecraft](https://www.minecraft.net/es-es/eula).

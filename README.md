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

<sub>[English](#in-english) · [Español](#qué-es)</sub>

## In English

**Majestic Launcher** is a free, open-source (LGPL-3.0-or-later) launcher for Windows, made by a small community team
for Spanish-speaking players. It starts **Majestic Edition**: Minecraft: Java Edition 26.3 rewritten in Rust, based on
the open-source [Horizon](https://github.com/horizon-rust/horizon) project.

**You need your own copy of Minecraft: Java Edition.** How the launcher handles accounts and game files:

- **Signing in is required to play.** Players sign in with their own Microsoft account (OAuth 2.0 device code flow,
  `XboxLive.signin offline_access`; no client secret). The password is only typed on Microsoft's own sign-in page,
  in the player's browser. The launcher starts the game, and downloads or prepares the game files, only for a
  signed-in account that owns Minecraft: Java Edition. There are no offline or "cracked" accounts, and offline names
  left by older launchers are ignored. This is tested in [`launcher/tests/owner_gate.rs`](launcher/tests/owner_gate.rs).
- **Minecraft services it uses** ([`launcher/src/account.rs`](launcher/src/account.rs)): Microsoft sign-in
  (`login.microsoftonline.com/consumers`), Xbox Live and XSTS for `rp://api.minecraftservices.com/`, the Minecraft
  token (`/launcher/login`, falling back to `/authentication/login_with_xbox`), `/entitlements/mcstore` for game
  ownership, `/minecraft/profile` for the player's name, UUID and skin, and the profile skins endpoint for the skins
  page. In game, the same services the official game uses, found through the services discovery document: the
  session server join for online-mode servers, player attributes and certificates for secure chat
  ([`crates/horizon-client-render/src/auth.rs`](crates/horizon-client-render/src/auth.rs)).
- **Servers** see the player's real account. The launcher does not bypass authentication, ownership or license
  checks on any server.
- **No Mojang files are distributed.** This repository and its Releases hold no game jars, assets or decompiled
  source (checked by `tools/check_public_tree.py`). The game's files are prepared on the player's PC from their own
  Minecraft installation, or downloaded from Mojang's servers after the player signs in with an account that owns
  the game.
- **Tokens** are kept in the operating system's credential store and are only sent to Microsoft, Xbox Live and
  Mojang. Horizon's own online services (official server, cosmetics, telemetry) are turned off in this build.
- **Developer builds:** contributors who compile the game from source themselves can test it in single-player without
  an account (`HORIZON_LAUNCHER_DEVELOPER_OFFLINE=1`, inherited from Horizon). It only works with an unsigned
  developer build installed from a local checkout, never with the builds we publish, and it refuses servers, LAN and
  every account feature ([`launcher/src/developer_offline.rs`](launcher/src/developer_offline.rs)).

NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT. Minecraft is a trademark of
Mojang Synergies AB.

Questions or problems: [open an issue](https://github.com/Gato007-t/launch/issues).

## Qué es

- **Majestic Launcher** (`launcher/`): inicia sesión con Microsoft, instala y actualiza el juego, instalaciones con
  sus propios mundos, shaders y paquetes de recursos de Modrinth, los mods del catálogo de la comunidad (se
  actualiza solo), skins y la consola del juego.
- **Majestic Edition** (`crates/`): el juego. Minecraft: Java Edition 26.3 en Rust: supervivencia, creativo y
  extremo en todas las dimensiones, multijugador con servidores vanilla y LAN, shaders, mods y servidor dedicado.
  Con lo nuestro encima: NVIDIA DLSS, DLSS Frame Generation (x2, x3, x4), los arreglos de shaders y el rótulo
  MAJESTIC EDITION. Se mantiene al día con Horizon (`tools/majestic/LEEME.md`).

Majestic no trae archivos de Minecraft: los prepara desde el juego que compraste. Para jugar hay que iniciar sesión
con una cuenta de Microsoft que tenga Minecraft: Java Edition; no hay cuentas sin comprar el juego.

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

Majestic no es un producto oficial de Minecraft ni está aprobado por Mojang ni Microsoft ni asociado con ellos
(NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT).
Minecraft es una marca de Mojang Synergies AB; su código y sus recursos son de Mojang y Microsoft según el
[EULA de Minecraft](https://www.minecraft.net/es-es/eula).

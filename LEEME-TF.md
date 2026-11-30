# TF Launcher — punto de partida

Este repositorio es el comienzo del **launcher propio de Tierras Fantásticas**. El código de partida es **Horizon**
(Minecraft: Java Edition 26.3 reescrito en Rust), copiado tal cual. Es un proyecto de fans: no es de Mojang ni de
Microsoft.

## De dónde sale

- El repositorio original, `horizon-rust/horizon`, desapareció de GitHub hacia el 22–23 de noviembre de 2026 y no se
  sabe por qué. Esta copia viene del fork público `Fnux8890/horizon`, commit
  `f14920533d8f9cb52153ebdeade23b6a30905a8a` (22 nov 2026, 10:39 UTC), el último commit que tiene ese fork. Es del
  mismo día que la nightly que publicaron (`nightly-2026-11-22-f1bb66f`), pero no es el commit `f1bb66f`, y no
  sabemos si el original tuvo commits después.
- Se copió solo el último estado, sin el historial, en un único commit.
- Lo único cambiado respecto al original es la carpeta **`.github/`, renombrada a `.github-horizon/`**. Así no se
  ejecuta ninguno de sus 30 workflows (algunos son nocturnos y gastarían los minutos de Actions), ni Dependabot, ni
  CODEOWNERS. Ahí siguen para consultarlos cuando hagamos nuestros propios workflows.

## Qué hay dentro

| Carpeta | Qué es |
|---|---|
| `launcher/` | **El launcher** (`horizon-launcher`): un proyecto Rust independiente, con su propio `Cargo.toml` y su propio workspace. Interfaz con GPUI (`gpui-fast`). Del resto del repo solo usa `crates/horizon-addresses` |
| `crates/` | El juego: cliente, servidor, `horizon-prepare` (prepara los recursos a partir del Minecraft del jugador), `horizon-ctl`, la API de mods… |
| `docs/` | La documentación del proyecto original (también en playhorizon.dev/docs) |
| `tools/`, `tests/`, `benchmarks/` | Las pruebas contra el juego vanilla (paridad), los bancos de pruebas y las herramientas |

Las instrucciones originales para desarrollar están en `AGENTS.md` (`CLAUDE.md` es un enlace a él) y en `CONTRIBUTING.md`.

## Licencia: lo que hay que cumplir

Horizon es **LGPL-3.0-or-later**. El código que se fusionó antes del cambio de licencia también sigue disponible con
MIT (`LICENSE`, `LICENSES/`, `THIRD_PARTY_NOTICES.md`). Para nuestro launcher eso significa:

- Se puede modificar, cambiarle el nombre y repartirlo.
- `LICENSE`, `LICENSES/` y `THIRD_PARTY_NOTICES.md` se quedan, y hay que decir que está basado en Horizon.
- A quien reciba el launcher modificado (los jugadores) hay que darle también el código fuente de esa versión, con la
  misma licencia.
- No puede llamarse «Minecraft» ni parecer oficial de Mojang o Microsoft.

## Lo que sabemos (30 nov 2026)

- Horizon solo entra a servidores **26.3** (vanilla o Horizon). No carga mods de Forge ni de Fabric.
- Horizon carga el paquete de recursos del servidor y entiende `custom_model_data` y los modelos de objetos: lo
  necesario para ItemsAdder o Nexo. Esto se vio dentro del programa compilado; todavía no se ha probado en el juego.
- El launcher original solo arranca con una cuenta de Microsoft que tenga Minecraft: Java Edition. Los recursos del
  juego los saca de la copia de Minecraft del propio jugador.
- El servidor actual (Mohist 1.20.1 con TF Client) echa a cualquier cliente sin mods. Medido con un cliente sin mods
  contra TF Client 1.3.204: «This server has mods that require Forge to be installed on the client», por 16 canales
  de TF Client. Para que entren jugadores de Horizon hace falta un servidor solo de plugins (Paper 26.3, con ViaVersion
  para las versiones anteriores).

## Siguiente paso

Compilar `launcher/` con GitHub Actions (un workflow nuestro, solo para el launcher) y empezar a convertirlo en el TF
Launcher: nombre, logo, colores y el servidor de Tierras Fantásticas ya puesto.

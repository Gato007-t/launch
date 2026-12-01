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

## Fantastic Launcher: la interfaz nueva (1 dic 2026)

El launcher abre con la interfaz de **Fantastic Launcher** (el diseño aprobado por el dueño, paleta «Oro real»), en
`launcher/src/fantastic/`. Se pone encima del launcher de Horizon y usa su mismo estado: iniciar sesión con
Microsoft, preparar el juego, JUGAR, el registro de la partida y los ajustes son los de siempre.

| Archivo | Qué es |
|---|---|
| `fantastic/mod.rs` | Las pantallas, su estado y lo que se pide a internet (cada minuto el servidor; la tienda y Modrinth al abrirlas) |
| `fantastic/estilo.rs` | Colores, letras (Figtree y Unbounded), botones en píldora con contorno y canto, marcos con esquinas doradas, títulos con rombo |
| `fantastic/nav.rs`, `dock.rs` | La barra de arriba (hace de barra de título) y la de juego de abajo con JUGAR |
| `fantastic/fondo.rs` | El paisaje de Navidad y su nieve, dibujados por `window_root::Backdrop` (aparte, para que la nieve no redibuje el launcher) |
| `fantastic/inicio.rs`, `servidor.rs`, `skins.rs`, `mods.rs`, `tienda.rs`, `consola.rs`, `instalaciones.rs`, `ajustes.rs`, `acceso.rs` | Las pantallas |
| `fantastic/web.rs` | Lo que se lee de la web (`/api/config`, `/api/status`, `/api/products`) y de Modrinth |
| `assets/fantastic/` | Imágenes, iconos de línea y las letras (licencia SIL OFL 1.1 en `fuentes/OFL-*.txt`) |

- **Datos de verdad:** la IP y quién juega salen de la web; las crates y rangos, de su tienda (Comprar abre la compra
  en la web: `tienda.html?buy=<id>`); los shaders y paquetes, de Modrinth (Instalar baja el archivo a la carpeta de la
  instalación). «Aplicar a mi cuenta» cambia la skin de la cuenta de Minecraft (`account::upload_skin`).
- **Lo que falta:** el juego en sí. El launcher descarga las versiones de las Releases de `horizon-rust/horizon`
  (`backend::REPO`), que ya no existen: hasta que compilemos el juego y lo publiquemos aquí, JUGAR sale apagado
  («sin descargar»). Lo mismo para las actualizaciones del propio launcher (van firmadas con la clave de Horizon).
- `FANTASTIC_CLASICO=1` abre la interfaz de Horizon. Para capturas: `FANTASTIC_PAGINA=servidor|skins|mods|tienda|
  consola|instalaciones|ajustes`, `FANTASTIC_SIN_CUENTA=1` y `FANTASTIC_AJUSTES=0..3`. Detrás de un proxy con su
  propio certificado, `SSL_CERT_FILE` añade sus raíces.

## Siguiente paso

Compilar el juego (`crates/`) para Windows con Actions y publicarlo en las Releases de este repo, y apuntar el
launcher a ellas (`backend::REPO`), para que JUGAR descargue y prepare el juego.

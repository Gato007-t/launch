# Majestic al día con Horizon

Majestic es **Horizon** ([horizon-rust/horizon](https://github.com/horizon-rust/horizon)) con nuestro trabajo encima.
Horizon sigue avanzando, y nosotros también: esta carpeta tiene lo que hace falta para traer lo nuevo de Horizon
sin perder nada nuestro. La última sincronización: Horizon `7e84340fbd62` (25 dic 2026, Minecraft 26.4.1).
Lo que se comparó y cómo quedó cada una: `AUDITORIA.md`, J.

Lo que pidió el dueño: ponerlo al día con Horizon sin perder nuestras mejoras (seguiremos mejorando nuestro juego) y
con todo en orden para los mods.

## Por qué los nombres internos siguen siendo los de Horizon

Lo que **ve el jugador** dice Majestic. Lo que **no ve** se llama como en Horizon:

| Qué | Nombre interno |
|---|---|
| Crates y carpetas del código | `crates/horizon-*`, `launcher/` (paquete `horizon-launcher`) |
| Programas | `horizon-client.exe`, `horizon-ctl.exe`, `horizon-server.exe`, `horizon-launcher.exe` (se publica como `MajesticLauncher.exe`) |
| El paquete del juego | `horizon-windows-x64.zip` en la Release `nightly` |
| Los mods | el módulo wasm `horizon`, `horizon-mod.toml`, `cargo horizon-mod`, la carpeta `horizon-mods` |
| Variables y claves | `HORIZON_*`, las claves de idioma `horizon.*` |
| Datos de los mundos | `data/horizon/`, `horizon:attachments`, el compuesto `horizon` de los mods del mundo |

Dos razones:

1. **Los mods de la comunidad.** El catálogo de mods de Horizon (`registry.json`, firmado por Horizon) trae mods que
   enlazan con el módulo `horizon`, traen `horizon-mod.toml` y se instalan en `horizon-mods`. Si esos nombres
   cambian, ningún mod de la comunidad carga en nuestro juego.
2. **Fusiones limpias.** Con los mismos nombres, una actualización de Horizon es una fusión de git normal: solo hay
   conflicto donde Horizon y nosotros tocamos las mismas líneas, no en miles de archivos renombrados.

Lo que sí es nuestro y no cambia: la carpeta de datos del juego (`majestic`), la del launcher
(`majestic-launcher`) y el servicio del llavero de la cuenta (`dev.playmajestic.launcher`), para que los
jugadores conserven su sesión y sus instalaciones.

## La marca: `marca.py`

`marca.py <raíz>` cambia «Horizon» por «Majestic» en lo que ve el jugador (los textos de Rust, los idiomas del
juego y del launcher, los `.desktop`) y copia encima nuestros iconos (`marca/`). Es determinista: la misma entrada da
siempre la misma salida. Deja en paz las minúsculas (rutas, nombres de archivo), los identificadores, Distant
Horizons, «horizonte» en otros idiomas y lo que habla con los servidores de Horizon. Las excepciones están arriba
del archivo (`PROTEGER`, `RUST_INTACTOS`, `LITERALES_INTACTOS`, `LITERALES_INTACTOS_EN`, `LITERALES_CAMBIADOS_EN`),
cada una con su motivo; `PY_LITERALES` son los textos del juego que escriben las herramientas de Python (los
mensajes de `tools/prebuilt_game.py` que salen en el ejecutable del SDK).

`python3 tools/majestic/marca.py . --comprobar` tiene que decir **0 por cambiar** antes de publicar: si un texto
nuevo dice Horizon donde el jugador lo ve, sale aquí. (Solo mira archivos que git conoce: los nuevos, tras `git add`.)

## Cómo se sincroniza

```bash
tools/majestic/sincronizar.sh            # el main de Horizon
tools/majestic/sincronizar.sh <commit>   # un commit o una rama concreta
```

Lo que hace:

1. Trae ese commit de Horizon (`HORIZON_URL` para otro sitio, por ejemplo un fork si Horizon desaparece otra vez).
2. Le quita lo que solo es del proyecto Horizon: `.github` (sus 34 workflows publicarían en sus servidores),
   `.gitlab`, `GOVERNANCE.md`, `ROADMAP.md`, `crowdin.yml`, `ops/`, `roadmap/`.
3. Le pasa `marca.py` y lo guarda como **instantánea con marca**: un commit «Horizon `<12 hex>` con la marca de
   Majestic», hijo de la instantánea anterior.
4. Fusiona la instantánea en la rama actual.

La base de la fusión es la instantánea anterior, que lleva la misma marca que la nueva: git solo ve lo que Horizon
cambió de verdad. Por eso **las instantáneas tienen que estar en la historia de `main`**: al publicar, se fusiona
con un commit de fusión normal (nunca *squash*), y la instantánea queda como uno de sus padres.

Después de la fusión:

1. Resolver los conflictos (abajo, dónde suelen salir).
2. `python3 tools/majestic/marca.py . --comprobar` → 0.
3. `cargo check --workspace --tests` en la raíz y `cargo check --tests` en `launcher/`; las pruebas de lo tocado.
   En el contenedor corre como root: 3 pruebas de permisos del launcher fallan solo por eso
   (`committed_cleanup_failure_does_not_block_loading`, `failed_on_list_write_leaves_previous_list_intact`,
   `deleting_a_legacy_install_with_an_unsavable_secret_asks_nothing`); con un usuario normal pasan.
4. Publicar con GitHub Actions (`LEEME.md` de la raíz, «Publicar»).

## Dónde suele haber conflictos

Lo nuestro, por zonas. Si Horizon cambia lo mismo, se queda lo de los dos: lo nuevo de Horizon y lo nuestro encima.

- **Direcciones y servicios** — `crates/horizon-addresses/src/lib.rs`: los hosts de Horizon apuntan a `.invalid`
  (nunca se resuelven), `HAS_OFFICIAL_SERVER = false`, `HAS_TELEMETRY = false`, los enlaces a nuestro repositorio.
  `DIST_BASES` se queda el de Horizon (de ahí se lee el catálogo de mods). Relacionados:
  `horizon-official-servers` (el servidor oficial apagado; sus pruebas usan la dirección de Horizon como dato),
  `horizon-telemetry` (sin dirección por defecto), `horizon-discord` (`MAJESTIC_DISCORD_APP_ID`),
  `horizon-release-sign` (nuestras claves y la Release `nightly`).
- **Carpetas de datos** — `crates/horizon-mod-package/src/selection/context.rs` (`GAME_FOLDER`, `LAUNCHER_FOLDER`).
- **Gráficos** — DLSS, DLSS Frame Generation x2/x3/x4: `crates/horizon-client-render` (`gfx.rs`, `gfx/frame_gen.rs`,
  `graphics_ui.rs`), `crates/horizon-streamline`, `crates/horizon-hdr`, `third_party/wgpu-hal` (las extensiones
  de Vulkan), `third_party/wgpu-core` (los canales de dibujo sueltan sus programas: si Horizon sube de versión de
  wgpu, se vuelve a copiar la suya y se repite ese cambio) y `third_party/naga`; los arreglos de shaders, las macros de Iris y Pack Safety Checks en
  `crates/horizon-shaders`; sus textos en los idiomas del juego.
- **El juego** — el rótulo MAJESTIC EDITION (`crates/horizon-client/src/title*`), `look.rs` de `horizon-game`.
- **El launcher** — `launcher/src/majestic/` es todo nuestro (la interfaz, el catálogo de la comunidad en
  `comunidad.rs`); se engancha en `main.rs`, `launcher_render.rs`, `window_root.rs` y `startup.rs`. Además:
  `dist/majestic.rs` y `dist.rs` (las versiones del juego, su SDK y su fuente salen de nuestras Releases, el resto
  de la lista firmada de Horizon), `account.rs` (nuestro ID de Microsoft, el llavero), `look.rs` (la paleta), `links.json`,
  `backend.rs` (dónde se descarga el launcher), `shop.rs`, `build.rs` y `assets/majestic/`. `developer_offline.rs`:
  `ALLOWED = false` (sin juego sin cuenta, ni para desarrolladores; si Horizon lo cambia, se queda apagado) y su
  línea en `cli_tools.rs` (la ayuda que genera `docs/launcher-commands.md`).
- **Workflows** — `.github/` solo tiene los nuestros (`juego-windows.yml`, `launcher-windows.yml`); el script quita
  los de Horizon de cada instantánea, así que ahí no hay conflictos.
  `juego-windows.yml` hace también el SDK con los pasos de `prebuilt-game-build.yml` de Horizon: si Horizon cambia
  `tools/prebuilt_game.py` o `tools/ci/nightly.py`, mira que los pasos del job `sdk-windows` sigan siendo los suyos
  y que `tools/majestic/validar_sdk.py` siga pasando.
- **Documentos** — `README.md` y `LEEME.md` son nuestros (Horizon tiene su `README.md`: se queda el nuestro).

## Los mods nativos: el SDK de Majestic Edition

De los 405 proyectos del catálogo de Horizon, 289 son **mods nativos** (`native-mod`): código de Rust que se compila
en el PC del jugador contra el SDK de la versión exacta del juego (`docs/modding/src/how-to/native-mods`). El SDK
de Horizon es de sus versiones; Majestic Edition es otra, así que publicamos **el nuestro** con cada versión.

**Qué publica `juego-windows.yml` al fusionar en `main`** (Releases de este repositorio, todas prerelease y nunca
«latest»):

| Release | Qué lleva | Para qué |
|---|---|---|
| `nightly-<fecha>-<commit>` | `horizon-windows-x64.zip`, `SHA256SUMS`, `sdk.json` (y la firma si hay claves) | La versión; el launcher busca su SDK por este nombre exacto |
| `nightly` | Lo mismo que la última | El alias de siempre |
| `sdk-<commit de 40>` | Las partes del SDK (`runtime`, `api` y `engine` de `x86_64-pc-windows-gnu`, `api-source`, `build-data`, `surface.json`, `calls.json`), `sdk.json` y su `SHA256SUMS` | Lo que se baja al compilar un mod |
| `objects` | El código fuente de cada versión: archivo con el nombre de su SHA-256 y la etiqueta `horizon@<commit>` | Los mods que cambian código del juego (`[[native.mixin]]`, `[[native.loop]]`) |

`tools/majestic/podar_releases.py --conservar 3` (al final de la publicación) deja las 3 últimas versiones con su
SDK y su fuente y borra lo demás; `--seco` enseña lo que borraría sin borrar nada. La Release `encaje` (la lista de qué mods
nativos funcionan, más abajo) no la toca: `encaje.yml` borra sus listas viejas.

**Cómo se hace el SDK.** El job `sdk-windows` es la pata de Windows de `prebuilt-game-build.yml` de Horizon, tal
cual: `tools/prebuilt_game.py` `build` (el juego como biblioteca de Rust con la cadena `x86_64-pc-windows-gnu` de
`tools/ci/rust-version`, la misma que baja el launcher), `smoke` (dos mods de ejemplo enlazan solo con el SDK),
`start` (el juego instalado carga los dos), `exports` y `pack`. El job `sdk` junta las partes, añade
`api-source.tar.xz` (`tools/sdk_api_source.py`), escribe `sdk.json` y lo comprueba con
`tools/majestic/validar_sdk.py` (el `validate_release` de Horizon con una sola pata: Windows). Si el SDK falla, la
versión sale igual, sin mods nativos.

**El launcher** (`launcher/src/dist/majestic.rs`) lee las Releases de este repositorio con una sola llamada y añade a
la lista de Horizon las 3 últimas versiones con su SDK y su fuente. La compilación es la del launcher de Horizon
(`native_build.rs`, `build_mode.rs`, su Rust en `rust_toolchain.rs`); `launcher/src/majestic/nativos.rs` es nuestra
cara: el permiso de los mods nativos, «Compilar y jugar», su progreso con Cancelar y la nota de cada mod en Mods.

**Qué mods funcionan** (`launcher/src/native_mods/fit.rs` de Horizon): los hechos para nuestra versión, y los que
**encajan**: los que usan solo la API de los mods (`uses.json`) y nada de lo que usan cambió en nuestro
`surface.json`; los mixin y loop se juzgan por las huellas `game:*` de lo que tocan. No encajan los que traen código
del motor (`[[native.module]]`, `[[native.bridge]]`, `[[native.state]]` o internos sin declarar): esos solo van en
la versión para la que se hicieron. Medido el 20 dic sobre los 289 del catálogo con el SDK de `595f8552`: 75 encajan
(todos solo de la API), 136 no encajan (hechos para un Horizon anterior: 101 de los 145 de `7ec3f5b46c`), 39 sin
lista (20 de ellos con mixins) y 38 exactos (37 `module`, 1 `bridge`). Nuestro `surface.json` es idéntico al del
Horizon de la base (`aa3b2806`, huella `11aacec33de8678f7afc57b97c8658fe`): encaja lo mismo que en Horizon. Se
genera sin compilar el juego: `cargo run --release -p horizon-stage --bin horizon-stage -- surface . surface.json
--calls calls.json`.

**La lista de encaje: qué funciona, en el catálogo.** `.github/workflows/encaje.yml` (cada tres horas, al publicar
`juego-windows.yml` en `main` y a mano) juzga con esas reglas, por cada Release `sdk-<commit>`, las 4 versiones más
nuevas de cada mod nativo del catálogo que no estén retiradas, de los dos índices: el que pinza la lista firmada de
Horizon (el que lee el launcher; puede ir días por detrás) y el público. `tools/majestic/encaje.py` baja cada paquete
solo de las Releases del catálogo, comprueba su tamaño y su SHA-256 y saca su `horizon-mod.toml`, su `uses.json` y su
`Cargo.toml` (nada de los mods se compila ni se ejecuta; eso se guarda en la caché de Actions por SHA-256, unos KB
cada uno). `tools/majestic/encaje` (`majestic-encaje <surface.json> <build-data/> <commit> <mods/>`, crate aparte con
su propio workspace y su `Cargo.lock`) es el juicio de `fit.rs` (`judge_with_game_loader`) sobre esos archivos, con
los crates `horizon-mod-package` y `horizon-mod-surface` del juego. Publica en la Release `encaje` (prerelease, nunca
«latest») `encaje-<commit>.json` de cada versión y `encaje.json` con la más nueva, y borra las de versiones podadas
(`podar_releases.py` no la toca):

    {"schema": 1, "build": "<commit>", "game": "26.4.1", "generado": "...", "indice": "...",
     "mods": {"<id>": [{"version", "sha256", "encaja", "porque", "cambios"}, ...]}}

`porque`: `hecho-para`, `solo-api`, `codigo-del-juego` (encajan) o `cambio`, `sin-lista`, `motor`, `internals`,
`invalido` (no). El launcher (`launcher/src/majestic/encaje.rs`) baja la de la versión que juega la instalación
elegida y usa un juicio solo si su SHA-256 es el del paquete que instalaría (`Lista::de`); si no está, el mod sale
como siempre, sin marca. Con `MAJESTIC_ENCAJE=<archivo>` lee esa lista en vez de bajarla (para ver la interfaz sin
red). A mano, con un SDK bajado (`gh release download sdk-<commit> -p sdk.json -p surface.json -p
build-data.tar.xz`):

    cargo build --release --locked --manifest-path tools/majestic/encaje/Cargo.toml
    python3 tools/majestic/encaje.py --sdk <carpeta> --herramienta tools/majestic/encaje/target/release/majestic-encaje --salida encaje.json

Medido el 20 dic con `595f8552` y el índice público: 778 paquetes de 307 mods nativos, 74 funcionan en la versión
más nueva de cada uno (de 289 a 307 en dos días: la comunidad sube mods todo el rato).

**La prueba de punta a punta** es `.github/workflows/prueba-nativos.yml` (a mano, o al cambiarlo en una rama
`claude/**`): en un Windows limpio de GitHub, el `.exe` del launcher de la rama instala la última versión publicada,
la prepara con el Minecraft de `research-lock.json` bajado de Mojang (`tools/ci/descargar_minecraft.py`, como el jugador con el suyo),
instala mods nativos del catálogo que encajan y los compila con su Rust contra nuestro SDK (`native-build`); luego,
uno que no encaja (el juego se compila sin él) y, si se le da, uno que cambia código del juego.

**Sin DLSS con mods nativos, de momento.** El juego con mods nativos es el ejecutable que sale del SDK, y el SDK es
de la cadena GNU: el DLSS de NVIDIA (`dlss_wgpu`) se enlaza con una biblioteca estática de Microsoft (MSVC) que GNU
no enlaza, y DLSS y Frame Generation van unidos al crear el dispositivo. Sin mods nativos el juego es el de siempre,
con DLSS. Para tener DLSS también con mods nativos: hacerlo con Streamline (`sl.dlss`, una DLL que se carga al
arrancar, como ya hace Frame Generation) en vez de la biblioteca estática.

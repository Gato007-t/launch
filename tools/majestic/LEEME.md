# Majestic al día con Horizon

Majestic es **Horizon** ([horizon-rust/horizon](https://github.com/horizon-rust/horizon)) con nuestro trabajo encima.
Horizon sigue avanzando, y nosotros también: esta carpeta tiene lo que hace falta para traer lo nuevo de Horizon
sin perder nada nuestro. La última sincronización: Horizon `aa3b2806e9b0` (19 dic 2026).

Lo que pidió el dueño, literal: «pues si entonces ponlo al dia, sin perder nuestras mejoras, recuerda que siempre
nosotros seguiremos mejorando tambien nuestro juego, pero haz que este al dia con lo de horizon tambien y que todo
este en orden para los mods.»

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
cada una con su motivo.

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
  de Vulkan) y `third_party/naga`; los arreglos de shaders, las macros de Iris y Pack Safety Checks en
  `crates/horizon-shaders`; sus textos en los idiomas del juego.
- **El juego** — el rótulo MAJESTIC EDITION (`crates/horizon-client/src/title*`), `look.rs` de `horizon-game`.
- **El launcher** — `launcher/src/majestic/` es todo nuestro (la interfaz, el catálogo de la comunidad en
  `comunidad.rs`); se engancha en `main.rs`, `launcher_render.rs`, `window_root.rs` y `startup.rs`. Además:
  `dist/majestic.rs` y `dist.rs` (las versiones del juego salen de nuestra Release `nightly`, el resto de la lista
  firmada de Horizon), `account.rs` (nuestro ID de Microsoft, el llavero), `look.rs` (la paleta), `links.json`,
  `backend.rs` (dónde se descarga el launcher), `shop.rs`, `build.rs` y `assets/majestic/`.
- **Workflows** — `.github/` solo tiene los nuestros (`juego-windows.yml`, `launcher-windows.yml`); el script quita
  los de Horizon de cada instantánea, así que ahí no hay conflictos.
- **Documentos** — `README.md` y `LEEME.md` son nuestros (Horizon tiene su `README.md`: se queda el nuestro).

## Lo que aún no se puede: los mods nativos

De los 405 proyectos del catálogo de Horizon, 289 son **mods nativos** (`native-mod`). Se compilan contra el SDK
de la versión exacta del juego (`sdk-<build>`), que Horizon publica para sus versiones. Majestic Edition es otra
versión (con DLSS), así que hace falta **nuestro** SDK, y aún no lo publicamos. El launcher los enseña con la marca
«Nativo» y el botón «Aún no». Funcionan ya: los mods de contenido y wasm, los shaders y los paquetes.

Para publicarlo habría que compilar el juego también para `x86_64-pc-windows-gnu` (como hace Horizon) y subir su SDK
con la Release `nightly`. Esa versión no puede llevar DLSS (el SDK de NVIDIA es para MSVC): es trabajo por delante.

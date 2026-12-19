# Majestic Launcher — léelo primero

Majestic Launcher es el launcher propio del dueño, y Majestic Edition su juego (Minecraft: Java Edition 26.3 en
Rust). Este repositorio (`Gato007-t/launch`) tiene los dos. Lo de antes del 19 de diciembre de 2026 (shaders, DLSS,
cómo se compila el juego) está en [`docs/majestic-historial.md`](docs/majestic-historial.md).

## De dónde sale y qué hay que cumplir

El código de partida es **[Horizon](https://github.com/horizon-rust/horizon)** (Ludovic Marie y los colaboradores de
Horizon), con licencia **LGPL-3.0-or-later**; lo que Horizon fusionó antes de cambiar de licencia sigue también bajo
MIT. Su repositorio original (`horizon-rust/horizon`) desapareció de GitHub hacia el 22–23 de noviembre de 2026; esta
copia viene del fork público `Fnux8890/horizon` (commit `f14920533d8f`). Los enlaces a issues y pull requests de
Horizon en los documentos se dejan como cita, aunque ya no abran. Para cumplir la licencia:

- No se tocan `LICENSE` ni `LICENSES/`. En `THIRD_PARTY_NOTICES.md` solo cambian las rutas (`crates/horizon-*` son
  ahora `crates/majestic-*`) y, arriba, una nota que dice que Majestic está basado en Horizon; los créditos siguen
  igual. Los avisos de copyright de los archivos siguen diciendo «the Horizon contributors» (es el nombre de quien
  tiene el copyright, no una marca).
- El README y las notas de cada Release dicen «basado en Horizon» con su enlace. Fuera de eso, Horizon solo aparece
  en créditos, comentarios de historia y citas.
- El código de cada versión publicada está en este repositorio, en su commit.

## El cambio a Majestic (19 dic 2026)

Lo que pidió el dueño, literal: «VAMOS A CAMBIAR TODO, NUESTRO LAUNCHER TODO SE LLAMARA Majestic Launcher. Debes
cambiar todo el repo donde tenemos todo del launcher, cambialo a nombre Majestic […] vamos a registrar nuestro propio
launcher. Cambia toda referencia de horizon a majestic por favor. Crea la interfaz rework desde 0 olvidate de
tierras estafadoras […] la paleta de colores del logo todo debes cambiar tooodooooooo.»

Lo hecho:

- **Todo el repo se llama Majestic**: carpetas, crates (`crates/majestic-*`), binarios (`majestic-client.exe`,
  `majestic-launcher.exe`), variables (`MAJESTIC_*`), textos y traducciones. El renombrado respeta palabras que no
  eran la marca (horizontal, Distant Horizons, el horizonte del cielo).
- **Fuera Tierras Fantásticas**: su servidor, su tienda, la web, el WhatsApp, sus skins y su arte.
- **Los servicios de Horizon, apagados**: el servidor oficial, cosméticos, telemetría, rendimiento y tienda apuntan a
  hosts `.invalid` (`crates/majestic-addresses`): nunca se resuelven, así que nada sale hacia dominios que no son
  nuestros. Cuando haya servidor propio, se pone su dirección ahí y `HAS_OFFICIAL_SERVER = true`.
- **La interfaz nueva desde cero** (`launcher/src/majestic/`), con la paleta del logo:

  | Color | Hex | Dónde va |
  |---|---|---|
  | Violeta | `#AE2AFB` | degradados, acentos |
  | Violeta vivo | `#9109FA` | resplandores |
  | Índigo | `#6202D5` | final del degradado |
  | Índigo hondo | `#5201B4` | fondos de iconos |
  | Fondo | `#07040D` | casi negro con un toque violeta |

  Barra lateral con el logo, el menú (Inicio, Instalaciones, Mods y shaders, Skins, Consola, Ajustes), JUGAR siempre a
  mano y tu cuenta abajo; títulos en Chakra Petch y texto en Outfit (SIL OFL 1.1). El diseño entero está en
  `estilo.rs`; los iconos y las imágenes, en `launcher/assets/majestic/` (`recursos.rs` los lista y una prueba
  comprueba que cada icono que se usa está dentro).
- **El juego**: el rótulo del menú dice «MAJESTIC EDITION» en blanco y violeta (`title_edition.rs`, con la M y la J
  nuevas), y el icono de la ventana y la marca junto al nombre son la M.

## Iniciar sesión con Microsoft

Hasta que no esté la app de Azure de Majestic, el launcher dice que el inicio de sesión aún no está activado y se
juega sin conexión (mundos propios; los servidores online piden la sesión). Para activarlo:

1. En [portal.azure.com](https://portal.azure.com) → App registrations → New registration: nombre «Majestic
   Launcher», cuentas «Personal Microsoft accounts only», sin redirect URI. En Authentication, «Allow public client
   flows» = Yes (el launcher usa el código de dispositivo).
2. Pedir a Mojang el permiso de Minecraft para esa app (el formulario de «Minecraft Services API» de Microsoft);
   sin su aprobación, Xbox da la cuenta pero Minecraft la rechaza.
3. Poner el «Application (client) ID» en `launcher/majestic-msa-client-id.txt` (no es un secreto) o en la variable
   `MAJESTIC_MSA_CLIENT_ID` del repo (Settings → Secrets and variables → Actions → Variables), y publicar.

Nunca el ID de Horizon ni el del launcher oficial.

## Publicar

Siempre con GitHub Actions: se fusiona en `main` y los workflows publican solos.

| Workflow | Release | Archivo |
|---|---|---|
| `launcher-windows.yml` | `majestic-launcher` | `MajesticLauncher.exe` |
| `juego-windows.yml` | `nightly` | `majestic-windows-x64.zip` |

Enlace fijo del launcher: `https://github.com/Gato007-t/launch/releases/download/majestic-launcher/MajesticLauncher.exe`.

La firma de las Nightly es opcional: con el secreto `MAJESTIC_RELEASE_KEY` y su clave pública en
`crates/majestic-release-sign/majestic-release-keys.txt` se firman; sin ellas, el launcher comprueba el SHA-256
contra el `SHA256SUMS` de la Release.

## Lo que hay que saber

- **La carpeta de datos es nueva**: `%APPDATA%/majestic-launcher` (antes `horizon-launcher`). La cuenta, las
  versiones y las instalaciones de antes no se ven: se inicia sesión otra vez y el juego se baja otra vez. Los
  mundos viejos siguen en la carpeta vieja y se pueden copiar a mano.
- **Las versiones del juego de antes del 19 de diciembre** salen como «Versión vieja» y solo se pueden borrar
  (`versiones.rs`, `PRIMERA`).
- **Pruebas en el contenedor** (sin compilar para publicar): `cd launcher && cargo test --release --locked`. Para ver
  la interfaz: `MAJESTIC_PAGINA=inicio|instalaciones|mods|skins|consola|ajustes` y `MAJESTIC_SIN_CUENTA=1`, con
  carpetas temporales en `MAJESTIC_HOME` y `MAJESTIC_LAUNCHER_HOME`, bajo Xvfb.

## Lo que falta

1. La app de Azure y la aprobación de Mojang (arriba).
2. Un servidor 26.3 propio, si se quiere (`crates/majestic-addresses`).
3. La presencia de Discord («Jugando Majestic» en el perfil): está apagada hasta registrar una aplicación «Majestic»
   en el portal de desarrolladores de Discord (la de Horizon diría «Jugando Horizon»). Su ID va en la variable
   `MAJESTIC_DISCORD_APP_ID` del repositorio y `juego-windows.yml` la pasa al compilar (`crates/majestic-discord`).
4. La Release vieja `fantastic-launcher` sigue en GitHub; se puede borrar cuando el dueño quiera.
5. Lo que el dueño diga de la interfaz nueva al probarla.

# Majestic Launcher — léelo primero

Majestic Launcher es el launcher propio del dueño, y Majestic Edition su juego (Minecraft: Java Edition 26.4.1 en
Rust). Este repositorio (`Gato007-t/launch`) tiene los dos. Lo de antes del 19 de diciembre de 2026 (shaders, DLSS,
cómo se compila el juego) está en [`docs/majestic-historial.md`](docs/majestic-historial.md); cómo se mantiene al
día con Horizon, en [`tools/majestic/LEEME.md`](tools/majestic/LEEME.md).

## De dónde sale y qué hay que cumplir

El código de partida es **[Horizon](https://github.com/horizon-rust/horizon)** (Ludovic Marie y los colaboradores de
Horizon), con licencia **LGPL-3.0-or-later**; lo que Horizon fusionó antes de cambiar de licencia sigue también bajo
MIT. Su repositorio (`horizon-rust/horizon`) desapareció de GitHub en noviembre de 2026 y volvió; desde el 24 de
diciembre Majestic está al día con él (commit `5204d24083fc`, del 24 de diciembre). Para cumplir la licencia:

- No se tocan `LICENSE` ni `LICENSES/`. En `THIRD_PARTY_NOTICES.md` solo se añade, arriba, una nota que dice que
  Majestic está basado en Horizon (y las versiones de DLSS); los créditos siguen igual. Los avisos de copyright de los archivos siguen diciendo «the Horizon contributors» (es el nombre de quien
  tiene el copyright, no una marca).
- El README y las notas de cada Release dicen «basado en Horizon» con su enlace. Fuera de eso, Horizon solo aparece
  en créditos, comentarios de historia y citas.
- El código de cada versión publicada está en este repositorio, en su commit.

## El cambio a Majestic (19 dic 2026)

Lo que pidió el dueño: que todo se llame Majestic Launcher (el repositorio, los textos, lo que ve el jugador), una
interfaz nueva desde cero con la paleta del logo, nada del proyecto anterior, y registrar nuestra propia app para
iniciar sesión.

Lo hecho:

- **Todo lo que ve el jugador se llama Majestic**: textos y traducciones del juego y del launcher, iconos, el
  nombre de los programas en Windows. El 19 de diciembre se renombró también lo interno (`crates/majestic-*`); el
  20 volvió a los nombres de Horizon (`crates/horizon-*`, `horizon-client.exe`, `HORIZON_*`) para que los mods de
  la comunidad funcionen y para poder traer lo nuevo de Horizon con una fusión normal: «Al día con Horizon», abajo.
- **Fuera lo del proyecto anterior**: su servidor, su tienda, la web, el grupo, sus skins y su arte.
- **Los servicios de Horizon, apagados**: el servidor oficial, cosméticos, telemetría, rendimiento y tienda apuntan a
  hosts `.invalid` (`crates/horizon-addresses`): nunca se resuelven, así que nada sale hacia dominios que no son
  nuestros, y la telemetría está apagada (`HAS_TELEMETRY = false`). Cuando haya servidor propio, se pone su
  dirección ahí y `HAS_OFFICIAL_SERVER = true`.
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

## Al día con Horizon otra vez: Minecraft 26.4.1 (24 dic 2026)

Lo que pidió el dueño: «Quiero que te pongas al dia con toda actualizacion de horizon, quiero que todos los parches
los apliques al nuestro».

- **Todo Horizon hasta `5204d24083fc`** (24 dic): los 1509 commits que fusionó desde `aa3b2806e9b0`, sus nightlies
  del 20 al 24 de diciembre, sin dejar ninguno fuera. El juego pasa de **Minecraft 26.3 a 26.4.1** (protocolo 779,
  DataVersion 5141, `research-lock.json`), como Horizon: sirve en los servidores 26.4.1.
- **Lo nuestro, encima de lo suyo**: DLSS y DLSS Frame Generation x2/x3/x4 (también con un pack `shaders/`), las
  Comprobaciones de seguridad del pack (Pack Safety Checks, también en los módulos nuevos de Horizon:
  `pack_post.rs`, `make_module`), el `mc_chunkFade` sin declarar, el jitter de DLSS, MAJESTIC EDITION en el título y
  la ventana, y la interfaz del launcher. Donde Horizon arregló lo mismo que nosotros, queda su arreglo (el HDR con
  generación de fotogramas: `present_format` en `gfx/frame_gen.rs`, en lugar de nuestro `hdr`).
- **Las conexiones del launcher** van por el `proxy.rs` nuevo de Horizon (proxy del jugador, certificados del
  sistema, de `SSL_CERT_FILE` y el de los Ajustes), también las de Majestic (`launcher/src/majestic/web.rs`).
- **La versión del juego en el launcher** sale de `horizon_platform::version::VANILLA_VERSION`, no escrita a mano:
  la próxima sincronización no deja textos con la versión vieja.
- Los mods nativos hechos para un Horizon anterior (26.3) se juzgan otra vez contra el SDK nuevo: la lista de encaje
  (`encaje.yml`) lo hace sola al publicar el juego.
- **`marca.py`** cambia también la palabra que va tras un escape (`"\n\tHorizon Version"`): el informe de errores
  del launcher decía «Horizon launcher» y dos pruebas del informe de fallos del juego no casaban con su texto.

## Al día con Horizon (20 dic 2026)

Lo que pidió el dueño: ponerlo al día con Horizon sin perder nuestras mejoras (seguiremos mejorando nuestro juego) y
con todo en orden para los mods.

- **El código es el de Horizon de hoy** (`aa3b2806e9b0`) con lo nuestro encima: DLSS, DLSS Frame Generation
  (x2, x3, x4), los arreglos de shaders, las macros de Iris, Pack Safety Checks, MAJESTIC EDITION y la interfaz del
  launcher. Las próximas veces: `tools/majestic/sincronizar.sh` (lo explica `tools/majestic/LEEME.md`).
- **Catálogo de la comunidad** en Mods y shaders → Mods de Majestic: los mods que la comunidad sube al catálogo de
  Horizon, con su icono, autor y descargas, y las marcas Oficial, Nuevo (últimos 14 días) y Nativo. Se vuelve a leer
  solo cada 10 minutos (`launcher/src/majestic/comunidad.rs`). «Instalar» lo baja, comprueba su SHA-256 contra el
  catálogo firmado y lo enciende en la instalación elegida.
- **Los mods nativos**: ver la sección siguiente. Los de contenido y wasm, los shaders y los paquetes van sin
  compilar nada.
- **Las versiones del juego** salen de nuestras Releases (`nightly` y `nightly-<fecha>-<commit>`, con su SDK:
  `launcher/src/dist/majestic.rs`); la lista firmada de Horizon solo aporta el catálogo de mods.

## Mods nativos con Majestic Edition (20 dic 2026)

Lo que pidió el dueño: que los mods nativos de la comunidad sirvan con nuestro juego.

- **Cada versión sale con su SDK** (`juego-windows.yml`, jobs `sdk-windows` y `sdk`): el juego como biblioteca de
  Rust para la cadena GNU de Windows, probado con dos mods de ejemplo, y el código fuente de la versión. Va en las
  Releases `nightly-<fecha>-<commit>`, `sdk-<commit>` y `objects`; se guardan las 3 últimas versiones. Detalle en
  `tools/majestic/LEEME.md` («Los mods nativos»).
- **En el launcher**: en el catálogo, los nativos tienen «Instalar» (la primera vez pide el permiso de los mods
  nativos, con nuestro estilo). Con un mod nativo encendido el botón dice «Compilar y jugar»: el launcher baja su
  Rust y el SDK, compila y abre el juego; la primera vez tarda unos minutos, luego no. En Mods, cada mod nativo dice
  si está hecho para tu versión, si encaja o por qué no.
- **Cuáles funcionan** (medido el 20 dic con las reglas del launcher sobre los 289 del catálogo): **75 encajan ya**
  (usan solo la API de los mods y nada de lo que usan cambió). 136 se hicieron para una versión anterior de Horizon
  y usan cosas que Horizon cambió después: tampoco van en la última de Horizon; el launcher compila el juego sin
  ellos y dice que se pida al autor una versión nueva. 39 no dicen qué usan y 38 traen código del motor: solo van
  en la versión para la que se hicieron. La API de los mods de Majestic Edition es idéntica a la de Horizon de hoy
  (misma huella de `surface.json`): lo nuestro (DLSS, shaders) no la toca, así que encaja lo mismo que en Horizon.
  Para que sigan encajando los mods nuevos, hay que seguir al día con Horizon (`tools/majestic/sincronizar.sh`).
- **El catálogo dice cuáles funcionan antes de instalarlos.** `encaje.yml` juzga cada pocas horas (y al publicarse
  una versión) las últimas versiones de cada mod nativo del catálogo con las mismas reglas, y publica la lista en la
  Release `encaje`. En Mods, los que funcionan con la versión de tu instalación llevan «Funciona», salen primero y
  cuentan en «Funcionan ya»; los demás dicen «No encaja», por qué, y su botón «Aún no funciona». Los mods que sube
  alguien al catálogo salen marcados el mismo día.
- **Con mods nativos el juego va sin DLSS por ahora** (el DLSS de NVIDIA es para el compilador de Microsoft y el SDK
  es GNU). Sin mods nativos, el juego es el de siempre, con DLSS. Arreglo pendiente: DLSS con Streamline (`sl.dlss`).

## Iniciar sesión con Microsoft

**Hecho (24 dic 2026):** la app «Majestic Launcher» está registrada en Azure (client ID
`0c3d2ce4-06d4-4f06-9e05-4590a87674e0`), Mojang la aprobó el 24 de diciembre y su ID va en
`launcher/majestic-msa-client-id.txt`: el launcher publicado desde entonces inicia sesión y juega. Lo de abajo es cómo
se hizo, por si hay que repetirlo.

Sin la app de Azure de Majestic aprobada por Mojang **nadie puede jugar**: el launcher solo abre el juego con una
cuenta de Microsoft que tenga Minecraft: Java Edition (la regla de Horizon, `launcher/tests/owner_gate.rs`; lo exige
Mojang para aprobar la app), y sin app no se puede iniciar sesión. Lo hace el dueño con su cuenta (20 dic 2026):

1. **La app en Azure.** En [portal.azure.com](https://portal.azure.com) con su cuenta de Microsoft → «Microsoft Entra
   ID». Una cuenta personal sin directorio no puede crear apps («The ability to create applications outside of a
   directory has been deprecated»; el ID `f8cdef31-a31e-4b4a-93e4-5f571e91255a` que sale entonces es el de «Microsoft
   Services», el de todas las cuentas personales, no uno propio). El M365 Developer Program no sirve (solo para
   suscriptores de Visual Studio o socios): se crea el directorio con Entra ID Free
   ([azure.microsoft.com/free/entra-id](https://azure.microsoft.com/free/entra-id)) o la cuenta gratis de Azure, que
   piden teléfono y tarjeta solo para comprobar quién eres (sin cobro). Luego, en el engranaje → Directories +
   subscriptions, se cambia al directorio nuevo. Luego App registrations → New registration: nombre **Majestic
   Launcher** (Mojang no acepta nombres con Mojang, Minecraft, Microsoft, Live, Xbox, Discord ni Hypixel), cuentas
   **Personal Microsoft accounts only** (o «Any Entra ID Tenant + Personal Microsoft accounts», la que eligió el dueño,
   que también sirve), sin redirect URI → Register. En Authentication: **Allow public client flows = Yes** (el
   launcher usa el código de dispositivo, `…/consumers/oauth2/v2.0/devicecode`, con `XboxLive.signin
   offline_access`) → Save. API permissions no se toca. De Overview se apuntan **Application (client) ID** y **Directory (tenant) ID**.
2. **La aprobación de Mojang**, en [aka.ms/mce-reviewappid](https://aka.ms/mce-reviewappid) («AppID Review», las
   revisan cada semana; no se manda dos veces): 1 Yes (tras leer el EULA y las Usage Guidelines), 2 el correo de la
   misma cuenta con la que se hizo la app en Azure (lo cruzan), 3 **New AppID for Approval**, 4 `Majestic Launcher`,
   5 el client ID, 6 el tenant ID, 7 `https://github.com/Gato007-t/launch`, 8 el texto de abajo, 9 que es de código
   abierto y sale de Horizon. Sin su aprobación, Xbox da la cuenta pero `api.minecraftservices.com` dice 403.
3. **En el launcher**: el client ID (no es un secreto) en `launcher/majestic-msa-client-id.txt` o en la variable
   `MAJESTIC_MSA_CLIENT_ID` del repo (Settings → Secrets and variables → Actions → Variables), y publicar. Mejor cuando
   Mojang lo apruebe: antes, cada inicio de sesión acabaría en ese 403. (Puesto en el archivo el 24 dic 2026.)

Nunca el ID de Horizon ni el del launcher oficial.

**Sin modo sin cuenta (21 dic 2026).** Horizon trae un modo para desarrolladores que juega en un jugador sin cuenta
(`HORIZON_LAUNCHER_DEVELOPER_OFFLINE=1`, solo con el juego compilado en tu PC). Lo pidió quitar el dueño para que la
aprobación no tenga ninguna excepción que explicar: `launcher/src/developer_offline.rs` lo deja apagado siempre
(`ALLOWED = false`) y la prueba `account_gate_is_preserved_without_opt_in_and_for_signed_lineage` comprueba que una
instalación de desarrollador con la variable puesta pide la cuenta igual. Para los jugadores no cambia nada (nunca lo
pudieron usar); para probar un juego compilado a mano hay que iniciar sesión como cualquiera.

Texto para la justificación (punto 8), en inglés, que es lo que leen (el README tiene arriba una sección en inglés
con lo mismo, por si miran el repositorio):

> Majestic Launcher is a free, open-source (LGPL-3.0) desktop launcher for Windows made by a small community team
> (source: https://github.com/Gato007-t/launch). It launches Majestic Edition, our game client based on the
> open-source Horizon project, which plays Minecraft: Java Edition 26.3 worlds and servers. We need the Minecraft
> services APIs to sign players in with their own Microsoft account and to verify that they own Minecraft: Java
> Edition before they can play: Microsoft sign-in with the OAuth 2.0 device code flow (XboxLive.signin
> offline_access), Xbox Live and XSTS tokens for rp://api.minecraftservices.com/, then /launcher/login (falling
> back to /authentication/login_with_xbox), /entitlements/mcstore and /minecraft/profile for game ownership and the
> player's profile, the profile skins endpoint for the skin page, and in game the session server join, player
> attributes and certificates, like the official game. The launcher does not start the game unless a signed-in
> account owns Minecraft: Java Edition; it has no way to play without such an account, not even for developers
> (Horizon's account-free developer mode is turned off in every build), and does not bypass authentication, ownership
> or license checks on any server. Game files are prepared
> from the player's own Minecraft installation or downloaded from Mojang for the account that owns the game; we do
> not redistribute Mojang's files. Tokens are kept in the operating system's credential store and only sent to
> Microsoft, Xbox Live and Mojang. The name uses no protected names, and the launcher says it is not an official
> Minecraft product.

## Publicar

Siempre con GitHub Actions: se fusiona en `main` y los workflows publican solos.

| Workflow | Release | Archivo |
|---|---|---|
| `launcher-windows.yml` | `majestic-launcher` | `MajesticLauncher.exe` |
| `juego-windows.yml` | `nightly` | `horizon-windows-x64.zip` (Majestic Edition, con el nombre interno) |
| `encaje.yml` | `encaje` | `encaje.json` y `encaje-<commit>.json`: qué mods nativos funcionan con cada versión |

Enlace fijo del launcher: `https://github.com/Gato007-t/launch/releases/download/majestic-launcher/MajesticLauncher.exe`.
La Release `majestic-launcher` se pone al día en su sitio (el `.exe` se cambia, la Release no se borra), así que el
enlace no deja de funcionar. Las etiquetas de las Releases van al commit compilado salvo que `main` haya cambiado algún
workflow mientras se compilaba: GitHub no deja entonces al token de Actions crearlas allí, y van a `main`
(`tools/ci/destino_etiqueta.sh`; las notas dicen siempre el commit compilado). Por eso el 20 dic el enlace se quedó un
rato sin launcher: se subió a `main` un cambio de un workflow mientras se compilaba, y la Release vieja ya estaba borrada.

La firma de las Nightly es opcional: con el secreto `MAJESTIC_RELEASE_KEY` y su clave pública en
`crates/horizon-release-sign/majestic-release-keys.txt` se firman; sin ellas, el launcher comprueba el SHA-256
contra el `SHA256SUMS` de la Release.

## Lo que hay que saber

- **La carpeta de datos** es `%APPDATA%/majestic-launcher` (y la del juego, `majestic`), igual que el 19 de
  diciembre. Lo de antes del 19 (la carpeta `horizon-launcher`) no se ve: se inicia sesión otra vez y el juego se
  baja otra vez; los mundos viejos se pueden copiar a mano.
- **El launcher del 19 de diciembre no se actualiza solo**: hay que bajar `MajesticLauncher.exe` otra vez una vez.
  Desde este, sí.
- **Mundos guardados con la versión del 19 de diciembre**: lo de Minecraft (bloques, inventario, jugadores) sigue
  igual. Lo poco que Horizon guarda aparte (la lista de mods del mundo, `data/horizon/`) vuelve a su nombre de
  Horizon; en un mundo sin mods no cambia nada. Los mods de contenido de una instalación van en `horizon-mods`.
- **Las versiones del juego de antes del 19 de diciembre** salen como «Versión vieja» y solo se pueden borrar
  (`versiones.rs`, `PRIMERA`).
- **Pruebas en el contenedor** (sin compilar para publicar): `cd launcher && cargo test --release --locked`. Para ver
  la interfaz: `MAJESTIC_PAGINA=inicio|instalaciones|mods|skins|consola|ajustes` y `MAJESTIC_SIN_CUENTA=1`, con
  carpetas temporales en `HORIZON_HOME` y `HORIZON_LAUNCHER_HOME`, bajo Xvfb.

## Lo que falta

1. ~~La app de Azure y la aprobación de Mojang~~: hechas el 24 dic 2026 (arriba). Falta que el dueño lo pruebe:
   iniciar sesión en el launcher publicado y jugar.
2. Un servidor 26.4.1 propio, si se quiere (`crates/horizon-addresses`).
3. La presencia de Discord («Jugando Majestic» en el perfil): está apagada hasta registrar una aplicación «Majestic»
   en el portal de desarrolladores de Discord (la de Horizon diría «Jugando Horizon»). Su ID va en la variable
   `MAJESTIC_DISCORD_APP_ID` del repositorio y `juego-windows.yml` la pasa al compilar (`crates/horizon-discord`).
4. La Release vieja `fantastic-launcher` sigue en GitHub; se puede borrar cuando el dueño quiera.
5. DLSS también con mods nativos: con Streamline (`sl.dlss`) en vez de la biblioteca estática de NVIDIA
   (`tools/majestic/LEEME.md`, «Los mods nativos»).
6. Lo que el dueño diga de la interfaz nueva al probarla.

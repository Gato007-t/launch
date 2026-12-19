# TF Launcher — punto de partida

Este repositorio es el comienzo del **launcher propio de Tierras Fantásticas**. El código de partida es **Majestic**
(Minecraft: Java Edition 26.3 reescrito en Rust), copiado tal cual. Es un proyecto de fans: no es de Mojang ni de
Microsoft.

## De dónde sale

- El repositorio original, `Gato007-t/launch`, desapareció de GitHub hacia el 22–23 de noviembre de 2026 y no se
  sabe por qué. Esta copia viene del fork público `Fnux8890/majestic`, commit
  `f14920533d8f9cb52153ebdeade23b6a30905a8a` (22 nov 2026, 10:39 UTC), el último commit que tiene ese fork. Es del
  mismo día que la nightly que publicaron (`nightly-2026-11-22-f1bb66f`), pero no es el commit `f1bb66f`, y no
  sabemos si el original tuvo commits después.
- Se copió solo el último estado, sin el historial, en un único commit.
- Lo único cambiado respecto al original es la carpeta **`.github/`, renombrada a `.github-majestic/`**. Así no se
  ejecuta ninguno de sus 30 workflows (algunos son nocturnos y gastarían los minutos de Actions), ni Dependabot, ni
  CODEOWNERS. Ahí siguen para consultarlos cuando hagamos nuestros propios workflows.

## Qué hay dentro

| Carpeta | Qué es |
|---|---|
| `launcher/` | **El launcher** (`majestic-launcher`): un proyecto Rust independiente, con su propio `Cargo.toml` y su propio workspace. Interfaz con GPUI (`gpui-fast`). Del resto del repo solo usa `crates/majestic-addresses` |
| `crates/` | El juego: cliente, servidor, `majestic-prepare` (prepara los recursos a partir del Minecraft del jugador), `majestic-ctl`, la API de mods… |
| `docs/` | La documentación del proyecto original (también en playmajestic.dev/docs) |
| `tools/`, `tests/`, `benchmarks/` | Las pruebas contra el juego vanilla (paridad), los bancos de pruebas y las herramientas |

Las instrucciones originales para desarrollar están en `AGENTS.md` (`CLAUDE.md` es un enlace a él) y en `CONTRIBUTING.md`.

## Licencia: lo que hay que cumplir

Majestic es **LGPL-3.0-or-later**. El código que se fusionó antes del cambio de licencia también sigue disponible con
MIT (`LICENSE`, `LICENSES/`, `THIRD_PARTY_NOTICES.md`). Para nuestro launcher eso significa:

- Se puede modificar, cambiarle el nombre y repartirlo.
- `LICENSE`, `LICENSES/` y `THIRD_PARTY_NOTICES.md` se quedan, y hay que decir que está basado en Majestic.
- A quien reciba el launcher modificado (los jugadores) hay que darle también el código fuente de esa versión, con la
  misma licencia.
- No puede llamarse «Minecraft» ni parecer oficial de Mojang o Microsoft.

## Lo que sabemos (30 nov 2026)

- Majestic solo entra a servidores **26.3** (vanilla o Majestic). No carga mods de Forge ni de Fabric.
- Majestic carga el paquete de recursos del servidor y entiende `custom_model_data` y los modelos de objetos: lo
  necesario para ItemsAdder o Nexo. Esto se vio dentro del programa compilado; todavía no se ha probado en el juego.
- El launcher original solo arranca con una cuenta de Microsoft que tenga Minecraft: Java Edition. Los recursos del
  juego los saca de la copia de Minecraft del propio jugador.
- El servidor actual (Mohist 1.20.1 con TF Client) echa a cualquier cliente sin mods. Medido con un cliente sin mods
  contra TF Client 1.3.204: «This server has mods that require Forge to be installed on the client», por 16 canales
  de TF Client. Para que entren jugadores de Majestic hace falta un servidor solo de plugins (Paper 26.3, con ViaVersion
  para las versiones anteriores).

## Majestic Launcher: la interfaz nueva (1 dic 2026)

El launcher abre con la interfaz de **Majestic Launcher** (el diseño aprobado por el dueño, paleta «Oro real»), en
`launcher/src/majestic/`. Se pone encima del launcher de Majestic y usa su mismo estado: iniciar sesión con
Microsoft, preparar el juego, JUGAR, el registro de la partida y los ajustes son los de siempre.

| Archivo | Qué es |
|---|---|
| `majestic/mod.rs` | Las pantallas, su estado y lo que se pide a internet (cada minuto el servidor; la tienda y Modrinth al abrirlas) |
| `majestic/estilo.rs` | Colores, letras (Figtree y Unbounded), botones en píldora con contorno y canto, marcos con esquinas doradas, títulos con rombo |
| `majestic/nav.rs`, `dock.rs` | La barra de arriba (hace de barra de título) y la de juego de abajo con JUGAR |
| `majestic/fondo.rs` | El paisaje de Navidad y su nieve, dibujados por `window_root::Backdrop` (aparte, para que la nieve no redibuje el launcher) |
| `majestic/inicio.rs`, `servidor.rs`, `skins.rs`, `mods.rs`, `tienda.rs`, `consola.rs`, `instalaciones.rs`, `ajustes.rs`, `acceso.rs` | Las pantallas |
| `majestic/web.rs` | Lo que se lee de la web (`/api/config`, `/api/status`, `/api/products`) y de Modrinth |
| `assets/majestic/` | Imágenes, iconos de línea y las letras (licencia SIL OFL 1.1 en `fuentes/OFL-*.txt`) |

- **Datos de verdad:** la IP y quién juega salen de la web; las crates y rangos, de su tienda (Comprar abre la compra
  en la web: `tienda.html?buy=<id>`); los shaders y paquetes, de Modrinth (Instalar baja el archivo a la carpeta de la
  instalación). «Aplicar a mi cuenta» cambia la skin de la cuenta de Minecraft (`account::upload_skin`).
- **El juego** ya no sale de `Gato007-t/launch`: ver «El juego se compila aquí» abajo.
- `MAJESTIC_CLASICO=1` abre la interfaz de Majestic. Para capturas: `MAJESTIC_PAGINA=servidor|skins|mods|tienda|
  consola|instalaciones|ajustes`, `MAJESTIC_SIN_CUENTA=1` y `MAJESTIC_AJUSTES=0..3`. Detrás de un proxy con su
  propio certificado, `SSL_CERT_FILE` añade sus raíces.

## El juego se compila aquí (1 dic 2026, tarde)

Lo que pidió el dueño, literal: «tengo bugs con la 26.3 rust, pues se queda pegado al cargar el mundo, y otra cosa,
no quiero que el main menu diga rust edition si no Majestic Edition. Los shaders tampoco están funcionando, el
launcher no tiene soporte de mods hechos para rust por majestic tampoco, no me gusta el layout del launcher, majestic
launcher pues, arregla todo eso. Ah y la sesión de Microsoft se desincroniza al reiniciar el launcher pese a que tengo
sesión activa con mi cuenta en el launcher.»

**Cómo jugaba antes.** El launcher usa la misma carpeta de datos que el de Majestic (`%APPDATA%/majestic-launcher`):
veía las versiones del juego y la cuenta que el launcher de Majestic había dejado ahí. Nada de lo que cambiemos en el
juego le llega hasta que lo instale de las Releases de este repo.

| Qué | Dónde | Estado |
|---|---|---|
| Compilar el juego para Windows x64 y publicarlo como la Release `nightly` («Nightly <fecha> · <commit>», `majestic-windows-x64.zip` y `SHA256SUMS`) | `.github/workflows/juego-windows.yml` | Desde `main` publica; en otras ramas deja el zip en la ejecución |
| Los exportadores de Java, compilados en una máquina de GitHub con el 26.3 fijado, bajado de Mojang y comprobado por sha1 (solo salen nuestras clases) | `tools/ci/descargar_minecraft.py` | Probado aquí y en Actions (1 min) |
| El launcher busca el juego aquí | `backend::REPO` = `majestic_release_sign::MAJESTIC` (`Gato007-t/launch`) | Hecho |
| Sin clave de firma, el launcher instala nuestras builds por el SHA-256 de su propio `SHA256SUMS` (bajado por HTTPS de GitHub); Majestic y cualquier otro repo siguen necesitando firma | `majestic_release_sign::unsigned_sums_for`, `launcher/src/signed.rs` | Hecho, con pruebas |
| El menú principal dice «MAJESTIC EDITION» (rótulo redibujado con letras propias en los colores de la textura del jugador), «Majestic Edition 26.3» abajo a la izquierda y la ventana se llama «Majestic Edition» | `crates/majestic-client-render/src/title_edition.rs`, `title/draw.rs` | Probado contra la `edition.png` de 26.3 |
| Mods de Majestic: pestaña nueva en Mods y paquetes (lista, interruptor, Quitar, Añadir mod (.hmod), Abrir la carpeta) | `launcher/src/majestic/mods_majestic.rs` | Contenido y WebAssembly; los nativos se rechazan (ver abajo) |
| Shaders: solo los de Iris/OptiFine, instalados con el instalador del launcher (versión con ese cargador, SHA-512 comprobado, `mod-browser.json`) y activados (`pickedShaderPack:` en `majestic-graphics.txt`) | `launcher/src/majestic/mods.rs` | Probado: Complementary Reimagined se instala, se activa y el juego lo carga |
| Sesión de Microsoft | `launcher/majestic-msa-client-id.txt`, `account::client_id` | Falta la app de Azure (abajo) |
| La ventana cabe en la pantalla: como mucho el 94 % del área útil (antes 1280×800 fijo, mínimo 1120×700, y en un portátil 1080p al 150 % la barra de JUGAR quedaba bajo la barra de tareas); se encoge hasta 960×600 | `launcher/src/startup.rs` | Visto en 1280×720 |

**Probado en el contenedor** (Mesa por software, sin pantalla): el juego (`cargo build --profile fast -p
majestic-official`) crea un mundo nuevo y dibuja 1510 fotogramas con 117 chunks (la prueba de humo de Majestic); con
Complementary Reimagined elegido construye sus programas y dibuja el mundo. Con Mesa por software, los programas de
lo translúcido de Complementary se saltan («Rgba8Snorm is not blendable»): es del driver por software; en gráficas de
verdad ese formato admite mezcla (`pack_post.rs` ya lo pregunta). `gbuffers_line` (el contorno del bloque
señalado) se saltaba porque Complementary lee `vaPosition` y `vaNormal` sin declararlas, como deja Iris: ahora el
traductor las declara (`translate::with_core_inputs`) y el contorno se dibuja con el shader.

**Lo que no se pudo cerrar aquí y por qué:**

- **Sesión de Microsoft.** El `.exe` se compilaba con `MAJESTIC_MSA_CLIENT_ID` vacía (medido en el registro de la
  ejecución 46561023957): sin app, el launcher no puede renovar el token de Minecraft (dura 24 h). La cuenta que se ve
  es la que dejó el launcher de Majestic con su propia app; cuando su token caduca, el juego abre sin sesión. Usar la
  app de Majestic está prohibido (`docs/forking.md`). Hace falta: (1) registrar una app en portal.azure.com (cuentas
  personales, «Allow public client flows: Yes»), (2) pedir a Mojang que la apruebe (https://aka.ms/mce-reviewappid;
  días o semanas) y (3) poner su ID en `launcher/majestic-msa-client-id.txt` (lo puede hacer cualquiera con push) o
  en la variable `MAJESTIC_MSA_CLIENT_ID` (solo el dueño del repo). Luego, iniciar sesión otra vez una vez. Hasta
  entonces la barra de abajo dice «Sesión sin renovar» y Ajustes > Cuenta lo explica.
- **Firma de las builds.** Para firmar como Majestic: `majestic-release-sign keygen`, la clave privada en el secreto
  `MAJESTIC_RELEASE_KEY` (solo el dueño del repo puede añadir secretos) y la pública en
  `crates/majestic-release-sign/majestic-release-keys.txt`. Desde ese commit, el launcher solo instala builds firmadas.
- **Mods nativos.** Necesitan el SDK de cada build del juego (`sdk-<commit>`, `.github-majestic/workflows/sdk-publish.yml`)
  y Rust en el PC del jugador. El registro de Majestic (`gato007-t.github.io/majestic-mods`) da 404.
- **El servidor.** Majestic Edition es un cliente de 26.3 y el servidor de Tierras Fantásticas es Mohist 1.20.1 con
  TF Client (mods de Forge): no puede entrar. La pantalla Servidor del launcher habla de un servidor 26.3 que aún no existe.
- **Mojang volvió a publicar el `26.3.json`** después del cierre de Majestic (sha1 `754b6bcf…`: cambia `lwjgl-freetype` a
  `3.4.3-mojang-2.15.0` y el índice de recursos). El preparador solo acepta los que lista `research-lock.json`; el
  launcher baja el fijado por su sha1, así que JUGAR funciona, pero preparar a mano desde un launcher oficial
  actualizado lo rechaza.

## Shaders y rótulo (1 dic 2026, noche)

Lo que pidió el dueño, literal: «me van horrible los shaders [...] unos ni se ponen», «el photon, eclipse,
complementary unbound y reimagined, bsl classic, solas, etc.», «tengo una RTX 4070 [...] quiero un trabajo
impecable, y las letras mejóralas más las de majestic edition, se ven cutres y pequeñas».

- **«Ni los reconoce» era la versión vieja.** Con la Nightly de este repo cargan y dibujan el mundo los 11
  probados (Mesa por software, mundo nuevo, 120 fotogramas): Photon 1.4, Eclipse 1.0, Complementary Unbound y
  Reimagined r5.10, BSL 10.1.8, Solas 3.9, Sildur's Vibrant 2.02, MakeUp Ultra Fast 9.6b, Bliss 2.1.2,
  Rethinking Voxels r0.1-beta9 y Super Duper Vanilla 1.3.8. El que vea «RUST EDITION» en el menú juega la de
  Majestic: hay que bajar MajesticLauncher.exe y pulsar JUGAR.
- **Lo que les faltaba**, arreglado:
  - `lightningBoltPosition` (el rayo de las tormentas, que Photon, Complementary y Super Duper Vanilla usan para
    iluminar): ahora es el rayo más cercano respecto a la cámara, con w 1 (`PackInputs::lightning_bolt`).
  - Mezclar en un búfer SNORM: se preguntaba a la tabla de wgpu, no a la gráfica; con un driver que no puede,
    el programa entero se rechazaba (lo translúcido de Complementary y las entidades de Rethinking Voxels). Ahora
    se pregunta a la gráfica (`Gpu::snorm_blends`) y, si no puede, ese búfer se escribe sin mezcla.
  - `gbuffers_line` (antes, `with_core_inputs`).
- **Los packs toman su camino de Iris** desde el 2 dic (abajo, «Iris y la luz de colores»). Antes Majestic no
  definía `IS_IRIS` (OQ-2 de su sala limpia) y Complementary tapaba la pantalla con su error de la luz de colores.
- **Lo que no es un fallo:** `heavyFog`, `velocity` (de otros mods) y `dh*` (Distant Horizons) leen su valor por
  defecto, como en Iris sin esos mods; `is_alive` (Bliss) tampoco lo da Iris.
- **Rendimiento:** aquí no hay gráfica (Mesa en la CPU), así que no se puede medir lo de una RTX 4070. El coste de
  un shader es sobre todo su cálculo en la gráfica, igual en OpenGL que en Vulkan/DX12; lo que cambia la API es
  el gasto de la CPU. Para optimizar hacen falta números de su PC: `MAJESTIC_SHADER_PACK_TIMING` mide cada pase.
- **Rótulo:** sprite propio `majestic/majestic_edition` (176×22 de interfaz), letras en rejilla de píxeles,
  doradas, con relieve (`title_edition.rs`).

## «No me deja ni siquiera jugar» (2 dic 2026)

El dueño mandó una captura con la barra roja «No se pudo abrir el juego: Playing offline: This build of the
launcher has no Microsoft sign-in (MAJESTIC_MSA_CLIENT_ID), so it can't start the game.»

- **El juego sí abre sin la sesión.** Sin la app de Microsoft (`NOT_CONFIGURED`) la sesión guardada no se renueva
  y el launcher juega sin ella (`developer_play::handle_game_session`, «Still play, offline, and say why»). Lo
  probado aquí: un launcher con una cuenta guardada que tiene el juego y una sesión vieja, sin app de Microsoft,
  pulsa JUGAR y el juego abre en «Majestic Edition»; la barra de abajo dice JUGANDO.
- **Lo que confundía era la barra:** `majestic_error` ponía «No se pudo abrir el juego:» delante de todo, también
  de ese aviso. Ahora (`majestic/avisos.rs`) los avisos que dejan jugar salen en ámbar y en español («Juegas sin
  conexión. El launcher aún no puede renovar tu sesión de Microsoft…») mientras se juega; los errores, en rojo.
- **Un cierre de golpe no se veía** en la interfaz de Majestic (la de Majestic tiene `crash_notice`): ahora una
  tarjeta «El juego se cerró de golpe» con el motivo, «Ver el informe», «Copiar el informe» y los registros.
  Probado tumbando el juego a propósito.
- **`juego-windows.yml` abre el juego antes de publicar:** prepara Minecraft 26.3 en la máquina de Windows de
  GitHub y abre un mundo nuevo 300 fotogramas con DirectX 12 por software (WARP). Si se cae, no se publica.
- Los servidores online siguen necesitando la sesión: eso solo lo arregla la app de Azure (arriba).

## Iris y la luz de colores (2 dic 2026)

El dueño, literal: «ese error grande en pantalla.. es una limitante enorme, como nuestro launcher será privado
podemos meter iris y dar los créditos como se deben». Iris es un mod de Java y no corre en este juego; lo que se hizo:

- **El juego dice que es compatible con Iris** (`majestic-shaders/src/macros.rs`): `IS_IRIS`, `IRIS_VERSION` 11107
  e `IRIS_FEATURE_*` solo de lo que el cargador tiene (imágenes propias, compute, SSBO...). Créditos en
  `THIRD_PARTY_NOTICES.md`; ningún código de Iris. La regla OQ-2 de Majestic queda anotada como revocada en
  `docs/cleanroom/README.md`.
- **Faltaban los ids de bloque con 128 MB de almacenamiento** (`gfx/flat.rs`): los dibujos «flat», que son los que
  dan `mc_Entity` y `at_midBlock` a los packs, pedían 256 MB de enlace de almacenamiento. DirectX 12 y Mesa dan
  128 MB: ahí los packs veían `mc_Entity` -1 (sin plantas que se mueven, sin bloques que brillan, sin luz de
  colores). Las páginas del arena ya se ajustan al límite del dispositivo; ahora basta con 128 MB.
- **Probado** (Mesa por software): Complementary Unbound con `COLORED_LIGHTING=256`, de noche, con una antorcha de
  redstone, un farol de almas y una luz de rana: el suelo sale rojo (97/37/47) junto a la antorcha y cian
  (69/134/141) junto al farol; sin la opción, gris. Su imagen `voxel_img` pasó de 0 a 199 vóxeles escritos
  (`MAJESTIC_SHADER_PACK_DUMP=voxel_img`). Un pack de sonda comprobó `mc_Entity`, `at_midBlock`, `gl_VertexID` y
  `renderStage` en la pasada de sombras y en la de terreno.
- **El césped de BSL** se mueve y no se despega del suelo; con pocos FPS su TAA lo emborrona. Falta que el dueño diga
  qué error ve.

## Ajustes de gráficos, generación de fotogramas con shaders y DLSS (2 dic 2026, tarde)

El dueño, literal: «necesito que mejores esa interfaz de ajustes [...] el apartado de gráficos que tiene una GUI
confusa con los shaders [...] el fondo más oscuro», «DLSS [...] compatible con shaders [...] frame gen con todas las
tarjetas que lo admitan [...] no quiero algo falso vende humo, quiero algo real», y que la compilación vaya al final.

- **Ajustes (rework):** las páginas de ajustes de Majestic toman el aspecto de Majestic Launcher (`majestic_look.rs`:
  azul noche `#070b14`, oro `#e8c36a`, el botón principal en oro con letra oscura `on_face`), el fondo mucho más
  tapado (`veil_alpha` 205, `glass_alpha` 228 en vez de 77 y 118) y «Majestic» en la cabecera (`MenuStyle::brand`).
  En Shaders, la fila dice el shader en uso («Shader: BSL_v10.1.8...») y la lista tiene arriba «En uso» con
  «Ajustes de BSL...» (antes solo un paginador pequeño). La fila de la API dice «Auto (Vulkan)» y su texto, cuál está
  en uso y que el cambio se aplica al reiniciar (`EffectiveOutput::backend`). Shadow Cache avisa que las sombras de
  las plantas con viento van a saltos con él.
- **Generación de fotogramas (FSR 3.1) con shaders:** antes se apagaba con un pack `shaders/`. Ahora el `final` del
  pack dibuja en el mundo de la generación, su `depthtex0` se pasa a la profundidad de Majestic
  (`FrameGen::pack_depth`: filas de GL y profundidad invertida) y el fotograma inventado sigue a la cámara igual que
  sin pack. Funciona en cualquier tarjeta.
- **DLSS de verdad** (`gfx/dlss.rs`, feature `dlss`): NGX de NVIDIA con `nvngx_dlss.dll` por `dlss_wgpu` 6.0.1, en
  Vulkan y una GeForce RTX. Ajuste nuevo «Upscaler: TAA / NVIDIA DLSS» (`upscaler:dlss`); «Upscaling» elige su modo
  (Native es DLAA). Al elegirlo hay que reiniciar: la instancia y el dispositivo de Vulkan se abren con las
  extensiones de NGX. Sin shaders sustituye la resolución del TAA (misma vibración Halton, vectores de movimiento de
  la cámara desde la profundidad). Con shaders, el pack dibuja a la resolución reducida (su `final` incluido) y DLSS
  sube su imagen con su profundidad (sin vibración: el pack no la recibe). El trabajo de NGX va en su propio
  búfer de órdenes, enviado justo después del del mundo (`Renderer::dlss_pending`). El CI baja el SDK v310.9.1 y
  las cabeceras de Vulkan, compila con `--features majestic-client-render/dlss` y mete `nvngx_dlss.dll`, su licencia
  y `packaging/windows/DLSS-NOTICE.txt` junto al juego. Aquí no hay tarjeta NVIDIA: compila contra el SDK real
  (`cargo check --features dlss` con `DLSS_SDK`, `VULKAN_SDK`, `LIBCLANG_PATH`), pero la prueba en una RTX la hace el
  dueño. Si la imagen tiembla en vez de asentarse, `MAJESTIC_DLSS_JITTER=x|y|xy` invierte el signo de la vibración.
- **La generación de fotogramas de NVIDIA (DLSS-G)** llegó después, por Streamline: ver la sección siguiente.
- `bindgen` de `dlss_wgpu` necesita `prettyplease` 0.3 (sobre syn 3); el espacio usa 0.2: la dependencia opcional
  `prettyplease = "0.3"` del feature `dlss` y el lock lo resuelven.

## DLSS Frame Generation de NVIDIA, x2 / x3 / x4 (2 dic 2026, noche)

El dueño, literal: «Hora de que implementes el frame gen de verdad de nvidia el x2 x3 x4, vamos paso a paso,
adelante, no pongas peros wey.»

- **Ajuste:** «Frame Generation: Off / FSR 3.1 / DLSS x2 / DLSS x3 / DLSS x4» (`frameGeneration:dlss-x2|x3|x4`,
  `FrameGeneration::dlss_generated`: 1, 2 o 3 fotogramas inventados por cada real). Arranca con el juego, en Vulkan
  (como DLSS). El driver dice cuántos puede (`numFramesToGenerateMax`): una RTX 40 hace x2, una RTX 50 hasta x4; si
  se pide más de lo que puede, va al máximo y el texto del ajuste lo dice. Entre Off y x2/x3/x4 se cambia en vivo si
  arrancó con DLSS. Mientras corre, el VSync queda apagado (DLSS-G en Vulkan no lo admite; `set_present_mode`).
- **Streamline 2.14.16** (`crates/majestic-streamline`, el único sitio con `unsafe`): carga `sl.interposer.dll` de la
  carpeta del juego, `slInit` antes de Vulkan (DLSS-G, Reflex y PCL), y la instancia de Vulkan de wgpu se crea con el
  `vkGetInstanceProcAddr` del interposer (`Instance::from_raw`), así su `vkCreateDevice` añade las extensiones y la
  cola de flujo óptico y su `vkQueuePresentKHR` muestra los fotogramas inventados. Las estructuras de las cabeceras
  están copiadas campo a campo y sus tamaños se comprueban al compilar (`abi.rs`, medidos con clang).
- **Cada fotograma** (`gfx/dlss_g.rs`): token de fotograma, el sueño de Reflex y los marcadores de PC Latency
  (simulación, envío, presentación; el envío y la presentación van en el hilo principal mientras DLSS-G existe); una
  pasada que escribe los vectores de movimiento de la cámara y la profundidad desde la del mundo (la de Majestic o el
  `depthtex0` de un pack `shaders/`, igual que FSR); la copia del mundo sin mano ni HUD (HUD-less, para que el HUD no
  se deforme; no con HDR); las constantes de la cámara y las etiquetas válidas hasta la presentación.
- **Con DLSS a la vez:** la instancia de Streamline sirve también al DLSS de reescalado (`dlss::instance_shared`).
- **El CI** baja `streamline-sdk-v2.14.16.zip` de la Release de NVIDIA, comprueba su sha256
  (`32041e51…956b`) y mete junto al juego las 7 DLL firmadas, sus licencias y `packaging/windows/DLSS-G-NOTICE.txt`.
- **Arreglo tras la primera prueba del dueño (RTX 4070 Laptop):** ni DLSS ni DLSS-G se encendían. El primer
  dispositivo lo abre la pantalla de carga con `Graphics::default()` y todos los renderers después lo conservan,
  así que el deseo de NVIDIA salía de los ajustes por defecto. Ahora el juego lo fija con los ajustes guardados
  antes de abrirlo (`gfx::want_nvidia`, donde `game.rs` lee los ajustes al arrancar: vale con ventana y sin
  ella). Con DLSS-G en marcha, F3 dice también los fps
  que llegan a la pantalla («(112 fps DLSS x2)») y el ajuste solo ofrece los multiplicadores que la GPU hace.
- **Segunda prueba del dueño (funciona: «120 fps (239 fps DLSS x2)»):** DLSS se veía borroso de lejos con shaders.
  Con un pack `shaders/` DLSS no recibía vibración subpíxel (solo estiraba la imagen pequeña): ahora la proyección
  del pack (`gbufferProjection`, con lo que dibuja) lleva la vibración Halton de DLSS (`Dlss::pack_jitter`,
  `PackPost::set_jitter`) y DLSS y DLSS-G la reciben. Las texturas de bloques llevan el sesgo de mip que pide
  NVIDIA (`log2(render/salida) - 1`, Quality ≈ -1,58): parche propio en `third_party/wgpu-hal` para los samplers
  con etiqueta ` [material]` (`set_material_mip_bias`, `Renderer::set_upscaler`). La salida de DLSS pasa por el
  afilado de «Upscaling Sharpness». F3 dice «(239 on screen, DLSS x2)»: el primer número son los fotogramas que
  hace el juego (lo que se siente al mover el ratón), el segundo los que llegan a la pantalla.
- **No hay tope de 240 fps** (F3: «T: inf (immediate)»). Corrección del dueño (3 dic): su pantalla va sin VSync de la
  tarjeta y con DLSS x2 de NVIDIA ha visto 300–330 en pantalla (178 reales con Reflex). Los fps reales y los de
  pantalla cambian siempre; no hay que limitar nada a los Hz de la pantalla.
- **Lo que no se pudo probar aquí:** no hay tarjeta NVIDIA ni Windows. Si no arranca, el log del juego dice por qué
  (`target: streamline` trae el log de NVIDIA). Si el HUD tiembla o la imagen se arrastra, los vectores o la capa del
  HUD-less son lo primero a mirar.

## Shaders pesados y los del launcher (2 dic 2026, noche)

El dueño: «hay otros shaders pesados que no me deja probarlos [...] Nostalgia, SEUS Renewed, SEUS PTGI HRR 3 [...] el
Kappa tampoco [...] me faltó el Super Duper Vanilla [...] pon todos esos shaders a descargar en el launcher».

- **Nostalgia 5.1 y SEUS Renewed 1.0.1** cargan y se ven bien aquí (22 y 8 programas). **Kappa 5.3**: 31 programas
  sin errores. **Super Duper Vanilla 1.3.9** (la de Modrinth ya es para 26.3).
- **SEUS PTGI HRR 3**: `ivec2 v=ivec2(...),s=ivec2(...);` sin espacio tras la coma: al partir la declaración el
  tipo se pegaba al nombre (`ivec2s`; `translate/scan.rs`, ahora con espacio). Y `J*=1.2,UnderwaterFog(J),J/=1.2;`:
  una llamada `void` en el operador coma, que naga rechazaba (`third_party/naga`, `front/glsl/context.rs`).
- **Eclipse (zip de GitHub)**: su carpeta `shaders` va dentro de otra; Iris la busca dentro y ahora nosotros también
  (`pack.rs`, `shaders_folder`, y la lista de packs). Sus entidades y bloques leen `mc_chunkFade` (Iris): fuera del
  terreno vale 1. Su terreno usa teselación, que wgpu no tiene, pero el pack la apaga él mismo donde no la hay
  (`iext.tessellation.gbuffers_terrain=false`, también `iext.geometry.*`): ahora se respeta (`post.rs`, `stage_off`) y
  el terreno se dibuja sin ella; se ve bien. El «Eclipse» de Modrinth es otro pack (EclipseLite rehecho): fuera de la
  lista de probados; el de verdad (un edit de Bliss, derechos reservados) se baja de su GitHub.
- **Launcher, pestaña Shaders**: primero los 13 probados (`web::SHADERS_PROBADOS`, con sello «Probado»), después lo
  más descargado. SEUS no está en Modrinth y su licencia no deja repartirlo: tarjeta con su web y la carpeta.

## Generación de fotogramas experimental x3, x4, x5 en NVIDIA (3 dic 2026)

El dueño: «podemos poner x3, x4 hasta x5 experimentales, pero bien hechos [...] solo para la gráfica de nvidia [...]
que vaya hermoso el juego sin tirones [...] que de verdad se inyecten».

- DLSS-G en una RTX 40 se queda en x2 (lo limita el driver de NVIDIA; x3/x4 son de las RTX 50), y no se puede apilar
  otro generador encima del suyo dentro del juego: sus fotogramas se hacen en el driver al presentar. Así que x3, x4 y
  x5 los hace el generador propio de Majestic (la interpolación de FSR 3.1) en los núcleos de la GPU, en vez de DLSS-G.
- `interpolation.wgsl`: el fotograma hecho ya no está fijo en la mitad (`params.t`; hacia el anterior `2t` del vector
  guardado, hacia el actual `2(1-t)`; en 0,5 es FSR tal cual). `dispatch_times` hace varios en un despacho (un juego de
  parámetros por fotograma, `MAX_MADE` = 4) y lo que no depende de `t` una sola vez. Prueba:
  `makes_frames_at_a_quarter_half_and_three_quarters_of_the_turn`.
- `frame_gen.rs`: multiplicador 2..5, cada fotograma hecho con su mano y HUD encima (y HDR igual que el real), el hilo
  de presentación los reparte a partes iguales del intervalo con espera precisa (sueño y giro el último milisegundo).
- Ajuste «Frame Generation»: `x3 (Experimental)`, `x4`, `x5` (`boost-x3..5`), solo con GPU NVIDIA (en otra se queda en
  el x2 de FSR; `MAJESTIC_FRAMEGEN_ANY_GPU=1` lo deja probar en cualquiera). `majestic-ctl stats` da
  `frame_generation_shown_per_real` (aquí: 4,0 con x4, 2,0 con x2). F3: «(N on screen, x4 experimental)».

## Híbrido: DLSS x2 de NVIDIA + fotogramas de Majestic a la vez, x4 a x10 (3 dic 2026)

El dueño: «que de base mi frame gen x2 y al mismo tiempo inyectar más con nuestro motor experimental [...] le mandamos
frame real, nvidia regresa el suyo y le inyectamos el extra nuestro motor [...] un trabajo impecable». Luego: «Agrega
un x8» y «el que sigue después de x8».

- Cómo: Majestic presenta 2 a 5 fotogramas por cada real (sus hechos y el real), cada uno es un present para DLSS-G con
  su propio token de Streamline, y DLSS-G hace uno suyo antes de cada present. Total = 2 × presents: `DLSS x4/x6/x8/x10
  (Experimental)` (`dlss-boost-x4..x10`, `FrameGeneration::hybrid`). Siempre par: un x5 haría que DLSS se saltara uno
  de vez en cuando (tirones). Los x3/x4/x5 sin NVIDIA-G se quedan para quien no tiene una RTX 40.
- `dlss_g.rs`, `hand_over_hybrid`: un token por present (el del principio del frame para el primero, Reflex duerme una
  vez por frame real), cada uno con su cámara a (k+1)/n del camino entre el frame anterior y este (`present_camera`:
  posición en línea, giro por el arco corto), sus constantes, su profundidad, sus vectores y su color sin HUD. El hilo
  de presentación de `frame_gen.rs` pone `PresentStart`/`PresentEnd` de cada token alrededor de su present
  (`PresentHook`); `RenderSubmitEnd` de todos tras el submit; el siguiente frame toma token al entregar (`handed_over`).
  Tres juegos de texturas (`SLOTS`) porque el hilo presenta hasta dos frames por detrás del que se dibuja.
- Profundidad y vectores propios de cada fotograma hecho (`frame_gen/present_inputs.rs`): la profundidad del real se
  reproyecta a la cámara de ese present (gana el más cercano; un hueco con los dos lados llenos es la superficie, uno
  junto a un borde es el fondo, lo más lejano a 16 px), sin el jitter, y el vector va al present anterior. El del real
  va desde el último hecho. Exacto para el mundo; los mobs que se mueven solos llevan el de la cámara (como en el x2
  normal) y los sigue el flujo óptico de NVIDIA. Prueba en GPU: `a_made_frame_gets_its_own_depth_and_motion` (caja
  delante de una pared, la cámara de lado: cada cosa su profundidad y su movimiento, y el hueco que deja la caja es
  pared). `the_hybrid_s_presents_add_up_to_the_real_frame_s_motion`: los pasos encadenados dan el del frame real.
- Sin DLSS-G corriendo (otra GPU, sin Streamline) el híbrido corre solo con los fotogramas de Majestic. F3:
  «(N on screen, DLSS x2 + Majestic xM = xT experimental)»; `frame_generation_shown_per_real` multiplica los dos.
- No probado aquí con NVIDIA (no hay en el contenedor): lo prueba el dueño en su 4070.

- **Perfiles de shaders (Eclipse se quedaba en «Personalizado»)**: sus perfiles escriben `SCALE_FACTOR=0.7` donde la
  opción lista `0.70` (y `shadowMapResolution:3172`, que no lista): se comparaba como texto, el valor se tiraba y el
  perfil nunca casaba, así que «siguiente perfil» volvía al primero. Ahora toma la forma de la opción y, si no está,
  el número más cercano (`screens.rs`, `listed_value`).

## SEUS (y los demás con TAA propio) parpadeaban con DLSS (3 dic 2026)

El dueño: «los seus te dije que van mierda no es por rendimiento, es visualmente parpadea y toda la mierda».

- Sin DLSS, SEUS PTGI se asienta bien: exportado a 60 fps fijos (`majestic-ctl export`), la imagen queda quieta (de un
  fotograma al siguiente cambia ~1,4 de 255 de media). El parpadeo en lavapipe era de los pocos fps: el TAA de SEUS pesa
  el fotograma nuevo según `frameTime`. La cadena del pack (ping-pong de buffers, `colortex6` sin borrar) está bien.
- Con DLSS: SEUS (y casi todos: Photon, BSL, Complementary, Bliss, Kappa, Nostalgia, Solas, Sildur's, MakeUp,
  Eclipse, SDV) ya meten su propio jitter en el vertex del terreno para su TAA. Encima le poníamos el jitter de DLSS
  (`Dlss::pack_jitter`) en `gbufferProjection`. Dos jitter: el TAA del pack reproyectaba su historia con el nuestro
  de por medio, y DLSS recibía la imagen ya asentada del TAA diciéndole que estaba movida medio píxel, así que la
  movía cada fotograma (parpadeo y emborronado; lo de Eclipse también).
- Ahora `Post::jitters` (`majestic-shaders/src/jitter.rs`) mira si el vertex de los programas del mundo lee
  `frameCounter`, directo o por un uniform del pack que sale de él (`framemod8`, `frameMod`, `taa_offset` por
  variables, `Custom::following`). Solo cuenta lo que el shader usa de verdad (naga `compact`: el front de GLSL hace una
  expresión por cada miembro del bloque aunque no se lea). Si el pack se mueve solo, DLSS no añade jitter
  (`Dlss::no_pack_jitter`). Los 19 packs del scratchpad: sí todos menos los vacíos (`real_packs_read` lo imprime).
- No probado con NVIDIA aquí: si con DLSS apagado SEUS aún parpadea al dueño, es otra cosa (que lo diga).

## Lo experimental aparte, x6/x8/x10 y la mano con shaders (3 dic 2026, noche)

El dueño, con capturas y un vídeo: «el frame gen experimental fue un fracaso rotundo [...] no deben estar en las mismas
[opciones], debajo de la opción de frame gen [...] el apartado por separado del Frame gen experimental [...] parece que
me desactivas el frame gen de nvidia [...] peor de rendimiento y mi jugador desaparece y parpadea todo [...] cuando
pongo el x10 me baja a un x5 [...] lo mismo que con x8». Y: «no compiles hasta que tengas el arreglo y todo lo metas
de un solo». Y: «no te limites a que mi pantalla va a 240».

- **Opción aparte.** «Frame Generation» solo tiene Off, FSR 3.1 y DLSS x2/x3/x4 (`FrameGeneration::BASES`). Debajo,
  «Experimental Frame Generation» (`frameGenerationBoost`, `FrameGenerationBoost`): sobre FSR 3.1 da x3/x4/x5; sobre
  DLSS x2 da x4/x6/x8/x10 y **DLSS x2 sigue puesto** debajo. Con DLSS x3/x4 u Off no se puede (fila bloqueada), y solo
  en NVIDIA (`experimental_frame_generation_offered`). Los ajustes guardados de antes (`dlss-boost-x10`, `boost-x4`) se
  leen como base + experimental (`FrameGeneration::split`; prueba `the_experimental_boost_is_its_own_setting_over_frame_generation`).
  El renderer corre los dos juntos (`Graphics::frame_generation_mode`).
- **x10 que se quedaba en x5 (y x8 en x4).** F3 decía «x5 experimental»: era DLSS-G sin hacer los suyos
  (`num_frames_actually_presented` ≤ 1), solo los de Majestic. Antes se le daban a Streamline las constantes y las
  texturas de todos los presents del frame de golpe al entregarlo; con 4–6 presents por frame real, más los del frame
  anterior aún mostrándose, lo más probable (no se puede ver sin una NVIDIA) es que Streamline guarde pocas a la vez y
  las primeras se pisaran: DLSS-G no encontraba las de ese present y no generaba. Ahora cada present recibe su cámara y sus texturas en el hilo de presentación justo antes de su
  `PresentStart` (`hand_over_hybrid`, `set_present`, `OwnedTag`).
- **Nunca peor que DLSS x2.** Si aun así DLSS-G no muestra ninguno suyo 3 s seguidas con lo experimental
  (`watch_hybrid`), lo experimental se apaga solo y queda DLSS x2 como sin él (`DlssG::choose`); F3 añade
  «[experimental off: DLSS-G stopped under it]», el log dice por qué y la fila lo explica. Elegirlo otra vez lo reintenta.
- **La mano con shader packs** (desaparecía o se rompía en los fotogramas hechos): la mano de un pack está en la
  ventana de profundidad 0,4375–0,5625 (`pack_hand.rs`: escala z 0,125). Se movía con la cámara como si fuera el mundo.
  Ahora no lleva movimiento en la interpolación de Majestic (`is_pack_hand`, `interpolation.wgsl`), en las entradas de
  DLSS-G (`INPUTS_WGSL`) ni en la profundidad y vectores de cada present (`present_inputs.rs`). Pruebas en GPU:
  `a_shader_pack_s_hand_stays_still_as_the_camera_turns`, `a_shader_pack_s_hand_stays_on_screen_in_a_made_frame`.
- **Rendimiento:** cada present del híbrido es un fotograma de DLSS-G (x10 = 5 por cada real) y eso cuesta GPU; los fps
  reales bajan y los de pantalla suben. Sin tope a los Hz. No se pudo medir aquí (no hay NVIDIA): lo dice F3 en su PC.

## DLSS-G sin frenar el juego y el pasto de Eclipse (3 dic 2026, madrugada)

El dueño (Nightly e12f92c, RTX 4070 Laptop, 1080p): «los presets del shader eclipse [...] solo el recomendado high
funciona» y «los frames experimentales [...] me los baja a 30 40, el x2 nativo mio de nvidia me los baja a 140 150 [...]
cuando se ve que me da 1k de fps me los baja de golpe a 300 [...] algo está mal que se te está escapando».

- **Eclipse sin terreno en los presets con pasto** (HIGH_GRASS, ALTERNATE_HIGH_GRASS, VERY_HIGH, ULTRA: llevan
  `SHADER_GRASS_SETTING`). Su `gbuffers_terrain` usa teselación (y geometría), que Majestic no tiene: el programa se
  saltaba y el terreno salía con `gbuffers_textured_lit`. Eclipse trae su propio camino para cargadores sin teselación
  detrás de `MC_OS_MAC_VK` (sus `shaders.properties` apagan `iext.tessellation/geometry.gbuffers_terrain` y su
  `settings.glsl` hace `#undef SHADER_GRASS`). `read_properties` (`majestic-shaders/src/options.rs`) ahora, si un programa
  se quedaría con teselación, relee las propiedades con esa macro; si así la apaga, la define también para los
  programas (`NO_TESSELLATION_PATH`) y lo dice en el log. Comprobado con el zip real en los 11 presets: todos cargan su
  `gbuffers_terrain` y los de pasto además su rayo de faro. Prueba: `a_tessellated_preset_takes_the_packs_path_without_tessellation`.
- **Lo que se escapaba: DLSS-G bloqueaba nuestra cola de la GPU en cada present.** Streamline tiene
  `DLSSGOptions::queueParallelismMode`; estaba en el valor por defecto (`eBlockPresentingClientQueue`): tras cada
  present, la única cola de wgpu se queda parada hasta que DLSS-G termina su fotograma, así que el render del siguiente
  no se solapa nunca con el de NVIDIA. En el híbrido eso pasa en cada present (x10 = 5 veces por fotograma real). Ahora
  va `eBlockNoClientQueues` (solo Vulkan, como Majestic), y se cumple su regla: tras cada present, en el hilo que presenta,
  se lee `inputsProcessingCompletionFence` (`after_present`) y el siguiente fotograma que reusa esas texturas espera ese
  valor del semáforo de NVIDIA (`DlssG::begin`, `Session::wait_inputs`, `vkWaitSemaphores`, máx. 100 ms) antes de
  dibujar en ellas. Si el dispositivo no tiene `vkWaitSemaphores`, sigue como antes (el log lo dice al empezar).
- **El «1k» y el bajón de golpe a 300.** F3 multiplicaba por lo que DLSS-G dijo en una sola lectura por segundo (2),
  aunque estuviera tirando la mayoría de sus fotogramas. Ahora se cuenta present a present (`PresentCounts`,
  `shown_per_present`) y F3 da la media real («DLSS x1.6» si tira algunos). Y en vez de apagar lo experimental de golpe
  cuando DLSS-G no alcanza (menos de 1,75 suyos por present 3 s seguidas), **baja un escalón**: x10 → x8 → x6 → x4 → DLSS
  x2 solo (`FrameGeneration::hybrid_lower`, `watch_hybrid`). La fila lo muestra («x10 → x6») y F3 también.
- Lo que no cambia: con la GPU ya al 100 %, cada present del híbrido sigue siendo un fotograma de DLSS-G (NVIDIA no deja
  presentar sin generar mientras está encendido, y en una RTX 40 hace uno por present como mucho). Por eso los x8/x10
  sobre DLSS x2 bajan los fps reales; ahora deberían bajar bastante menos y nunca mostrar números falsos.

## Fuera lo experimental, el DLSS x2 de antes y los programas de los packs sin las guardas de wgpu (3 dic 2026, día)

El dueño, con capturas de x4/x6/x8/x10 (80/63/51/42 fps reales, 319–420 «en pantalla», pantalla de 240 Hz): «En vez de
mejorar solo lo empeoro todo [...] quitar los frames experimentales del todo ya que fueron un fracaso [...] regrésame la
potencia que tenía mi frame gen nativo». Y de los shaders: «optimizar [...] no cambiando como se ven si no como se
procesan para hacerlos más eficientes con el api vulkan». Antes del híbrido su DLSS x2 daba 178 reales con Reflex y
300–330 en pantalla; con el híbrido ya decía 140–150.

- **Lo que se le explicó (medido en sus capturas):** cada present extra del híbrido costaba ~4 ms por fotograma real
  (la mitad DLSS-G, que en una RTX 40 genera uno en cada present, la mitad nuestro). «En pantalla» eran presents de
  verdad (los de NVIDIA, contados por su driver), pero una pantalla de 240 Hz no enseña más de 240 imágenes enteras:
  lo experimental no le daba nada visible y le quitaba fotogramas reales. La generación de fotogramas nunca sube los
  reales; para eso, cada fotograma real tiene que costar menos.
- **Fuera todo lo experimental.** Sin el híbrido (x4–x10) ni los x3/x4/x5 de Majestic: Generación de fotogramas es Off,
  FSR 3.1 y DLSS x2/x3/x4. `dlss_g.rs`, `frame_gen.rs`, la interpolación, `majestic-streamline`, la fila, F3 y
  `majestic-ctl` vuelven a como estaban en 88a7bed (antes del híbrido): DLSS-G con su `queueParallelismMode` por defecto y
  sin esperar su semáforo. Se fue `frame_gen/present_inputs.rs`. Se quedan el arreglo de la mano con shaders (en la
  interpolación de FSR 3.1 y en las entradas de DLSS-G), el jitter de SEUS y el pasto de Eclipse. Un ajuste guardado
  viejo se lee como lo que corría debajo: `dlss-boost-x*` como DLSS x2, `boost-x*` como FSR 3.1.
- **Los programas del pack sin las guardas de wgpu** (`gfx/pack_post.rs` `program_module`). wgpu mete en todo shader que
  no es suyo: una pinza en cada índice de array, un contador en cada bucle (`force_loop_bounding`) y una comprobación en
  cada división entera; Iris (OpenGL) no tiene ninguna, y los packs están llenos de bucles (nubes, reflejos, sombras
  suaves) que se pagan en cada píxel. Ahora los programas del pack se crean con `create_shader_module_trusted` sin ellas
  (buffers e imágenes siguen con la robustez del driver). wgpu-hal solo quitaba las de índices en el camino directo de
  Vulkan: `third_party/wgpu-hal/src/vulkan/device.rs` quita también el contador de bucles y las de división, como ya hacía
  su camino por pipeline. Interruptor: Shader Packs → Built-in settings → «Pack Safety Checks» (`packShaderChecks`,
  apagado = sin guardas); al cambiarlo el pack se vuelve a cargar. No se ha medido en NVIDIA (no hay aquí): lo dice F3
  en su PC (grupo «shader pack», tiempo de GPU de cada programa).
- **Copias entre pasadas:** revisadas. Son las mismas que hace Iris (los buffers volteados de vuelta a su lado
  principal, depthtex1/2, shadowtex1) más las que wgpu exige (leer y escribir la misma textura en una pasada). Ninguna se
  puede quitar sin cambiar la imagen.
- **La caché de sombras ya existe** (Shader Packs → «Shadow Cache», apagada): reusa el mapa de sombras mientras nada
  cambia, pero su llave incluye el tick y que no haya entidades que den sombra, así que casi nunca acierta en juego.
  Pendiente si el dueño lo quiere: sombras del terreno cacheadas con las entidades encima cada fotograma.

## El composite de Complementary, sus reflejos a media resolución y F3 sin pasadas viejas (3 dic 2026, tarde)

El dueño mandó Photon en su PC (1080p, DLSS Calidad): sin generación 226 reales (CPU 3.6 ms, GPU 3.9 ms); con DLSS x2
145 reales y 295 en pantalla (DLSS-G cuesta ~2.5 ms por fotograma real). En su pantalla de 240 Hz, con Photon le va
mejor sin generación. Y de Complementary: «me van como que peor que antes [...] antes con frame gen llegaba arriba de 100».

- **El `composite` de Complementary se saltaba** con la luz de colores y los reflejos del mundo encendidos
  (`WORLD_SPACE_REFLECTIONS`, así lo tiene él): `worldSpaceRef.glsl` declara `faceData faceData = getFaceData(...)`, una
  variable con el nombre de su struct. GLSL deja que el nombre tape al tipo en su bloque; naga lo seguía leyendo como el
  tipo («Expected LeftParen, found Dot»). `translate/mod.rs` `shadowed_type`: cuando naga lo rechaza, la variable se
  renombra desde su nombre hasta el final de su bloque (la de un parámetro, hasta el final de su función), como el
  resto de arreglos guiados por el error. Con las dos Complementary r5.10 y esas opciones: 27 programas, 0 fallan
  (antes 3 `composite` saltados).
- **F3 enseñaba pasadas que ya no corren** («Menu blur 0.25 ms» jugando): `pack_timing.rs` nunca olvidaba una pasada.
  Ahora una pasada que no corre en un fotograma cronometrado cuenta como hueco; tras una ventana (15) sin correr, F3 ya
  no la enseña. La mediana es la de los fotogramas en que sí corrió.
- **Los reflejos de Complementary iban a resolución completa** («¿no revisaste el shader para ver qué podrías arreglar
  para que fuera más eficiente?»). Su `shaders.properties` pide `size.buffer.colortex1 = REFLECTION_RES REFLECTION_RES`
  (y colortex7), con `REFLECTION_RES` 0.5, una opción del pack: según el propio pack, Iris lo lee así desde la 1.7, y el
  `composite` (los reflejos del mundo, que solo escribe esos dos buffers) corre a media resolución, un cuarto de los
  píxeles. Nosotros solo expandíamos macros en `uniform.`, `variable.` e `image.`; el valor quedaba sin leer («not a
  buffer and a size», también en el log del dueño) y los buffers a tamaño completo. `properties.rs` expande también
  `size.buffer.` (prueba `buffer_sizes_expand_the_options_macros`). Medido aquí (lavapipe, la escena de la piscina con
  hierro, oro y diamante, ULTRA del dueño): `composite` 54 ms contra 212 ms a resolución completa, la imagen casi igual.
- Lo demás, medido por pasada con las opciones del dueño (ULTRA: luz de colores 256, reflejos del mundo, sombras a 224
  bloques): casi todo es del pack, como en Iris (el mapa de sombras con la voxelización, el relleno de la luz de colores
  en `shadowcomp`, el terreno, `composite1`); las pasadas de Majestic son ~2 %. Para más fps reales: bajar la luz de
  colores (128 son 8 veces menos vóxeles que 256) o apagar los reflejos del mundo.
- Falta: capturas de F3 del dueño con Complementary en esta build. Ojo: con el `composite` ya cargado, los reflejos del
  mundo corren de verdad y cuestan lo suyo (ahora a la resolución que pide el pack).

## VSync sin dejar la gráfica parada y DLSS en F3 (3 dic 2026, noche)

El dueño (RTX 4070 Laptop, 1080p, 240 Hz, DLSS Balanceado, Complementary ULTRA): sin generación 190 fps con «frame
5.3, cpu 3.4, gpu 4.7» (VSync, `fifo`); con DLSS x2 128 reales y 257 en pantalla. Pidió «optimiza al máximo [...] la
gráfica, shaders, DLSS [...] y estudia más a fondo cosas que se nos salten».

- **La gráfica se quedaba parada con VSync.** Si la GPU tarda 4.7 ms, el techo es 213 fps, y se veían 190: ~0.6 ms por
  fotograma sin trabajo. En Windows con FIFO, wgpu espera la imagen del swapchain en la CPU *dentro del acquire* (un
  fence, para el ritmo con el swapchain DXGI del driver), antes de grabar el fotograma; la imagen vuelve en un
  vblank, el fotograma se graba (3.4 ms) solo desde ahí y la GPU espera. Simulado con sus números: 200 fps así, 213
  dejando la espera para justo antes del envío. Cambio en `third_party/wgpu-hal` (`set_acquire_wait_at_submit`,
  `wait_for_acquired_image`): el acquire vuelve enseguida y la espera se hace antes del `submit`, fuera de los bloqueos
  de wgpu; la GPU nunca espera una imagen que tenga la pantalla. `gfx/vsync_pacing.rs` lo pide solo cuando la GPU es
  el lado lento (su tiempo, suavizado, ≥ 85 % de un refresco del monitor); si no, la espera sigue donde estaba.
- **Un fotograma como mucho esperando en la GPU** (Windows, Vulkan, VSync): tras presentar, la CPU espera a que la GPU
  acabe el fotograma anterior antes de leer la entrada del siguiente. Simulado: mismo fps y menos latencia (4.7 ms de
  GPU: 12.6 → 11.5 ms; 8 ms: 21.6 → 18.1 ms). Con DLSS-G no cambia nada: va sin VSync y lo marca Reflex.
- **DLSS en F3**: los comandos de NGX salen como «DLSS» entre las pasadas de Majestic (marca de tiempo al final del
  encoder de antes y al principio del de después). En su tarjeta, DLSS Balanceado con el modelo transformer (preset K,
  el de NVIDIA por defecto) debería salir ~1 ms: es casi todo lo que no es del pack. El modelo CNN (preset E) cuesta
  la mitad, pero NVIDIA lo da por obsoleto y se ve peor: no se tocó.
- Mirado y ya bien (como Iris): terreno sólido de delante hacia atrás, sin oclusión por GPU con pack, sin mezcla de
  más, formatos de los buffers, culling de sombras, programas sin las guardas de wgpu, copias entre pasadas. DLSS-G
  (~2.8 ms por fotograma real en su tarjeta) es lo normal según la tabla de NVIDIA (1.35 ms en una 4090).
- Falta: que el dueño mida con VSync sin generación (fps y F3 con «DLSS»).

## Shaders borrosos sin DLSS (3 dic 2026, noche)

El dueño: «sin el DLSS la imagen se ve algo borrosa, las hojas de los árboles, borroso todo cuando me movía [...] con
los shaders».

- **Por qué.** Con Reescalador TAA y Reescalado Equilibrado, un pack `shaders/` se dibujaba al 59 % de la ventana
  (1 / 1.7) y su `final` lo estiraba a la pantalla, sin nada que lo reconstruyera: el TAA de Majestic no corre bajo
  esos packs (como en Iris) y DLSS no estaba. El TAA del propio pack (Complementary lo tiene) solo suaviza, no sube
  la resolución: borroso, y más en las hojas y al moverse.
- **Arreglo.** El mundo de un pack `shaders/` solo se dibuja más pequeño cuando DLSS lo reconstruye (elegido y
  funcionando: `Renderer::dlss_runs`); si no, va al tamaño de la Escala de resolución, sin el Reescalado
  (`WorldPost::prepare`, su `dlss_pack`). Cubre también DLSS elegido en una tarjeta sin RTX, DLSS que se para a
  media partida y las versiones sin DLSS. Los packs nativos (API 0.2) no cambian: ahí el TAA de Majestic sí
  reconstruye.
- En Opciones → Gráficos, la fila Reescalado lo dice con un pack `shaders/` y sin DLSS funcionando.
- Con DLSS no cambia nada: el pack se dibuja a la proporción del Reescalado y DLSS rehace la pantalla.

## Siguiente paso

1. Si el juego se le cierra al dueño, la tarjeta nueva dice el motivo: con eso (o «Copiar el informe») se arregla.
2. La app de Azure y su aprobación de Mojang (arriba).
3. Lo que el dueño no quiera del layout (lo dirá él).

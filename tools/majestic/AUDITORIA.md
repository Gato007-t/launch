# Auditoría de Majestic: launcher, juego y rendimiento

Empezada el 24 dic 2026, por orden del dueño. Aquí está lo que pidió, el plan entero, lo encontrado (con su causa
y cómo se comprobó) y las reglas para las próximas veces. **Léelo antes de tocar el launcher, los gráficos o una
sincronización con Horizon**, y apunta aquí lo que hagas.

## Lo que pidió el dueño (literal)

> 1 El launcher a veces se frezea no carga bien el paquete, 2 no puedo instalar varias instancias no me deja, si
> quiero bajar a la anterior no me deja o instalar otra distinta, no tengo full configuracion sobre el launcher o
> juego no me deja ponerle presets de configuracion, toda la configuracion del juego necesito que haya una parte en
> el launcher para configurar mi juego, una configuracion global y una por instancia entendido? hasta para poner la
> ram, etc, full configurable todo, y que se apliquen correctamente las confirguraciones al entrar al juego. Hay
> varios bugs, cuando pongo MSAX4 me da lag horrible y si quito a otro esa mierda se queda como establecida y sigo
> lag, hay muchos errores, yo necesito que audites todo, el juego, todo […] con respecto a rendimiento necesito que
> lo revises todo de A a Z todo, necesito que le saquemos lo maximo al rust. Tambien no quiero que en el main menu
> diga NIgthly.. la version.. no quiero eso. Necesito que el launcher abra super rapido, sea super rapido en
> trancisiones, funciones, que no tenga bugs como esos a veces se queda pegado el launcher cuando le doy a preparar y
> jugar osea cuando actualiza automaticamente, no quiero que actualice autmaticamente quieor que salga un aviso de
> actualizacion disponible, la descripcion y eso de las notas del parche, sea cual sea […] full optimiza cada frame
> del juego, cada taza de refresco […] quiero verme completamente fluido el movimiento […] mira como puedes exprimir
> el maximo de cualquier componente de cualquier pc, revisa todo dlss, todo frame gen […] y a futuras acutalizaciones
> que hagan los de horuzon vas a comparar primero que es lo nbuevo, si nosotros ya lo tenemos y eso.

Su PC: portátil con GeForce RTX 4070, pantalla de 1080p a 240 Hz.

## Reglas que salen de ahí

1. **Nada se actualiza solo.** Ni el juego ni el launcher: aviso, notas del parche y un botón. Las versiones viejas
   no se borran solas.
2. **Cada versión lleva sus notas**, en español y para el jugador: `tools/majestic/novedades-juego.md` (el juego) y
   `launcher/NOVEDADES.md` (el launcher). Se cambian en el mismo commit que se publica; los workflows las ponen en la
   Release y el launcher las enseña. Todo lo que va antes de la primera raya (`---`) es lo que se ve.
3. **La versión que elige el jugador se queda fijada.** Se guardan las 8 últimas (`VERSIONS` en
   `launcher/src/dist/majestic.rs` y `podar_releases.py --conservar 8`, siempre iguales).
4. **Toda opción nueva del juego entra también en el launcher** (`launcher/src/ajustes_juego/catalogo.rs`), global y
   por instancia.
   La prueba `el_launcher_tiene_todas_las_opciones_de_majestic_edition` lee los archivos del juego y falla si aparece
   una que no está ni apuntada en su lista de excepciones (así salieron las de PvP, HUD, chat y pantalla dividida).
5. **Al sincronizar con Horizon, primero se compara**: qué trae de nuevo, si ya lo tenemos y cuál de los dos está
   mejor. Lo nuestro no se pierde (`LEEME.md`, «Cómo se sincroniza»).
6. **El rendimiento se mide**, antes y después, con las mismas escenas. Lo que solo se ha leído se dice así.

## El plan

| Nº | Parte | Estado |
|---|---|---|
| 1 | Launcher: no se congela al preparar, cancelar, descargar o cerrar | hecho, ver A |
| 2 | Launcher: instancias, versiones anteriores y otras | hecho, ver B |
| 3 | Launcher: configuración del juego global y por instancia, con perfiles y RAM | hecho, ver C |
| 4 | Launcher: aviso de actualización con las notas | hecho, ver D |
| 5 | Launcher: arranque y transiciones | hecho, ver E |
| 6 | Juego: MSAA 4x lento, y lento también al quitarlo | hecho, ver F |
| 7 | Juego: menú sin «Nightly» ni versión | hecho |
| 8 | Juego: valores de fábrica, tope de FPS, refresco, presentación y ritmo | en marcha, ver G |
| 9 | Juego: DLSS y Frame Generation | hecho, falta verlo en una RTX, ver H |
| 10 | Juego: shaders, FPS de antes y de ahora con los mismos packs | hecho sin gráfica, falta en una RTX, ver I |
| 11 | Juego: hilos, memoria, chunks, simulación | pendiente |
| 12 | Horizon: 107 parches, de `9f858b267568` a `ef925fa49302` | hecho, ver J |

## A. El launcher se quedaba pegado

- Al cerrar o soltar una preparación, la ventana esperaba hasta 2 segundos a que el otro proceso muriera
  (`Preparation::drop`). Ahora espera en su propio hilo y la siguiente preparación espera a la anterior.
- «Cancelar» marcaba la cancelación de otra descarga (la del Minecraft de Java): no paraba nada y dejaba canceladas las
  siguientes hasta reabrir el launcher. Ahora para la preparación entera, en cualquier paso.
- «Preparando…» no decía nada durante minutos: ahora dice el paso, el tiempo que lleva y la última línea.
- Leía del disco en cada dibujo (los paquetes de cada instancia, el tamaño de las carpetas): ahora en segundo plano.

## B. No dejaba volver a la versión anterior

- «Usar» solo cambiaba la versión elegida del launcher, y una instancia sin versión fijada usa siempre la más nueva
  instalada (`nightly::latest_for`): volvía sola a la última. Ahora la fija de verdad (`instances::use_version_for`).
- La lista solo enseñaba las instaladas, las viejas se borraban solas y las Releases guardaban 3. Ahora se ven las
  publicadas, con sus notas, y se guardan 8.
- La página «Instancias» crea, renombra, duplica, repara, borra y configura cada una.

## C. La configuración del juego

`launcher/src/ajustes_juego.rs` escribe `options.txt`, `horizon-graphics.txt` y `horizon-extras.txt` justo antes de
abrir el juego. Lo que se cambia dentro del juego vuelve a la configuración global (se compara cada ajuste con lo
último que escribió el launcher). Una prueba compara los presets del launcher con los del juego.

**Comprobado con el juego de verdad** (24 dic): `probar_perfiles.py` abre el juego con cada perfil de fábrica, y con
dos que llevan **todos** los ajustes cambiados, le hace guardar y compara clave por clave: los diez salen iguales.
El juego lee la carpeta desde la que se abre (`instances.rs`, `current_dir(&instance.home)`), no `HORIZON_HOME`.

Un jugador que nunca tocó estos ajustes recibe una vez los que dan fotogramas sin cambiar la imagen
(`perfiles::DE_ENTRADA`): GPU Culling automático, entidades y partículas tapadas en otro hilo, el mundo en varios
hilos cuando conviene, y sin el tope de 120 FPS.

**La primera vez en un ordenador flojo:** sin `options.txt`, el juego pone gráficos ligeros (sin tarjeta gráfica propia o
con 8 GB, el preset Performance; sin controlador o con una Intel muy vieja, Full Performance y el 75 % de resolución). El
launcher escribía ese archivo justo antes y se los quitaba. Ahora se lo dice (`HORIZON_FIRST_LAUNCH=1`) si el jugador no
ha elegido gráficos. Lo destapó el dueño al ver una captura más borrosa que otra: la prueba de los shaders también cayó ahí.

## D. Las actualizaciones

- El juego: `install_new_versions` y `prune_old_versions` apagados (una vez, `Settings::majestic_migrate`).
- El launcher nunca se había podido actualizar solo: buscaba versiones firmadas que este repositorio no tiene. Ahora
  compara su commit con el del título de la Release `majestic-launcher`, comprueba el SHA-256 y se cambia al pulsar.

## E. Arranque del launcher

- La primera escena del fondo se leía al dibujar por primera vez, con la ventana esperando: ahora se lee en otro hilo
  desde antes de abrirla (`fondo::adelantar`).
- Cómo se mide: `HORIZON_LAUNCHER_STEPS=1` escribe en la consola cuándo llega cada paso, y `horizon-launcher benchmark`
  lo abre varias veces, cambia de pantalla sin parar, deja una dibujándose y la deja quieta. `launcher-windows` lo hace
  en Windows en cada versión (paso «Medir el arranque»). Hasta el 24 dic no veía nuestra interfaz.
- Windows (la máquina de Actions, sin tarjeta gráfica, 24 dic): **165 ms** hasta el primer fotograma, 4 veces seguidas
  entre 161 y 170. 28 eran leer los ajustes y montar los comandos de consola, 62 abrir GPUI, 48 la ventana y 5 todo lo
  nuestro. Los comandos ya no se montan al abrirlo desde el icono (`cli::run`).
- Dibujar la pantalla más cargada (Juego) cuesta 5 ms de procesador por fotograma, sin optimizar nuestro código. Lo demás
  es la tarjeta gráfica, que aquí es por software.
- El `.exe` publicado se compila con ThinLTO y una unidad por crate (24 dic, `1e862447b`). Con eso y sin montar los
  comandos: **102 a 115 ms** hasta el primer fotograma, 4 veces, en la misma clase de máquina. Pesa lo mismo (91 MB,
  casi todo fondos, letras y Rust sin tabla de símbolos).
- Quieto gasta un 0,5 % de un núcleo (Inicio y Juego, 10 s): solo dibuja cuando algo cambia.
- La barra de arriba se reparte según el ancho (`majestic/barra.rs`, `reparto`): en ventanas pequeñas se salía.

## F. MSAA 4x

- Al quitar el suavizado, el reescalado se quedaba en «Nativo»: DLSS no volvía y el juego seguía dibujando todos los
  píxeles. Ahora recuerda el que había (`upscalingKept`).
- El descarte en la GPU automático se probaba con MSAA puesto, salía perdiendo (con MSAA no se puede usar) y se quedaba
  apagado hasta reiniciar. Ahora no se prueba mientras no cabe, y se vuelve a probar al quitarlo.
- MSAA 4x es caro de por sí: dibuja cuatro muestras por píxel y es incompatible con DLSS, los mesh shaders, el descarte
  en la GPU y el cielo diferido. El launcher lo dice al lado de la opción.

## G. Fotogramas y refresco (leído en el código, sin medir aún en una pantalla de 240 Hz)

- `maxFps` sale de fábrica en 120, como en Minecraft: la mitad de una pantalla de 240 Hz. Lo quita el launcher (C).
- VSync usa FIFO en Vulkan y deja como mucho un fotograma esperando en la GPU (`gfx/vsync_pacing.rs`).
- El limitador duerme con el temporizador de alta resolución de Windows y reparte los fotogramas en una rejilla fija.
- **Respuesta sin VSync:** con la gráfica al límite (lo normal con shaders) se guardaban dos fotogramas en cola mientras
  se hacía el siguiente: el ratón llegaba a la pantalla un fotograma más tarde (17 ms a 60 FPS) sin dar ni uno más.
  Ahora solo espera uno cuando la que frena es la gráfica, y dos cuando es el procesador (`gfx/vsync_pacing.rs`,
  `frames_ahead`). `HORIZON_FRAMES_AHEAD=2` deja lo de antes, para comparar. Con pruebas; la mejora está calculada, no
  medida en una pantalla.
- El hilo que dibuja va por delante de los de los chunks, y en un portátil con dos gráficas el juego elige la dedicada.
- Los trabajadores del mundo (generar, luz, mallas) usan solo los núcleos rápidos, uno menos de los que hay: en Windows
  los distingue el propio juego (`horizon-threads/src/lib.rs`, `performance_cores`).
- Windows ya da la velocidad máxima al juego que está delante: pedírsela aparte no cambia nada, y no se ha hecho.

## H. DLSS y Frame Generation

- **Fallo encontrado y arreglado:** DLSS y DLSS Frame Generation solo recibían el movimiento de la cámara. Lo que se
  mueve por su cuenta (mobs, jugadores, objetos) dejaba un rastro detrás, y los fotogramas generados lo ponían donde
  iba el mundo, no donde iba él. El motor ya calculaba ese movimiento (`motion_guide.rs`) para el FSR; ahora lo leen
  los dos (`gfx/dlss_motion.rs`), también con un paquete de shaders puesto. Cuesta que las criaturas se coloquen en el
  procesador, como ya hacía con FSR. `HORIZON_DLSS_OBJECTS=0` lo apaga, para comparar.
  Comprobado con una prueba que dibuja los vectores y los lee; **sin ver en una RTX** (aquí no hay).
- La nitidez de las texturas (mip bias) sigue al modo de DLSS, y los modos usan los tamaños de NVIDIA. Bien.
- Frame Generation va sin VSync, como pide NVIDIA en Vulkan, y lleva Reflex y sus marcas en cada fotograma. Bien.
- El límite de FPS cuenta los fotogramas reales, no los generados: con ×2, limitar a 120 da 240 en pantalla.

## I. Shaders

- La causa probable de los que «se ven mal» era un cambio de Horizon en la lectura del atlas con filtro anisótropo,
  que Horizon ya corrigió y tenemos desde el 24 dic; y uno nuestro en el orden de los bloques anidados (`6dc3589fc`).
- Horizon encontró terreno corrupto al viajar en Windows con Vulkan, en GeForce y en Radeon (#28198), y quitó allí el
  formato compacto del terreno; también corrigió el orden del terreno que dibuja la gráfica (#28245), sombreadores que
  Vulkan no aceptaba (#28240) y el terreno que faltaba al recargar un paquete en mundos altos (#28283). Los tenemos.
- **Medido** (25 dic, el juego del 3 dic contra el de hoy, 640x360, dibujando con el procesador porque aquí no hay
  gráfica; dos escenas): sin shaders +1 % y +4 %; BSL +5 % y −1 %; Complementary Reimagined −4 % y −2 %. Es el margen de
  la medida: **el motor de shaders no se ha vuelto más lento**. La nitidez es la misma (0 % sin shaders, hasta −5 % con
  ellos, por las hojas que se mueven). Con mesh shaders, DLSS o la memoria de una gráfica de verdad no está medido.
- Lo que sí le quitaba FPS al dueño con cualquier paquete: el MSAA que se quedaba puesto por dentro (F).
- Al medir hay que escribir las mismas `options.txt` y `horizon-graphics.txt` en las dos versiones **antes** de abrir: sin
  ellas la de hoy ve un ordenador sin gráfica y baja al 75 % de resolución, y sale un «+10 %» que no existe.
- Los 22 paquetes más usados traducen todos sus programas activos.

## J. Lo nuevo de Horizon (24 dic, de `9f858b267568` a `ef925fa49302`)

107 parches, comparados uno a uno por su título y su código donde tocaban lo nuestro:

- **No teníamos ninguno.** Los del terreno en Vulkan (I), los del mundo (`perf(worldgen)`: menos trabajo por columna,
  biomas y densidad), los de guardado, incursiones, comandos, mods y servidores entran tal cual.
- **Parecido a algo nuestro:** el límite al leer shaders (#28234). Horizon limita a 64 los macros y los `#if` uno dentro
  de otro; el nuestro, de 256, es el de las expresiones, y se queda: con el de Horizon no cargaban Rethinking Voxels
  ni Solas (`154a6341d`). Los dos conviven.
- **Juntar a mano:** solo `launcher/src/console_page.rs` (nuestra Consola lee dos campos que en Horizon son privados).
- **`gfx.rs` cambió de forma** (#28298: lo que se dibuja con el mundo, a `gfx/world_features.rs`): lo de DLSS encajó solo.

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
   `launcher/NOVEDADES.md` (el launcher). **Solo los cambios importantes, en pocas líneas** (orden del dueño, 24 dic: «es
   a personas que vamos a darles notas, solo vas a dar notas de cambios importantes no notas especificas»); nada
   interno, y **nunca se nombra a Horizon**. Se cambian en el mismo commit que se publica; los workflows las ponen en
   la Release y el launcher las enseña. Todo lo que va antes de la primera raya (`---`) es lo que se ve. La prueba
   `las_notas_no_nombran_el_proyecto_de_origen` lo comprueba.
   Lo mismo vale para **todo texto del launcher y del juego**: corto, sin explicar lo que ya se ve y sin nombrar a
   Horizon. El crédito que pide la licencia va en el repositorio (`Licencias y créditos` de Ajustes) y en la Release.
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
| 7 | Juego: menú sin «Nightly», con «Majestic 26.4.1» abajo a la izquierda y animación de entrada propia | hecho, ver L |
| 8 | Juego: valores de fábrica, tope de FPS, refresco, presentación y ritmo | hecho sin gráfica, falta en una pantalla de 240 Hz, ver G |
| 9 | Juego: DLSS y Frame Generation | hecho, falta verlo en una RTX, ver H |
| 10 | Juego: shaders, FPS de antes y de ahora con los mismos packs | hecho sin gráfica, falta en una RTX, ver I |
| 11 | Juego: hilos, memoria, chunks, simulación | hecho, ver G |
| 12 | Horizon: 107 parches, de `9f858b267568` a `ef925fa49302` | hecho, ver J |
| 13 | Launcher y juego: abrir antes (pedido otra vez el 24 dic) | hecho, ver K |
| 14 | Launcher: versión del cargador, archivos por adelantado, mods de Modrinth y CurseForge por instancia | hecho, ver L |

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
  comandos: **102 a 115 ms** hasta el primer fotograma, 4 veces, en la misma clase de máquina. Desde el 25 dic, con
  `launcher/publicar.toml` (K).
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
- **Respuesta sin VSync, quitada (25 dic):** el 24 dic se dejó un solo fotograma en la cola de la gráfica cuando la que
  frena es ella, para que el ratón llegara antes. El dueño: «ahora mis fps son mas inestables con shaders». Con uno solo,
  cada vez que el procesador tarda un poco más la gráfica se queda sin nada que dibujar, y con shaders está siempre al
  límite: los FPS suben y bajan. Vuelven a ser dos siempre, como en Horizon. **No volver a bajarlo** sin medirlo en su PC.
- **Los mobs, otra vez en la gráfica con DLSS y shaders (25 dic):** para que DLSS supiera cómo se mueve cada mob, el 24
  dic se apagó con él la animación en la gráfica y se calculaba cada uno en el procesador: el fotograma costaba según
  cuántos mobs hubiera a la vista. Ahora el movimiento sale de los vértices que la gráfica ya ha animado, los de este
  fotograma y los del anterior (`gfx/frame_gen/motion.wgsl`, `vs_posed`; `motion.rs`, `track_posed`), y lo que no se ha
  movido por su cuenta no se dibuja. Los bloques que van por instancias (TNT, arena cayendo, pistones) llevan con DLSS
  solo el movimiento de la cámara, como en Horizon; con Frame Generation, el suyo. `HORIZON_DLSS_OBJECTS=0` lo apaga.
- El hilo que dibuja va por delante de los de los chunks, y en un portátil con dos gráficas el juego elige la dedicada.
- Los trabajadores del mundo (generar, luz, mallas) usan solo los núcleos rápidos, uno menos de los que hay: en Windows
  los distingue el propio juego (`horizon-threads/src/lib.rs`, `performance_cores`).
- **Compilar para procesadores con AVX2** (x86-64-v3): probado el 25 dic con el juego entero, sin diferencia medible.
  Descartado: dejaría fuera ordenadores viejos a cambio de nada.
- En qué se va el procesador (25 dic, muestras cada milisegundo, mundo cargado): nada destaca. El fotograma son 2-3 ms de
  procesador; el servidor, 7 ms de los 50 de cada tick; con 1000 mobs a la vez, 16 ms por tick.
- Volando a 40 bloques por segundo con terreno nuevo todo el rato (25 dic, distancia 12): 1,6 ms de procesador por
  fotograma en el hilo que dibuja. En una máquina sin tarjeta gráfica las capturas dicen 90 ms en `r_uploads`: es la
  espera a la gráfica simulada (`create_texture_view` de lavapipe), no trabajo del juego. Los tirones de verdad solo se
  ven en un PC con gráfica: `python tools/pacing_bench.py --scenarios ocean,fly16 --distances 32`.
- Windows ya da la velocidad máxima al juego que está delante: pedírsela aparte no cambia nada, y no se ha hecho.
- **Tirón al cambiar muchos bloques a la vez** (25 dic; `/fill`, WorldEdit): por cada bloque cambiado, aunque fuera piedra
  o aire, el juego montaba el nivel entero solo para saber si ese bloque guarda datos propios (cofre, cartel, horno).
  Ahora lo sabe de antemano con una tabla por bloque, hecha con la misma función que los crea
  (`BlockEntities::never_makes_entity`), en el hilo que dibuja y en el servidor; y preguntar la hora de un nivel ya no
  recorre todos los niveles (`fixed_time_of_clock`). Medido con rellenos de 65 536 bloques, viejo y nuevo alternados,
  dos veces cada uno: el peor fotograma, de 53 y 56 ms de procesador a 30 y 30; los de más de 33 ms, de 13 y 14 a
  ninguno; el servidor, un 25 % menos de trabajo. Los 1313 bloques del juego, puestos uno a uno: los mismos 376 con datos
  propios y con el mismo contenido.
- **Las demás escenas** (25 dic, `tools/pacing_bench.py`, distancia 8): TNT, fuego, pistones, lluvia, partículas, mobs,
  objetos, pantallas, teletransporte, élitros y entrar al mundo, sin tirones del procesador. Cruzar un portal, un
  fotograma de 15-18 ms. F3+T, uno de 130 ms, tapado por la pantalla de carga. En estas capturas, `cpu` cuenta también
  las esperas a la gráfica simulada: el trabajo de verdad es la segunda cifra de cada tramo. `nether` y `end` no despegan
  en una máquina sin gráfica (cada orden tarda dos ticks y el doble salto no llega a tiempo): medidas en espectador.
- **PGO** (compilar con el perfil de una partida): probado el 25 dic con los bancos de mallas y de generar mundo. Montar
  terreno, un 8 % más rápido; generar mundo, un 8 % más lento. Descartado.

### FPS con shaders en el PC del dueño (25 dic, medido allí: RTX 4070 de portátil, 1080p, 240 Hz)

Complementary Reimagined, DLSS Calidad (720p a 1080p), distancia 10. Sin límite de temperatura, de energía ni de memoria
de vídeo: **la que manda es la gráfica**, al 98 %, con y sin Frame Generation.

| | FPS reales | En pantalla | Fuera de las pasadas del F3 |
|---|---|---|---|
| Sin Frame Generation | 152-161 | 152-161 | 0,75-0,96 ms |
| Con Frame Generation ×2 | 104-114 | 207-228 | 3,6-3,8 ms |

Por pasadas: `gbuffers_terrain` 1,7 a 2,7 ms (sube con hojas cerca), sombras 0,8, `composite1` 0,55-0,8, DLSS 0,93-0,98.
De ahí salen los cambios:

- **Cada píxel del terreno se ilumina una sola vez** (`gfx/pack_prepass.rs`). Con shaders, las hojas tienen agujeros y la
  gráfica no sabe qué tapa cada cara hasta ejecutar su programa entero: debajo de un árbol ilumina el mismo píxel varias
  veces. El motor ya tenía el arreglo para Apple: dibujar primero solo la profundidad. Da la **misma imagen** y puede
  salir a cuenta o no según el paquete, la escena y la gráfica, así que el juego alterna las dos formas durante un
  segundo, compara lo que tarda la gráfica y se queda con la más rápida; vuelve a mirar cada pocos segundos, y cada vez
  menos si no cambia. Lo dice en el registro («terrain depth first on/off»). `HORIZON_PACK_PREPASS=0` o `1` lo fija.
  Por qué se mide y no se enciende sin más: aquí, sin gráfica y en la misma escena, con Complementary el terreno pasó de
  78 a 133 ms y con BSL de 108 a 90. **En una RTX no está medido: lo que elija saldrá en su registro.**
- **Caras de dentro de los árboles** (`leafCulling`): el dueño las tenía quitadas en su configuración de antes y al pasar
  a la carpeta de Majestic volvieron a lo de fábrica. Ahora el launcher las quita de entrada, una vez, a quien no lo
  haya cambiado (`perfiles::DE_ENTRADA`; `Guardado::entrada` cuenta los que ya recibió cada uno).
- **Con Frame Generation no se dibuja más de lo que la pantalla enseña** (`game/interface/options.rs`, `shown_limit`):
  240 Hz con ×2 son 120 reales. Los que sobraban calentaban la gráfica y hacían temblar el ritmo.
- La profundidad del paquete se convierte una vez por fotograma, no hasta tres (movimiento, DLSS y Frame Generation).
- **Frame Generation a la vez que el fotograma siguiente** (`HORIZON_DLSSG_PARALLEL=1`, apagado de fábrica): el modo que
  NVIDIA recomienda en Vulkan cuando manda la gráfica (`eBlockNoClientQueues`). De fábrica Streamline para la cola del
  juego mientras genera: los 2,8 ms de la tabla. En una RTX 4090 a 1080p NVIDIA mide 1,35 ms, así que buena parte es
  lo que cuesta en esta gráfica. **Sin probar en una RTX: no encenderlo de fábrica hasta medirlo allí.**

## H. DLSS y Frame Generation

- **Fallo encontrado y arreglado:** DLSS y DLSS Frame Generation solo recibían el movimiento de la cámara. Lo que se
  mueve por su cuenta (mobs, jugadores, objetos) dejaba un rastro detrás, y los fotogramas generados lo ponían donde
  iba el mundo, no donde iba él. El motor ya calculaba ese movimiento (`motion_guide.rs`) para el FSR; ahora lo leen
  los dos (`gfx/dlss_motion.rs`), también con un paquete de shaders puesto. Al principio obligaba a colocar las
  criaturas en el procesador; desde el 25 dic, no (G). `HORIZON_DLSS_OBJECTS=0` lo apaga, para comparar.
  Comprobado con una prueba que dibuja los vectores y los lee; **sin ver en una RTX** (aquí no hay).
- La nitidez de las texturas (mip bias) sigue al modo de DLSS, y los modos usan los tamaños de NVIDIA. Bien.
- Frame Generation va sin VSync, como pide NVIDIA en Vulkan, y lleva Reflex y sus marcas en cada fotograma. Bien.
- El límite de FPS cuenta los fotogramas reales, no los generados: con ×2, limitar a 120 da 240 en pantalla. Y no se
  dibuja más de lo que la pantalla enseña (`shown_limit`, G).
- **DLSS borroso con shaders, peor con lluvia y al girar (25 dic):** el paquete tenía su propio TAA encendido debajo de
  DLSS. Mezclaba la imagen pequeña con las anteriores y movía la cámara por su cuenta, y DLSS recibía una imagen ya
  borrosa que no puede deshacer: las nubes y la lluvia, que no tienen profundidad, eran lo peor. Ahora, con DLSS, el
  paquete dibuja sin su TAA, su FXAA ni su nitidez (`horizon-shaders/src/cuts.rs`), y es DLSS quien mueve la cámara. En
  los de la familia de BSL (Complementary, Solas…) la opción se queda encendida y solo se vacían sus dos funciones: así
  nubes, niebla y sombras cambian de grano en cada fotograma, que DLSS asienta. Comprobado con 22 paquetes: ninguno
  mueve ya la cámara por su cuenta (antes, 19). `HORIZON_PACK_CUTS=1` lo hace también sin DLSS, para mirar la imagen que
  recibe.
- La mano, con un paquete, dejaba rastro al girar: DLSS creía que se movía con el mundo (`dlss_motion.rs`).
- La máscara de «esto cambia sin moverse» para la lluvia se descartó: NVIDIA pide no usarla con los modelos de ahora.
- **Desenfoque al girar, fuera (25 dic, lo pidió el dueño):** el motion blur que traen los paquetes se quita siempre
  (`Cuts::motion_blur`). Quien lo quiera lo enciende en los ajustes de shaders o en el launcher («Desenfoque al girar»).
- **¿Hay desenfoque de giro en el propio juego? (26 dic, medido):** no. Se dibuja el mismo punto de vista parado y al
  final de un giro de 600 grados por segundo (120 FPS, 5 grados por fotograma; `horizon-ctl export` con `--hold`), y se
  compara el detalle de las dos imágenes (diferencia media entre píxeles vecinos):

  | | Detalle girando, respecto a parado |
  |---|---|
  | Sin suavizado | 100 % |
  | FXAA | 100 % |
  | Complementary sin su TAA (como va con DLSS) | 100 % |
  | TAA del juego | 92 %, igual en horizontal que en vertical: no es un barrido |
  | TAA con reescalado Calidad | 93 % |

  De paso: Complementary sin su TAA le da a DLSS una imagen con un 58 % más de detalle (9,46 contra 5,99).
- **Pero los fotogramas generados sí tenían dos fallos al girar (26 dic, arreglados).** DLSS Frame Generation sabe qué
  es interfaz comparando la imagen final con una «sin mano ni interfaz», que NVIDIA llama crítica y que tiene que ser
  idéntica en todo lo demás. Con **HDR** no se le daba: arrastraba la mano, la mira y la barra con el mundo. Sin HDR se
  le daba sin el **viñeteado**: tomaba los bordes oscurecidos por interfaz y los dejaba quietos mientras el resto giraba.
  Ahora la recibe siempre y tal como sale en pantalla (`Hdr::before_hud`, `ScreenEffects`); una prueba comprueba que es
  igual, código a código, en HDR10 y scRGB. Cuesta dos pasadas a pantalla completa con HDR. **Sin ver en una RTX.**
- Lo que queda al girar no lo pone el juego: una pantalla mantiene cada fotograma encendido hasta el siguiente y el ojo,
  que sigue el movimiento, lo ve corrido. A 240 imágenes por segundo son 4 ms, y en un giro rápido eso son decenas de
  píxeles. Solo baja con más imágenes por segundo en pantalla.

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
- **Los recursos se cargaban dos veces en cada arranque con shaders (25 dic):** el juego solo sabe que un paquete lee
  mapas de materiales cuando ya está funcionando, y entonces volvía a cargar todos los recursos y a montar el paquete.
  Ahora lo apunta (`cache/shader-material-maps.txt`) y el siguiente arranque ya los lee a la primera. Comprobado
  con Complementary: el primer arranque lo monta dos veces (a los 15 s) y el segundo una (a los 7 s).

## J. Lo nuevo de Horizon (24 dic, de `9f858b267568` a `ef925fa49302`)

107 parches, comparados uno a uno por su título y su código donde tocaban lo nuestro:

- **No teníamos ninguno.** Los del terreno en Vulkan (I), los del mundo (`perf(worldgen)`: menos trabajo por columna,
  biomas y densidad), los de guardado, incursiones, comandos, mods y servidores entran tal cual.
- **Parecido a algo nuestro:** el límite al leer shaders (#28234). Horizon limita a 64 los macros y los `#if` uno dentro
  de otro; el nuestro, de 256, es el de las expresiones, y se queda: con el de Horizon no cargaban Rethinking Voxels
  ni Solas (`154a6341d`). Los dos conviven.
- **Juntar a mano:** solo `launcher/src/console_page.rs` (nuestra Consola lee dos campos que en Horizon son privados).
- **`gfx.rs` cambió de forma** (#28298: lo que se dibuja con el mundo, a `gfx/world_features.rs`): lo de DLSS encajó solo.

### 25 dic, de `ef925fa49302` a `7e84340fbd62` (177 parches)

- **Lo que ya teníamos o nos chocaba:**
  - La consola de arranque debajo de su animación (#28739) y su animación más corta (#28616): fuera. La pantalla de carga
    es nuestra (L).
  - Los bloques que caen, por instancias en la gráfica (#28474, y #28505, #28543, #28562, #28563): dentro. Encaja con los
    nuestros (G), que ahora solo apagan el camino rápido con Frame Generation.
  - Volver a montar los modelos tras un fotograma perdido (#28574) y seguir buscando cuando Vulkan rechaza una gráfica
    (#28527): dentro, sin tocar lo nuestro de DLSS ni la elección de API.
  - «Instancias siguen el aviso sin IA» (#28757) entra por `instances::apply`, donde ya estaba lo de nuestros ajustes.
  - Buscar en Modrinth por `#nombre` (#28197) y su crate `horizon-modrinth` (#28531): dentro; nuestra pestaña de Mods
    sigue usando su propio lector, con versiones y dependencias.
- **Suma rendimiento y no teníamos:** luz (#28350, #28421), generar mundo (#28352, #28362, #28366), guardar (#28359),
  memoria (#28355, #28357, #28463, #28581), muchos objetos y orbes juntos (#28279, #28314, #28335, #28407, #28694,
  #28724) y texto (#28672, #28677).
- **Shaders:** `antialiasing = "engine"` (#28248), para que un paquete use el TAA y el reescalado del juego.
- **Mandos de Steam y Switch 2 (#27129), con un arreglo nuestro:** su lector abría SDL en el fotograma en que el juego
  buscaba mandos y desde ahí lo consultaba en cada uno, también a quien no tiene mando. Ahora se abre solo si hay uno de
  esos enchufado (`horizon-threads/src/hid_devices.rs`, `steam_sdl.rs`, `plugged_in`). Compilar SDL en Linux pide las
    cabeceras de X11 y Wayland. En Windows, el SDK de los mods nativos (GNU) necesita `CMAKE_GENERATOR` (Git Bash
    estropea una ruta que SDL pasa al compilador): está en `juego-windows.yml`; el workflow de Horizon falla ahí.
- Lo demás (paridad, multijugador, guardado, mods y sus herramientas) entra tal cual.

## K. Abrir antes el launcher y el juego (25 dic)

> Necesito que el launher sea mucho mas rapido para abrir, actualmente tarda un vergo, y para iniciar el juego en
> majestic incluso tarda muchisimo en abrir men.. haz lo mas optimizao posible estos tiempos.

**Cómo se mide:** `tools/majestic/medir_arranque.py` cuenta desde fuera, desde que se pide abrir el `.exe` (lo que mide el
propio programa no ve lo que tarda Windows en leerlo y revisarlo). El workflow `medir-arranque` lo hace en Windows con lo
publicado, sin antivirus y con el de Windows encendido, y con copias que Windows no ha visto nunca (como recién bajadas).

**Lo medido con lo publicado el 25 dic** (`59d42915d`, máquina de Actions, sin tarjeta gráfica):

| | Primera vez (versión nueva) | Después |
|---|---|---|
| Launcher | 1,1 a 2,4 s | 0,14 a 0,19 s |
| Juego, solo hasta que Windows lo deja empezar | 1,7 a 4,8 s | 0 s |
| Juego hasta el menú | 24 a 28 s | 18 a 19 s |

Los segundos del juego son los de una máquina que dibuja con el procesador y con DirectX 12, que compila cada sombreador
al arrancar. En un PC con tarjeta gráfica y Vulkan son muchos menos: aquí, en Linux y también sin gráfica, 2,3 s.

**Lo que lo hacía lento y lo que se hizo:**

- **Cada JUGAR copiaba el juego entero** (unos 400 MB: en Windows el juego se abre desde una carpeta fija, para no pedir
  permiso al cortafuegos en cada versión), y el antivirus volvía a leer cada copia. Ahora solo se copia lo que ha
  cambiado, y se hace en cuanto la versión está lista, en segundo plano: también se abre una vez con `--help` para que
  Windows la revise antes de que el jugador pulse JUGAR (`windows_runtime::ahead`, `majestic_dejar_listo`).
- **El juego montaba el motor gráfico tres veces** antes de poder jugar: la animación, el menú y el mundo. La del menú
  sobraba: ahora cambia las imágenes del que ya hay (`gfx/title_artwork.rs`). De 420 a 95 ms aquí.
- **El `.exe` del launcher pesaba 91 MB**, y Windows lo lee entero la primera vez: 12 eran 85 idiomas que no se enseñan
  (el launcher va en español; `i18n.rs`, `catalog!`), y lo demás se compila para ocupar poco, salvo lo que dibuja o
  descomprime (`launcher/publicar.toml`). Ahora pesa **55 MB**; ya abierto otras veces, 163 a 170 ms (antes 168 a 183 en
  la misma prueba), y desplazarse por las listas va un 7 % más suelto.
- **Lo nuevo medido en Windows** (`819d3f20c`, dos tandas de dos, sin antivirus): el juego, 18,1 y 18,6 s; el publicado
  antes, 18,8 y 18,9. En esa máquina se nota poco porque 10 de los 18 s son subir imágenes a una gráfica que no existe:
  un banco aparte con el mismo wgpu (`fa52c3595`, `tools/majestic/banco-subida`, ya quitado) subió 4096 × 4096 en 2,2 s,
  de los que 12 ms son nuestros y el resto es el controlador por software de Windows copiando a 30 MB/s, igual con
  bandas de 2 MB, de 16 MB o de una vez. `gfx/upload.rs` no tiene nada que arreglar. La animación se ve entera y sale
  en 1,7 s, mientras el motor gráfico aún arranca.
- **De JUGAR a la ventana** (25 dic, más tarde: «siento que entrar al juego antes de esa pantalla de carga es lento»). La
  ventana sale 70 ms después de que el juego empiece; lo demás era del launcher. Si llevaba abierto más de diez minutos,
  JUGAR volvía a bajar el índice de los mods de Majestic antes de abrir nada: ahora abre con lo instalado y los
  actualiza al cerrar el juego (`browser/horizon/auto.rs`, `at_play`). Y la primera imagen de la pantalla de carga ya no
  espera a montar las letras de todo el juego: 14 ms (L).
- **Si en el PC de alguien tarda**, `logs/latest.log` ya dice cuándo acabó cada paso («loading screen shown after»,
  «UI bundle ready after», «core-ready after», «rest-ready after», «loading the title artwork after»).
- Lo que queda de la primera vez es de Windows: a un programa sin firma lo revisa entero. Solo lo quita un certificado
  de firma de código, que se compra.

## L. Instancias, mods y entrada del juego (25 dic)

- Al crear una instancia de Forge, NeoForge, Fabric o Quilt se elige la versión del cargador, y se puede cambiar después
  (`majestic/crear.rs`, `instalaciones.rs`). Forge se instala también en versiones viejas (`loaders/forge_install.rs`).
- Sus archivos se bajan solos al crearla o al elegirla (`majestic/archivos.rs`): JUGAR no baja nada.
- «Mods y shaders» sigue a la instancia elegida: en las de Java, Modrinth y CurseForge con sus versiones, dependencias y
  lo instalado (`majestic/explorar.rs`, `mods_instalados.rs`); en Majestic, solo los mods de Majestic. CurseForge pide una
  clave propia (gratis en console.curseforge.com): nunca se usa la de otro launcher.
- El título y el menú del juego dicen la edición y la versión de lo que se abre («Forge Edition», «Majestic 26.4.1»).
- **Los shaders instalados desde el launcher no se activaban:** se apuntaban en `majestic-graphics.txt` y el juego lee
  `horizon-graphics.txt`. Ahora lo hace el mismo código que la pantalla de shaders (`packs::set_enabled`).
- La animación de entrada es nuestra (`crates/horizon-client/src/intro.rs`). **La primera, no le gustó:** «NO ME GUSTA EL
  LOGO DE MAJESTIC EN LA PANTALLA DE CARGA OSEA ESA M en forma de bloquecitos, haz mejor esa animacion, y parece que va a
  10 fps». Nada de bloques ni letra de píxeles.
  - **La de ahora:** una luz dibuja las tres cintas de nuestro logo, el logo sube a su sitio, salen «MAJESTIC» (Chakra
    Petch, la letra de los títulos del launcher), una línea de oro y «Based on Rust». Mientras el juego carga, una luz
    recorre la línea y de vez en cuando el logo. Se va fundiéndose, y el menú sale de lo oscuro. Todo son contornos
    (`intro/shapes.rs`, que escribe `tools/majestic/intro_formas.py`) con bordes suaves, nítidos a cualquier tamaño.
  - **Por qué iba a tirones:** la dibujaba el mismo hilo que arranca la gráfica y sube el menú, que se para cientos de
    milisegundos cada vez. En Windows la pinta ahora un hilo propio, con prioridad, desde que existe la ventana hasta que
    el menú está listo (`loading_screen/boot_cover.rs`), y solo la parte que cambia: 3 ms por imagen a 1080p, hasta 120
    por segundo. El registro dice al acabar cuántas enseñó y la mayor espera entre dos («the boot animation showed»).
  - Dura 1,35 s si el juego ya está listo y 1,6 s si no; una tecla o un clic la saltan, y al entrar directo a un mundo o
    a un servidor no se espera por ella (`Loading::show_ui`, `intro::over`). Se queda puesta hasta
    que el menú se puede enseñar: `intro::leave` va siempre **después** de cargar sus imágenes (si va antes, la ventana
    se queda oscura mientras tanto: 8 s en la máquina de Actions sin gráfica). El fundido del menú cuenta fotogramas
    dibujados (`lift_veil`). Se comprueba con las fotos de `medir-arranque.yml`, que siguen hasta ver el menú.
- Probado con los instaladores de verdad (25 dic): Forge 47.4.32 (1.20.1) y NeoForge 21.1.268 (1.21.1) se instalan
  enteros, con sus procesadores, y Java llega a cargar el juego con la orden que monta JUGAR.

## M. Memoria (25 dic)

Medido con `horizon-ctl memory` en una compilación con `alloc-census`, 1080p, distancia 12, aquí (sin gráfica: lo que en
un PC va a la memoria de vídeo aquí cuenta como RAM). Complementary Reimagined:

| | Antes | Después |
|---|---|---|
| Memoria del juego (lo que él reserva) | 701 MB | 384 MB |
| Proceso entero | 2401 MB | 2117 MB |

- **La causa:** `wgpu-core` guardaba en cada canal de dibujo los programas con los que se hizo, enteros y analizados, y no
  los volvía a leer nunca. Con un paquete son cientos. Nuestra copia (`third_party/wgpu-core`) los suelta al terminar.
- Lo demás está repartido y es lo que el juego usa: ninguna otra partida pasa de 25 MB sin shaders. El asignador ya
  devuelve al sistema la memoria libre al momento.
- Una recarga de recursos con el mundo abierto deja una copia de los modelos de bloques (24 MB) en el servidor de un solo
  jugador hasta salir del mundo. Con lo de los mapas de materiales (I) ya no pasa al arrancar.

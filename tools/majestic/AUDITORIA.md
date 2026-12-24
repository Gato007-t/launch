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
| 5 | Launcher: arranque y transiciones | en marcha, ver E |
| 6 | Juego: MSAA 4x lento, y lento también al quitarlo | hecho, ver F |
| 7 | Juego: menú sin «Nightly» ni versión | hecho |
| 8 | Juego: valores de fábrica, tope de FPS, refresco, presentación y ritmo | en marcha, ver G |
| 9 | Juego: DLSS y Frame Generation | pendiente, ver H |
| 10 | Juego: shaders, FPS de antes y de ahora con los mismos packs | pendiente, ver I |
| 11 | Juego: hilos, memoria, chunks, simulación | pendiente |
| 12 | Horizon: lo nuevo desde `9f858b267568` | pendiente, comparar primero |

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

Un jugador que nunca tocó estos ajustes recibe una vez los que dan fotogramas sin cambiar la imagen
(`perfiles::DE_ENTRADA`): GPU Culling automático, entidades y partículas tapadas en otro hilo, el mundo en varios
hilos cuando conviene, y sin el tope de 120 FPS.

## D. Las actualizaciones

- El juego: `install_new_versions` y `prune_old_versions` apagados (una vez, `Settings::majestic_migrate`).
- El launcher nunca se había podido actualizar solo: buscaba versiones firmadas que este repositorio no tiene. Ahora
  compara su commit con el del título de la Release `majestic-launcher`, comprueba el SHA-256 y se cambia al pulsar.

## E. Arranque del launcher

- La primera escena del fondo se leía al dibujar por primera vez, con la ventana esperando: ahora se lee en otro hilo
  desde antes de abrirla (`fondo::adelantar`).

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

## H. DLSS y Frame Generation

Pendiente.

## I. Shaders

- La causa probable de los que «se ven mal» era un cambio de Horizon en la lectura del atlas con filtro anisótropo,
  que Horizon ya corrigió y tenemos desde el 24 dic; y uno nuestro en el orden de los bloques anidados (`6dc3589fc`).
- Los FPS de antes y de ahora están sin medir.

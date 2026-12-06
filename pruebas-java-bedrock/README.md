# Pruebas Java y Bedrock (Tierras Fantásticas)

Servidor de pruebas para pasar Tierras Fantásticas a un servidor de plugins abierto a Java y Bedrock, sin que los
jugadores instalen nada. Vive solo en la rama `pruebas-java-bedrock` y no toca el juego ni el launcher de este repo.

## Qué monta

| Pieza | Versión | Para qué |
| --- | --- | --- |
| Paper | 26.3, build 273 | El servidor (Java) |
| Geyser | 2.12.1 | Deja entrar a Bedrock (26.40 a 26.60) |
| Floodgate | 2.2.5 | Bedrock con su cuenta de Xbox, sin cuenta de Java |
| ViaVersion y ViaBackwards | 5.12.3 | Clientes de Java de otras versiones |

Las URL y sus huellas están en [`versiones.env`](versiones.env): para subir una pieza se cambian ahí.

## Qué prueba

[`probar.sh`](probar.sh), en una máquina de GitHub (Ubuntu, Java 25, Node 22), cada vez que se sube algo a esta rama
(o a mano, en Actions → pruebas-java-bedrock → Run workflow):

1. Baja las piezas (comprobando sus huellas), acepta la EULA para la máquina de pruebas y arranca el servidor.
2. Comprueba que arranca, que Geyser abre el puerto de Bedrock (UDP 19132) y que cargan los plugins.
3. El ping de Java y el de Bedrock (lo que sale en la lista de servidores de cada uno): [`ping.py`](ping.py).
4. Un jugador de Java 26.3 (`horizon-bots`, el bot de este repo: `crates/horizon-bots`) y uno de Bedrock 26.60
   ([`bots/bedrock.js`](bots/bedrock.js), bedrock-protocol, por Geyser) entran a la vez, se ven en `/list` y el de
   Bedrock escribe en el chat.
5. Aparte, sin contar: un cliente de Java 26.1 ([`bots/java.js`](bots/java.js), mineflayer) por ViaBackwards.

El informe sale en el resumen de la ejecución; los registros (servidor, bots, configuración de Geyser), en sus
Artifacts.

## Resultado (6 dic 2026, ejecución 47716953286: TODO BIEN, unos 5 minutos)

- Arranca en unos 20 s; Geyser abre RakNet (UDP 19132), NetherNet (UDP 19133) y su señalización (TCP 19132).
- Ping de Java: «Paper 26.3», protocolo 777. Ping de Bedrock: «MCPE», versión 26.66, protocolo 2225.
- El jugador de Java 26.3 y el de Bedrock 26.60 dentro a la vez (`/list`: 2), y el chat de Bedrock llega al servidor.

Lo que hubo que saber:

- **En la 26.3 la lista blanca viene activada** (`white-list=true`): sin quitarla, nadie entra.
- **Bedrock tiene una conexión nueva, NetherNet** (WebRTC, con señalización), y Geyser 2.12 acepta por defecto solo esa.
  Con `transport: both` acepta también RakNet, la de siempre: cada una en su puerto UDP (`port` y `webrtc-port`).
- **Geyser pide que el jugador de Bedrock esté conectado a Xbox** aunque el servidor vaya sin cuentas. En la prueba se
  apaga (`validate-bedrock-login: false`) porque el bot no tiene cuenta; **en un servidor de verdad se deja encendido**:
  apagado, cualquiera puede entrar con el nombre de otro.
- **Clientes de Java más viejos (26.1 con mineflayer) por ViaBackwards**: entran, pero al moverse el servidor los echa
  («Invalid move player packet received»). Falta ver si pasa con un cliente 26.1 de verdad o es cosa de mineflayer.
- El RakNet nativo de bedrock-protocol (`raknet-native`) solo trae su binario con el nombre «linux-5»; el bot lo enlaza
  con el del kernel que haya. `raknet-node` no admite la versión de RakNet de Geyser y `jsp-raknet` no llega a conectar.

En la prueba el servidor va sin cuentas (`online-mode=false`, Geyser en `auth-type: offline` y sin validar el login
de Xbox) y en creativo (lo pide el bot de Horizon) para que los bots entren. En el servidor de verdad, Geyser va con
`auth-type: floodgate` y validando el login de Xbox, y Java con cuenta o con el login del servidor.

## En local

```sh
cargo build --release -p horizon-bots
cd pruebas-java-bedrock/bots && npm install --ignore-scripts && cd ../..
TRABAJO=$PWD/servidor bash pruebas-java-bedrock/probar.sh   # Java 25 y Node 22 en el PATH
```

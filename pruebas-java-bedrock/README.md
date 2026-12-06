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
4. Un jugador de Java ([`bots/java.js`](bots/java.js), mineflayer, cliente 26.1 que entra por ViaBackwards) y uno de
   Bedrock ([`bots/bedrock.js`](bots/bedrock.js), bedrock-protocol, cliente 26.60 que entra por Geyser) entran a la
   vez, se ven en `/list`, escriben en el chat y salen.

El informe sale en el resumen de la ejecución; los registros (servidor, bots, configuración de Geyser), en sus
Artifacts.

En la prueba el servidor va sin cuentas (`online-mode=false` y Geyser en `auth-type: offline`) para que los bots
entren. En el servidor de verdad, Geyser va con `auth-type: floodgate`, y Java con cuenta o con el login del
servidor.

## En local

```sh
cd pruebas-java-bedrock/bots && npm install --ignore-scripts && cd ../..
TRABAJO=$PWD/servidor bash pruebas-java-bedrock/probar.sh   # Java 25 en el PATH
```

#!/usr/bin/env bash
# Monta un servidor Paper 26.3 con Geyser y Floodgate (Java y Bedrock), lo arranca y lo prueba:
#   1. que arranca y que Geyser abre el puerto de Bedrock;
#   2. el ping de Java (lo que sale en la lista de servidores) y el de Bedrock;
#   3. un jugador de Java y uno de Bedrock que entran a la vez, hablan por el chat y salen.
# Todo va en la carpeta de trabajo ($TRABAJO, por defecto ./servidor); el informe, en $TRABAJO/informe.txt.
# Se usa desde .github/workflows/pruebas-java-bedrock.yml (máquina de GitHub, Ubuntu, Java 25 y Node 22).
set -uo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
TRABAJO="${TRABAJO:-$PWD/servidor}"
# shellcheck disable=SC1091
source "$AQUI/versiones.env"
mkdir -p "$TRABAJO/plugins"
INFORME="$TRABAJO/informe.txt"
: > "$INFORME"
MAL=0

nota() { echo "$*" | tee -a "$INFORME"; }
bien() { nota "  ✔ $*"; }
mal() { nota "  ✘ $*"; MAL=$((MAL + 1)); }

bajar() { # url destino algoritmo huella
  local url="$1" dest="$2" alg="$3" hash="$4"
  curl -sSfL --retry 3 -o "$dest" "$url" || { mal "no se pudo bajar $url"; return 1; }
  echo "$hash  $dest" | "${alg}sum" -c --status || { mal "la huella de $(basename "$dest") no coincide"; return 1; }
}

nota "== Servidor de pruebas Java y Bedrock ($(date -u '+%Y-%m-%d %H:%M UTC'))"
nota "Paper $MC_VERSION, Geyser, Floodgate, ViaVersion y ViaBackwards (versiones.env); Java: $(java -version 2>&1 | grep -m1 -i 'version')"

cd "$TRABAJO"
bajar "$PAPER_URL" paper.jar sha256 "$PAPER_SHA256"
bajar "$GEYSER_URL" plugins/Geyser-Spigot.jar sha256 "$GEYSER_SHA256"
bajar "$FLOODGATE_URL" plugins/floodgate-spigot.jar sha256 "$FLOODGATE_SHA256"
bajar "$VIAVERSION_URL" plugins/ViaVersion.jar sha512 "$VIAVERSION_SHA512"
bajar "$VIABACKWARDS_URL" plugins/ViaBackwards.jar sha512 "$VIABACKWARDS_SHA512"
if [ "$MAL" -gt 0 ]; then nota "RESULTADO: MAL (faltan piezas)"; exit 1; fi

# La EULA de Mojang: se acepta para la máquina de pruebas (https://aka.ms/MinecraftEULA)
echo "eula=true" > eula.txt
cat > server.properties <<EOF
online-mode=false
enforce-secure-profile=false
white-list=false
enforce-whitelist=false
gamemode=creative
force-gamemode=true
allow-flight=true
server-port=25565
motd=Tierras Fantasticas - pruebas Java y Bedrock
level-type=minecraft\:flat
spawn-protection=0
view-distance=6
simulation-distance=6
max-players=20
EOF

# La consola del servidor: una tubería con un escritor que nunca cierra, para mandarle órdenes (stop, list…)
rm -f consola && mkfifo consola
sleep infinity > consola &
SOSTEN=$!
orden() { echo "$1" > consola; }

arrancar() { # nombre del registro
  java -Xms1G -Xmx3G -jar paper.jar --nogui < consola > "$1" 2>&1 &
  SERVIDOR=$!
}
esperar() { # registro patrón segundos
  local i
  for ((i = 0; i < $3; i++)); do
    grep -q -- "$2" "$1" 2>/dev/null && return 0
    kill -0 "$SERVIDOR" 2>/dev/null || return 2
    sleep 1
  done
  return 1
}
parar() {
  orden "stop"
  for _ in $(seq 1 90); do kill -0 "$SERVIDOR" 2>/dev/null || return 0; sleep 1; done
  kill "$SERVIDOR" 2>/dev/null
}

# 1) Primer arranque: genera el mundo y las configuraciones de los plugins
nota ""
nota "== 1. Arrancar"
t0=$(date +%s)
arrancar arranque1.log
if esperar arranque1.log "Done (" 420; then
  bien "primer arranque en $(( $(date +%s) - t0 )) s ($(grep -o 'Done ([^)]*)' arranque1.log | head -n1))"
else
  mal "el servidor no terminó de arrancar (ver arranque1.log)"
  tail -n 40 arranque1.log | tee -a "$INFORME"
  kill "$SERVIDOR" 2>/dev/null; kill "$SOSTEN" 2>/dev/null
  nota "RESULTADO: MAL"; exit 1
fi
sleep 5
parar

# Geyser:
# - sin cuentas de Xbox para los bots (en el servidor de verdad sería «floodgate»);
# - Geyser 2.12 acepta por defecto solo NetherNet, la conexión nueva de Bedrock (WebRTC, con señalización por TCP en el
#   19132). «both» acepta también RakNet (la de siempre, UDP 19132), que es la del bot; NetherNet va al UDP 19133.
GEYSER_CFG=plugins/Geyser-Spigot/config.yml
if [ -f "$GEYSER_CFG" ]; then
  sed -i -E 's/^([[:space:]]*auth-type:[[:space:]]*).*/\1offline/' "$GEYSER_CFG"
  sed -i -E 's/^([[:space:]]*transport:[[:space:]]*).*/\1both/' "$GEYSER_CFG"
  sed -i -E 's/^([[:space:]]*webrtc-port:[[:space:]]*).*/\119133/' "$GEYSER_CFG"
  # (solo en la prueba: el bot de Bedrock no tiene cuenta de Xbox. En el servidor de verdad se queda en true, con Floodgate)
  sed -i -E 's/^([[:space:]]*validate-bedrock-login:[[:space:]]*).*/\1false/' "$GEYSER_CFG"
  nota "Geyser: $(grep -E '^[[:space:]]*(auth-type|port|webrtc-port|transport|validate-bedrock-login):' "$GEYSER_CFG" | sed -E 's/^[[:space:]]+//' | tr '\n' ' ')"
else
  mal "Geyser no creó $GEYSER_CFG"
fi

# 2) Segundo arranque, ya configurado
t0=$(date +%s)
arrancar servidor.log
if esperar servidor.log "Done (" 420; then
  bien "arranca en $(( $(date +%s) - t0 )) s ($(grep -o 'Done ([^)]*)' servidor.log | head -n1))"
else
  mal "el segundo arranque no terminó (ver servidor.log)"
fi
if esperar servidor.log "Run /geyser help" 120; then
  bien "Geyser arrancado: $(grep -i -E 'Geyser-Spigot\] (Started|Built-in signaling|.*RakNet|.*NetherNet|.*listening)' servidor.log | sed -E 's/^\[[^]]*\] //' | tr '\n' ' ')"
else
  mal "Geyser no arrancó (ver servidor.log)"
  grep -i -E "geyser|floodgate" servidor.log | tail -n 20 | tee -a "$INFORME"
fi
for p in Geyser-Spigot floodgate ViaVersion ViaBackwards; do
  if grep -q -i "Enabling $p" servidor.log; then bien "plugin $p cargado"; else mal "plugin $p no se cargó"; fi
done
sleep 3

# 3) Pings
nota ""
nota "== 2. Pings (lo que ven los jugadores en la lista de servidores)"
PJ=$(python3 "$AQUI/ping.py" java 127.0.0.1 25565)
if echo "$PJ" | grep -q '"ok": true'; then bien "Java: $PJ"; else mal "Java: $PJ"; fi
PB=$(python3 "$AQUI/ping.py" bedrock 127.0.0.1 19132)
if echo "$PB" | grep -q '"ok": true'; then bien "Bedrock: $PB"; else mal "Bedrock: $PB"; fi

# 4) Un jugador de Java y uno de Bedrock a la vez
# Java: el bot de Horizon (crates/horizon-bots), un cliente de la 26.3 de verdad (en creativo, como pide; sin chat).
# Bedrock: bedrock-protocol (cliente 26.60), entra por Geyser y escribe en el chat.
# Aparte, sin contar como fallo: mineflayer con un cliente 26.1, que entra por ViaBackwards.
HORIZON_BOTS="${HORIZON_BOTS:-$AQUI/../target/release/horizon-bots}"
nota ""
nota "== 3. Jugadores: uno de Java 26.3 (bot de Horizon) y uno de Bedrock $BOT_BEDROCK_VERSION (por Geyser), a la vez"
export BOT_JAVA_VERSION BOT_BEDROCK_VERSION ESPERA=45
if [ -x "$HORIZON_BOTS" ]; then
  "$HORIZON_BOTS" --server 127.0.0.1:25565 --bots 1 --behaviour idle --seconds 40 --name BotJava --report "$TRABAJO/bot_java.json" > bot_java.log 2>&1 &
  BJ=$!
else
  mal "no está el bot de Horizon ($HORIZON_BOTS): cargo build --release -p horizon-bots"
  BJ=""
fi
( cd "$AQUI/bots" && node bedrock.js ) > bot_bedrock.log 2>&1 &
BB=$!
sleep 30
orden "list"
sleep 3
RJ=1
if [ -n "$BJ" ]; then wait "$BJ"; RJ=$?; fi
wait "$BB"; RB=$?
if [ "$RJ" -eq 0 ] && grep -q "BotJava0 joined the game" servidor.log; then
  bien "Java 26.3: BotJava0 entró ($(grep -o '"spawn[^}]*' bot_java.log | head -n1))"
else
  mal "Java 26.3: el bot de Horizon no entró (ver bot_java.log)"; tail -n 15 bot_java.log | tee -a "$INFORME"
fi
LB=$(grep -m1 'RESULTADO bedrock' bot_bedrock.log)
if [ "$RB" -eq 0 ]; then bien "${LB:-bedrock: sin resultado}"; else mal "${LB:-bedrock: sin resultado} (ver bot_bedrock.log)"; tail -n 15 bot_bedrock.log | tee -a "$INFORME"; fi
LISTA=$(grep -E "There are [0-9]+ of a max" servidor.log | tail -n1)
if echo "$LISTA" | grep -q "There are 2 of"; then bien "los dos a la vez: $LISTA"; else mal "no estaban los dos a la vez: ${LISTA:-sin respuesta a /list}"; fi
for q in "BotJava0 joined the game" "BotBedrock joined the game" "hola desde Bedrock"; do
  if grep -q -- "$q" servidor.log; then bien "en el registro del servidor: «$q»"; else mal "no está en el registro del servidor: «$q»"; fi
done

# 5) Aparte: un cliente de Java más viejo (26.1, mineflayer) por ViaBackwards
nota ""
nota "== 4. Aparte (no cuenta): un cliente de Java 26.1 (mineflayer) por ViaBackwards"
( cd "$AQUI/bots" && ESPERA=15 node java.js ) > bot_java_261.log 2>&1
sleep 2
nota "  · $(grep -m1 'RESULTADO java' bot_java_261.log) $(grep -m1 'echado' bot_java_261.log | grep -v RESULTADO)"
nota "  · servidor: $(grep -E 'BotJava (lost connection|left)' servidor.log | tail -n1 | sed -E 's/^\[[^]]*\] //')"
grep -i -E "joined the game|left the game|lost connection|<BotBedrock>|hola desde" servidor.log | tee -a "$INFORME"

parar
kill "$SOSTEN" 2>/dev/null
nota ""
if [ "$MAL" -eq 0 ]; then nota "RESULTADO: TODO BIEN"; else nota "RESULTADO: $MAL MAL"; fi
[ "$MAL" -eq 0 ]

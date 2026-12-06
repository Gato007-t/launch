// Un jugador de Bedrock (bedrock-protocol, sin cuenta de Xbox: Geyser va en offline en la prueba) que entra por
// Geyser, saluda por el chat y se queda ESPERA segundos. Imprime «RESULTADO bedrock: …» y sale con 0 si entró.
const bedrock = require('bedrock-protocol')

const version = process.env.BOT_BEDROCK_VERSION || '1.26.60'
const espera = Number(process.env.ESPERA || 40) * 1000
let entro = false

// (RakNet: raknet-node. raknet-native solo trae binarios para el kernel de Linux 5 y jsp-raknet, el de JavaScript, no
// llega a conectar con Geyser 2.12)
const backend = process.env.BOT_BEDROCK_RAKNET || 'raknet-node'
const client = bedrock.createClient({ host: '127.0.0.1', port: 19132, username: 'BotBedrock', offline: true, version, raknetBackend: backend })
const limite = setTimeout(() => {
  console.log(`RESULTADO bedrock: MAL, no entró en 120 s (versión ${version})`)
  process.exit(1)
}, 120000)

client.on('start_game', (p) => {
  console.log(`bedrock: start_game, mundo «${p.world_name}», modo ${p.player_gamemode}`)
})
client.on('spawn', () => {
  entro = true
  console.log(`RESULTADO bedrock: entró como ${client.username} (cliente ${version})`)
  setTimeout(() => {
    try {
      client.queue('text', {
        type: 'chat', needs_translation: false, source_name: client.username, xuid: '', platform_chat_id: '',
        filtered_message: '', message: 'hola desde Bedrock'
      })
    } catch (e) {
      console.log(`bedrock: no se pudo mandar el chat (${e.message})`)
    }
  }, 2000)
  setTimeout(() => {
    clearTimeout(limite)
    client.disconnect()
    setTimeout(() => process.exit(0), 1000)
  }, espera)
})
client.on('text', (p) => console.log(`bedrock chat: ${p.message} ${JSON.stringify(p.parameters || [])}`))
client.on('kick', (r) => {
  console.log(`RESULTADO bedrock: MAL, echado: ${JSON.stringify(r)}`)
  process.exit(1)
})
client.on('error', (e) => {
  console.log(`RESULTADO bedrock: MAL, error: ${e.message}`)
  if (!entro) process.exit(1)
})

// Un jugador de Bedrock (bedrock-protocol, sin cuenta de Xbox: Geyser va en offline en la prueba) que entra por
// Geyser, saluda por el chat y se queda ESPERA segundos. Imprime «RESULTADO bedrock: …» y sale con 0 si entró.
const fs = require('fs')
const os = require('os')
const path = require('path')

// raknet-native busca su binario en prebuilds/linux-<versión del kernel>-x64 y solo trae el de «linux-5»; el binario
// sirve en cualquier kernel (probado en el 6): se enlaza con el nombre que busca
try {
  const pre = path.join(path.dirname(require.resolve('raknet-native/package.json')), 'prebuilds')
  const want = path.join(pre, `${process.platform}-${os.release().split('.', 1)[0]}-${process.arch}`)
  const have = path.join(pre, `${process.platform}-5-${process.arch}`)
  if (!fs.existsSync(want) && fs.existsSync(have)) fs.symlinkSync(have, want)
} catch (e) {
  console.log(`bedrock: no se pudo preparar raknet-native (${e.message})`)
}
const bedrock = require('bedrock-protocol')

const version = process.env.BOT_BEDROCK_VERSION || '1.26.60'
const espera = Number(process.env.ESPERA || 40) * 1000
let entro = false

// (RakNet nativo; jsp-raknet, el de JavaScript, no llega a conectar con Geyser 2.12, y raknet-node no admite su versión)
const backend = process.env.BOT_BEDROCK_RAKNET || 'raknet-native'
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
      // (el paquete de texto de la 26.60: con «category» y «has_filtered_message»)
      client.queue('text', {
        needs_translation: false, category: 'authored', type: 'chat', source_name: client.username,
        message: 'hola desde Bedrock', xuid: '', platform_chat_id: '', has_filtered_message: false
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
client.on('disconnect', (p) => {
  console.log(`RESULTADO bedrock: MAL, desconectado: ${p.message || JSON.stringify(p)}`)
  process.exit(1)
})
client.on('kick', (r) => {
  console.log(`RESULTADO bedrock: MAL, echado: ${JSON.stringify(r)}`)
  process.exit(1)
})
client.on('error', (e) => {
  console.log(`RESULTADO bedrock: MAL, error: ${e.message}`)
  if (!entro) process.exit(1)
})

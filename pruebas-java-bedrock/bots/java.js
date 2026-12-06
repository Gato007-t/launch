// Un jugador de Java (mineflayer, sin cuenta: el servidor de pruebas va en offline) que entra, saluda por el chat y
// se queda ESPERA segundos. Imprime una línea «RESULTADO java: …» y sale con 0 si entró.
const mineflayer = require('mineflayer')

const version = process.env.BOT_JAVA_VERSION || '26.1'
const espera = Number(process.env.ESPERA || 40) * 1000
let entro = false

const bot = mineflayer.createBot({ host: '127.0.0.1', port: 25565, username: 'BotJava', version, auth: 'offline' })
const limite = setTimeout(() => {
  console.log(`RESULTADO java: MAL, no entró en 120 s (versión ${version})`)
  process.exit(1)
}, 120000)

bot.once('spawn', () => {
  entro = true
  // (quieto: la física de mineflayer 26.1, traducida por ViaBackwards a la 26.3, hace que el servidor lo eche por
  // «movimiento no válido»; aquí solo se prueba entrar y hablar)
  bot.physicsEnabled = false
  const p = bot.entity.position
  console.log(`RESULTADO java: entró como ${bot.username} (cliente ${version}) en ${p.x.toFixed(1)} ${p.y.toFixed(1)} ${p.z.toFixed(1)}, modo ${bot.game.gameMode}`)
  setTimeout(() => bot.chat('hola desde Java'), 2000)
  setTimeout(() => {
    clearTimeout(limite)
    bot.quit()
    setTimeout(() => process.exit(0), 1000)
  }, espera)
})
bot.on('messagestr', (m) => console.log(`java chat: ${m}`))
bot.on('kicked', (r) => {
  console.log(`RESULTADO java: MAL, echado: ${typeof r === 'string' ? r : JSON.stringify(r)}`)
  process.exit(1)
})
bot.on('error', (e) => {
  console.log(`RESULTADO java: MAL, error: ${e.message}`)
  if (!entro) process.exit(1)
})

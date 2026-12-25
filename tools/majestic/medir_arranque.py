#!/usr/bin/env python3
"""Cuánto tardan en abrir el launcher y el juego, contado desde fuera: desde que se pide abrir el .exe hasta el primer
fotograma (el launcher) o el menú (el juego). Así entra lo que ningún reloj de dentro ve: lo que tarda Windows en leer y
revisar el .exe antes de dejarlo empezar.

    medir_arranque.py launcher <exe> [--veces 3] [--nuevo]
    medir_arranque.py juego <exe> <recursos preparados> [--veces 3] [--nuevo] [--fotos CARPETA]

--nuevo: cada vez con una copia que Windows no ha visto nunca (unos bytes al final, como una versión recién bajada).
Sin él, la primera también es nueva y las demás ya se conocen. tools/majestic/AUDITORIA.md, E y K."""
import argparse, json, os, pathlib, re, shutil, subprocess, sys, tempfile, threading, time


def fotos(carpeta, seguir):
    """Lo que ve el jugador mientras abre: la pantalla, tan seguido como se pueda los primeros cinco segundos y cada medio
    después (necesita Pillow). Al acabar dice cada cuánto cambió la imagen en esos cinco."""
    from PIL import ImageGrab
    carpeta.mkdir(parents=True, exist_ok=True)
    antes, vistas = time.perf_counter(), []
    while seguir.is_set():
        t = time.perf_counter() - antes
        vistas.append((t, ImageGrab.grab()))
        if t > 5:
            time.sleep(0.5)
    cambios = [t for (t, una), (_, otra) in zip(vistas[1:], vistas) if una.tobytes() != otra.tobytes()]
    seguidas = [t for t, _ in vistas if t <= 5]
    print(f"  {len(seguidas)} capturas en los primeros 5 s, {sum(t <= 5 for t in cambios)} distintas de la anterior")
    # El centro de la pantalla, donde está la ventana: de un solo color, no se ve ni el logo ni el menú.
    ancho, alto = vistas[0][1].size
    centro = (ancho // 3, alto // 3, ancho * 9 // 10, alto * 9 // 10)
    lisas = [t for t, una in vistas if all(a == b for a, b in una.convert("RGB").crop(centro).getextrema())]
    print("  ventana vacía:", f"{len(lisas)} capturas, de {lisas[0]:.2f} a {lisas[-1]:.2f} s" if lisas else "nunca")
    for n, (t, una) in enumerate(vistas):
        una.save(carpeta / f"{n:03}-{t * 1000:06.0f}ms.png", compress_level=1)


def copia(exe, carpeta):
    """El .exe con otra huella (y lo que lleva al lado)."""
    destino = pathlib.Path(tempfile.mkdtemp(dir=carpeta))
    for f in exe.parent.iterdir():
        if f == exe or f.suffix.lower() in (".dll", ".wasm"):
            shutil.copy2(f, destino / f.name)
    nuevo = destino / exe.name
    with open(nuevo, "ab") as f:
        f.write(os.urandom(64))
    return nuevo


def cierra(p):
    p.kill()
    p.wait(20)


def launcher(exe, base):
    casa = pathlib.Path(tempfile.mkdtemp(dir=base))
    entorno = dict(os.environ, HORIZON_LAUNCHER_STEPS="1", HORIZON_LAUNCHER_NO_SELF_UPDATE="1",
                   HORIZON_LAUNCHER_HOME=str(casa / "launcher"), HORIZON_HOME=str(casa / "juego"),
                   HORIZON_LAUNCHER_LOCATION_FILE=str(casa / "sitio.json"), HORIZON_TELEMETRY_URL="off")
    antes = time.perf_counter()
    p = subprocess.Popen([str(exe)], env=entorno, stderr=subprocess.PIPE, stdout=subprocess.DEVNULL, text=True,
                         errors="replace")
    creado = time.perf_counter()
    pasos, total = [], None
    reloj = threading.Timer(90, p.kill)
    reloj.start()
    for linea in p.stderr:
        m = re.search(r"\[\s*([\d.]+) ms\] (.+)", linea)
        if not m:
            continue
        pasos.append((float(m[1]), m[2].strip()))
        if m[2].strip() == "first frame":
            total = time.perf_counter() - antes
            break
    reloj.cancel()
    cierra(p)
    if total is None:
        sys.exit("el launcher no llegó a dibujar")
    dentro = pasos[-1][0]
    print(f"  {total * 1000:7.0f} ms en total: {(creado - antes) * 1000:.0f} en crearlo Windows, "
          f"{total * 1000 - dentro - (creado - antes) * 1000:.0f} en cargarlo, {dentro:.0f} dentro")
    ultimo = 0
    for t, que in pasos:
        if t - ultimo >= 5:
            print(f"           {t - ultimo:6.0f}  {que}")
        ultimo = t
    return total


def juego(exe, base, recursos):
    casa = pathlib.Path(tempfile.mkdtemp(dir=base))
    traza = casa / "traza.json"
    entorno = dict(os.environ, HORIZON_STARTUP_TRACE=str(traza), HORIZON_HOME=str(casa), HORIZON_NO_AUDIO="1",
                   HORIZON_TELEMETRY_URL="off")
    antes = time.perf_counter()
    p = subprocess.Popen([str(exe), "--resources", str(recursos)], env=entorno, cwd=casa,
                         stderr=open(casa / "juego.log", "w"), stdout=subprocess.DEVNULL)
    creado = time.perf_counter()
    total = None
    while time.perf_counter() - antes < 300 and p.poll() is None:
        if traza.exists() and "title.shown" in traza.read_text(errors="replace"):
            total = time.perf_counter() - antes
            break
        time.sleep(0.01)
    if o.fotos:
        time.sleep(8)  # el menú, ya fuera de lo oscuro (sin gráfica, sus primeros fotogramas tardan)
    cierra(p)
    if total is None:
        print((casa / "juego.log").read_text(errors="replace")[-3000:])
        sys.exit("el juego no llegó al menú")
    marcas, pasos = {}, []
    for linea in traza.read_text(errors="replace").splitlines():
        try:
            e = json.loads(linea.strip().lstrip("[").rstrip(","))
        except ValueError:
            continue
        if e.get("ph") == "X":
            pasos.append((e["ts"] / 1000, e["dur"] / 1000, e["name"], e.get("tid")))
        elif e.get("ph") == "i":
            marcas[e["name"]] = e["ts"] / 1000
    dentro = marcas["title.shown"]
    print(f"  {total * 1000:7.0f} ms en total: {(creado - antes) * 1000:.0f} en crearlo el sistema, "
          f"{total * 1000 - dentro - (creado - antes) * 1000:.0f} en cargarlo, {dentro:.0f} dentro")
    for desde, dura, nombre, hilo in sorted(pasos):
        if dura >= 20:
            print(f"           {desde:7.0f} +{dura:6.0f}  {nombre} ({hilo})")
    # Lo que dice el juego de su animación de entrada: cuántas imágenes enseñó y la mayor espera entre dos.
    for registro in [casa / "juego.log", *casa.rglob("latest.log")]:
        if m := re.search(r"the boot animation showed .+", registro.read_text(errors="replace")):
            print("          ", m[0])
            break
    print("           marcas:", ", ".join(f"{k} {v:.0f}" for k, v in marcas.items()))
    return total


a = argparse.ArgumentParser()
a.add_argument("que", choices=["launcher", "juego"])
a.add_argument("exe", type=lambda s: pathlib.Path(s).resolve())
a.add_argument("recursos", nargs="?", type=lambda s: pathlib.Path(s).resolve())
a.add_argument("--veces", type=int, default=3)
a.add_argument("--nuevo", action="store_true")
a.add_argument("--fotos", type=pathlib.Path, help="capturas de la pantalla mientras abre (los tiempos salen peores)")
o = a.parse_args()
with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as base:
    exe = copia(o.exe, base)
    totales = []
    for n in range(o.veces):
        if o.nuevo and n:
            exe = copia(o.exe, base)
        seguir = threading.Event()
        if o.fotos:
            seguir.set()
            hilo = threading.Thread(target=fotos, args=(o.fotos, seguir), daemon=True)
            hilo.start()
        totales.append(launcher(exe, base) if o.que == "launcher" else juego(exe, base, o.recursos))
        if o.fotos:
            seguir.clear()
            hilo.join(120)
        sys.stdout.flush()
    print(f"{o.que}: " + ", ".join(f"{t:.2f}" for t in totales) + " s")

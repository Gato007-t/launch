#!/usr/bin/env python3
"""Qué mods nativos del catálogo de la comunidad encajan en una versión de Majestic Edition.

    python3 tools/majestic/encaje.py --sdk DIR --herramienta BIN --salida encaje.json [--cache DIR]

DIR tiene el `sdk.json`, el `surface.json` y el `build-data.tar.xz` de la versión (los de su Release `sdk-<commit>`);
BIN es `majestic-encaje` (tools/majestic/encaje, las reglas de `launcher/src/native_mods/fit.rs`). Lee dos índices
del catálogo: el que pinza la lista firmada de Horizon (el que lee el launcher, que puede ir días por detrás) y el
público (el más nuevo). De cada mod nativo toma, de cada índice, sus [VERSIONES] versiones más nuevas para el juego
de la versión que no estén retiradas; las baja de su dirección del índice, comprueba su tamaño y su SHA-256, saca
solo su `horizon-mod.toml`, `uses.json` y `Cargo.toml` (nada de los mods se compila ni se ejecuta; en `--cache` se
guardan esos archivos de cada paquete, por su SHA-256) y escribe:

    {"schema": 1, "build": "<commit>", "game": "26.4.1", "generado": "...", "indice": "...",
     "mods": {"<id>": [{"version", "sha256", "encaja", "porque", "cambios"}, ...]}}

El launcher lo lee para marcar en el catálogo los mods nativos que funcionan con la versión del jugador
(`launcher/src/majestic/encaje.rs`), solo cuando uno de los SHA-256 es el de la versión que instalaría.
"""
import argparse
import base64
import datetime
import hashlib
import io
import json
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
import zipfile
from pathlib import Path

INDICE = "https://horizon-rust.github.io/horizon-mods/index.json"
# La lista firmada del registro (`horizon-release-sign`, papel `registry`): pinza el índice que leen los launchers. Su
# firma no se comprueba aquí: solo elige qué paquetes se juzgan, cada uno se comprueba con su SHA-256, y el launcher
# usa un juicio solo para el paquete exacto que instalaría.
LISTA_FIRMADA = "https://dl.playhorizon.dev/dist/registry.json"
# De dónde puede bajar los paquetes: los del índice del catálogo están todos en sus Releases.
ORIGEN = "https://github.com/horizon-rust/horizon-mods/releases/download/"
ARCHIVOS = ("horizon-mod.toml", "uses.json", "Cargo.toml")
MAX_PAQUETE = 64 << 20
MAX_CAMBIOS = 8
# Cuántas versiones de cada mod se juzgan, de la más nueva hacia atrás.
VERSIONES = 4
AGENTE = "majestic-encaje (+https://github.com/Gato007-t/launch)"


def bajar(url: str, limite: int) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": AGENTE})
    with urllib.request.urlopen(req, timeout=60) as r:
        datos = r.read(limite + 1)
    if len(datos) > limite:
        raise ValueError(f"{url}: más de {limite} bytes")
    return datos


def indice_firmado() -> dict:
    """El índice que pinza la lista firmada del registro, comprobado contra su tamaño y su SHA-256."""
    sobre = json.loads(bajar(LISTA_FIRMADA, 1 << 20))
    carga = json.loads(base64.b64decode(sobre["payload"]))
    pin = carga["index"]
    url = carga["bases"][0].replace("{tag}", "objects").replace("{file}", pin["sha256"])
    datos = bajar(url, pin["size"])
    if len(datos) != pin["size"] or hashlib.sha256(datos).hexdigest() != pin["sha256"]:
        raise ValueError("el índice de la lista firmada no es el que pinza")
    return json.loads(datos)


def versiones_para(proyecto: dict, juego: str, retirados: list) -> list[dict]:
    """Las [VERSIONES] más nuevas (el índice las da de nueva a vieja) para `juego` que no estén retiradas (por su
    SHA-256, o el proyecto entero si la retirada no nombra ninguno): la primera es la que instalaría el launcher."""
    for r in retirados:
        if r.get("id") == proyecto["id"] and not r.get("sha256"):
            return []
    quitados = {r["sha256"] for r in retirados if r.get("id") == proyecto["id"] and r.get("sha256")}
    return [v for v in proyecto.get("versions", [])
            if v.get("game") == juego and v["file"]["sha256"] not in quitados][:VERSIONES]


def leidos(v: dict, cache: Path) -> Path:
    """La carpeta de `cache` con los archivos que mira el juicio de la versión `v` (`<sha256>/`): la primera vez baja
    el paquete de su dirección del índice, comprueba su tamaño y su SHA-256 y saca solo esos archivos. Se guardan
    ellos, no el paquete (unos KB por versión en vez de unos 500 MB entre todas)."""
    archivo = v["file"]
    sha = archivo["sha256"]
    carpeta = cache / sha
    if (carpeta / ".hecho").is_file():
        return carpeta
    if not archivo["url"].startswith(ORIGEN):
        raise ValueError(f"{archivo['url']}: no es del catálogo")
    datos = bajar(archivo["url"], MAX_PAQUETE)
    if len(datos) != archivo["size"] or hashlib.sha256(datos).hexdigest() != sha:
        raise ValueError(f"{archivo['name']}: el tamaño o el SHA-256 no son los del índice")
    cache.mkdir(parents=True, exist_ok=True)
    shutil.rmtree(carpeta, ignore_errors=True)
    sacar(datos, carpeta)
    (carpeta / ".hecho").touch()
    return carpeta


def sacar(datos: bytes, carpeta: Path) -> None:
    """Solo los tres archivos que mira el juicio, en la raíz del paquete o en su única carpeta de arriba."""
    carpeta.mkdir(parents=True)
    with zipfile.ZipFile(io.BytesIO(datos)) as z:
        for nombre in z.namelist():
            partes = nombre.split("/")
            if partes[-1] not in ARCHIVOS or len(partes) > 2 or ".." in partes or nombre.startswith("/"):
                continue
            destino = carpeta / partes[-1]
            if not destino.exists():
                destino.write_bytes(z.read(nombre))


def main() -> None:
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("--sdk", type=Path, required=True)
    a.add_argument("--herramienta", type=Path, required=True)
    a.add_argument("--salida", type=Path, required=True)
    a.add_argument("--cache", type=Path, default=Path(tempfile.gettempdir()) / "majestic-encaje")
    a.add_argument("--indice", default=INDICE, help="el índice público (o un archivo)")
    a.add_argument("--sin-firmado", dest="firmado", action="store_false",
                   help="no leer el índice que pinza la lista firmada (pruebas sin red)")
    args = a.parse_args()

    sdk = json.loads((args.sdk / "sdk.json").read_text())
    commit, juego = sdk["build"]["commit"], sdk["build"]["game"]
    indice = json.loads(bajar(args.indice, 32 << 20)) if args.indice.startswith("https://") \
        else json.loads(Path(args.indice).read_text())
    indices = [indice]
    if args.firmado:
        try:
            indices.insert(0, indice_firmado())
        except (OSError, ValueError, KeyError) as e:
            print(f"Sin el índice de la lista firmada ({e}): solo el público", file=sys.stderr)
    # De cada mod, las versiones a juzgar de los dos índices, sin repetir paquete: primero las del firmado.
    por_mod: dict[str, dict[str, dict]] = {}
    for ind in indices:
        retirados = ind.get("revoked", [])
        for p in ind["projects"]:
            if p.get("kind") == "native-mod":
                for v in versiones_para(p, juego, retirados):
                    por_mod.setdefault(p["id"], {}).setdefault(v["file"]["sha256"], v)

    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        datos_juego = tmp / "build-data"
        datos_juego.mkdir()
        with tarfile.open(args.sdk / "build-data.tar.xz", "r:xz") as t:
            t.extractall(datos_juego, filter="data")
        mods_dir = tmp / "mods"
        mods_dir.mkdir()
        # Cada versión en su carpeta, `<id>@<n>` (n = 0 la más nueva): la herramienta usa ese nombre.
        elegidas, juicios = {}, {}
        for id_, versiones in por_mod.items():
            for n, v in enumerate(versiones.values()):
                clave = f"{id_}@{n}"
                try:
                    shutil.copytree(leidos(v, args.cache), mods_dir / clave, ignore=shutil.ignore_patterns(".hecho"))
                    elegidas[clave] = (id_, v)
                except (OSError, ValueError, zipfile.BadZipFile) as e:
                    juicios[clave] = (id_, v, {"encaja": False, "porque": "invalido", "cambios": []})
                    print(f"{id_} {v['version']}: {e}", file=sys.stderr)
        salida = subprocess.run([str(args.herramienta), str(args.sdk / "surface.json"), str(datos_juego), commit,
                                 str(mods_dir)], check=True, capture_output=True, text=True).stdout
    for linea in salida.splitlines():
        r = json.loads(linea)
        juicios[r["id"]] = (*elegidas[r["id"]], r)

    mods = {}
    for clave in sorted(juicios, key=lambda k: (k.rsplit("@", 1)[0], int(k.rsplit("@", 1)[1]))):
        id_, v, r = juicios[clave]
        mods.setdefault(id_, []).append({"version": v["version"], "sha256": v["file"]["sha256"],
                                         "encaja": r["encaja"], "porque": r["porque"],
                                         "cambios": r["cambios"][:MAX_CAMBIOS]})
    lista = {"schema": 1, "build": commit, "game": juego,
             "generado": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
             "indice": indice.get("generated", ""), "mods": mods}
    args.salida.write_text(json.dumps(lista, ensure_ascii=False, indent=1) + "\n")
    encajan = sum(vs[0]["encaja"] for vs in mods.values())
    print(f"{commit[:7]}: {sum(len(v) for v in mods.values())} paquetes de {len(mods)} mods nativos juzgados; "
          f"{encajan} encajan en la primera versión juzgada")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Baja de Mojang la versión de Minecraft que fija research-lock.json, con la forma de la carpeta del
launcher oficial, para preparar los recursos y compilar los exportadores en GitHub Actions.

    python3 tools/ci/descargar_minecraft.py <carpeta> [--assets] [--os linux|windows|osx]

Deja en <carpeta>: versions/<v>/<v>.json (el archivo de versión fijado, por su sha1), versions/<v>/<v>.jar,
libraries/ (las del sistema pedido) y server.jar; con --assets, también assets/indexes y assets/objects.
Cada archivo se comprueba con el sha1 que da Mojang (y los fijados, con los de research-lock.json). Nada de esto
se sube a ningún sitio: solo salen de la máquina las clases de los exportadores, que son nuestras.
"""
import hashlib
import json
import os
import sys
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def bajar(url, destino, sha1=None, intentos=5):
    if os.path.isfile(destino) and sha1 and huella(destino) == sha1:
        return destino
    os.makedirs(os.path.dirname(destino), exist_ok=True)
    for intento in range(intentos):
        try:
            with urllib.request.urlopen(url, timeout=120) as r:
                datos = r.read()
            if sha1 and hashlib.sha1(datos).hexdigest() != sha1:
                raise ValueError(f"{url}: sha1 {hashlib.sha1(datos).hexdigest()}, esperaba {sha1}")
            temporal = destino + ".parte"
            with open(temporal, "wb") as f:
                f.write(datos)
            os.replace(temporal, destino)
            return destino
        except Exception as e:  # noqa: BLE001 - se reintenta y al final se dice
            if intento == intentos - 1:
                raise
            print(f"  reintento {intento + 1}: {e}", flush=True)
            time.sleep(2 * (intento + 1))


def huella(ruta):
    h = hashlib.sha1()
    with open(ruta, "rb") as f:
        for trozo in iter(lambda: f.read(1 << 20), b""):
            h.update(trozo)
    return h.hexdigest()


def permitida(biblioteca, sistema):
    reglas = biblioteca.get("rules")
    if not reglas:
        return True
    permitido = False
    for regla in reglas:
        os_regla = regla.get("os", {}).get("name")
        if os_regla is None or os_regla == sistema:
            permitido = regla.get("action") == "allow"
    return permitido


def main():
    import argparse

    lector = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    lector.add_argument("carpeta")
    lector.add_argument("--assets", action="store_true")
    # El valor de --os no es la carpeta (antes, «--os windows» contaba «windows» como una segunda carpeta).
    lector.add_argument("--os", dest="sistema", choices=["linux", "windows", "osx"], default="linux")
    opciones = lector.parse_args()
    carpeta = os.path.abspath(opciones.carpeta)
    sistema = opciones.sistema
    with open(os.path.join(RAIZ, "research-lock.json")) as f:
        lock = json.load(f)["minecraft"]
    version = lock["version"]

    url = f"https://piston-meta.mojang.com/v1/packages/{lock['manifest_sha1']}/{version}.json"
    ruta_json = os.path.join(carpeta, "versions", version, f"{version}.json")
    bajar(url, ruta_json, lock["manifest_sha1"])
    with open(ruta_json) as f:
        manifiesto = json.load(f)
    descargas = manifiesto["downloads"]
    if descargas["client"]["sha1"] != lock["client_sha1"] or descargas["server"]["sha1"] != lock["server_sha1"]:
        sys.exit("El archivo de versión no es el de research-lock.json")
    print(f"Minecraft {version}: cliente y servidor", flush=True)
    bajar(descargas["client"]["url"], os.path.join(carpeta, "versions", version, f"{version}.jar"), lock["client_sha1"])
    bajar(descargas["server"]["url"], os.path.join(carpeta, "server.jar"), lock["server_sha1"])

    trabajos = []
    for biblioteca in manifiesto.get("libraries", []):
        artefacto = biblioteca.get("downloads", {}).get("artifact")
        if artefacto and permitida(biblioteca, sistema):
            trabajos.append((artefacto["url"], os.path.join(carpeta, "libraries", artefacto["path"]), artefacto["sha1"]))
    print(f"{len(trabajos)} librerías", flush=True)
    with ThreadPoolExecutor(8) as hilos:
        list(hilos.map(lambda t: bajar(*t), trabajos))

    if opciones.assets:
        indice = manifiesto["assetIndex"]
        ruta_indice = os.path.join(carpeta, "assets", "indexes", f"{indice['id']}.json")
        bajar(indice["url"], ruta_indice, indice["sha1"])
        with open(ruta_indice) as f:
            objetos = json.load(f)["objects"]
        trabajos = []
        for obj in objetos.values():
            h = obj["hash"]
            trabajos.append((f"https://resources.download.minecraft.net/{h[:2]}/{h}",
                             os.path.join(carpeta, "assets", "objects", h[:2], h), h))
        print(f"{len(trabajos)} recursos", flush=True)
        with ThreadPoolExecutor(16) as hilos:
            list(hilos.map(lambda t: bajar(*t), trabajos))
    print("Listo:", carpeta, flush=True)


if __name__ == "__main__":
    main()

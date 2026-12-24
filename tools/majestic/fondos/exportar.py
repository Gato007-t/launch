"""Pasa las escenas ya hechas al launcher, en grande y en pequeño: exportar.py <carpeta de .npy>

Los .npy salen de moradas.py, letra.py y escenas.py (2560 de ancho), con el nombre de la escena.
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from tema import pinta
from tinte import tinte

IMG = Path(__file__).resolve().parents[3] / "launcher/assets/majestic/img"


def liso(ruta, exposicion=1.0):
    """Las que no llevan niebla: el color y un grano finísimo, para que los degradados no hagan escalones."""
    y = tinte(np.load(ruta).astype(np.float32), "violeta", exposicion)
    return y + np.random.default_rng(1).normal(0, 0.0032, y.shape[:2])[..., None]


# En el orden de `majestic::tema::FONDOS`: el nombre en el launcher y cómo se pinta su .npy.
ESCENAS = {
    "portal": lambda d: pinta(str(d / "portal.npy"), "portal"),
    "emblema": lambda d: liso(d / "emblema.npy"),
    "pelea": lambda d: pinta(str(d / "combate.npy"), "combate"),
    "salon": lambda d: pinta(str(d / "armaduras.npy"), "armaduras"),
    "cristales": lambda d: liso(d / "cristal.npy", 0.9),
}


def main():
    origen, total = Path(sys.argv[1]), 0
    for n, pintar in ESCENAS.items():
        im = Image.fromarray((np.clip(pintar(origen), 0, 1) * 255 + 0.5).astype(np.uint8))
        for prefijo, talla, calidad in (("fondo", (2560, 1600), 90), ("mini", (236, 148), 88)):
            ruta = IMG / f"{prefijo}-{n}.webp"
            hecha = im if im.size == talla else im.resize(talla, Image.LANCZOS)
            hecha.save(ruta, quality=calidad, method=6)
            total += ruta.stat().st_size
    print(f"{total / 1e6:.2f} MB")


if __name__ == "__main__":
    main()

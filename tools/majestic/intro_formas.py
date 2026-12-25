#!/usr/bin/env python3
"""Las letras de la animación de entrada del juego, como contornos: escribe crates/horizon-client/src/intro/shapes.rs.

    python3 tools/majestic/intro_formas.py [--comprobar]

«MAJESTIC» sale de Chakra Petch y la frase de Outfit, las dos letras del launcher (las dos con licencia OFL, que deja
usar sus contornos). Necesita fonttools."""
import pathlib, sys

from fontTools.pens.basePen import BasePen
from fontTools.ttLib import TTFont

RAIZ = pathlib.Path(__file__).resolve().parents[2]
FUENTES = RAIZ / "launcher/assets/majestic/fuentes"
SALIDA = RAIZ / "crates/horizon-client/src/intro/shapes.rs"
LINEAS = [("WORD", "MAJESTIC", "chakra-700.ttf", "The name."), ("TAGLINE", "Based on Rust", "outfit-500.ttf", "The line under it.")]


class Contornos(BasePen):
    """Cada contorno, como puntos; las curvas, en tramos rectos que no se apartan de ella más de `error`."""

    def __init__(self, glifos, error):
        super().__init__(glifos)
        self.error, self.hechos = error, []

    def _moveTo(self, p):
        self.hechos.append([p])

    def _lineTo(self, p):
        self.hechos[-1].append(p)

    def _curveToOne(self, a, b, c):
        o = self.hechos[-1][-1]
        n = max(2, int((max(abs(o[i] - 2 * a[i] + b[i]) + abs(a[i] - 2 * b[i] + c[i]) for i in (0, 1)) / self.error) ** 0.5) + 1)
        for k in range(1, n + 1):
            t = k / n
            u = 1 - t
            self.hechos[-1].append(tuple(u**3 * o[i] + 3 * u * u * t * a[i] + 3 * u * t * t * b[i] + t**3 * c[i] for i in (0, 1)))

    def _closePath(self):
        c = self.hechos[-1]
        if len(c) > 1 and c[0] == c[-1]:
            c.pop()


def linea(nombre, texto, archivo, que):
    f = TTFont(FUENTES / archivo)
    glifos, mapa, escala = f.getGlyphSet(), f.getBestCmap(), 1000 / f["head"].unitsPerEm
    alto = f["OS/2"].sCapHeight * escala
    letras = []
    for c in texto:
        lapiz = Contornos(glifos, 1.2 / escala)
        glifos[mapa[ord(c)]].draw(lapiz)
        contornos = [[(round(x * escala), round(alto - y * escala)) for x, y in k] for k in lapiz.hechos]
        letras.append((c, round(glifos[mapa[ord(c)]].width * escala), contornos))
    fuera = [f"/// {que} `{texto}`, {f['name'].getDebugName(4)}.", f"pub const {nombre}: Line = Line {{", f"    cap: {round(alto)}.0,", "    letters: &["]
    for c, ancho, contornos in letras:
        fuera += [f"        // {c!r}", "        Letter {", f"            advance: {ancho}.0,", "            outline: &["]
        for k in contornos:
            fuera.append("                &[" + ", ".join(f"[{x}.0, {y}.0]" for x, y in k) + "],")
        fuera += ["            ],", "        },"]
    return fuera + ["    ],", "};"]


texto = ["//! The letters of the boot animation ([`super`]) as outlines: thousandths of an em, y down from the", "//! top of the capitals. Written by `tools/majestic/intro_formas.py`; edit that instead.", "use super::{Letter, Line};", ""]
for i, l in enumerate(LINEAS):
    texto += ([""] if i else []) + ["#[rustfmt::skip]"] + linea(*l)
texto = "\n".join(texto) + "\n"
if "--comprobar" in sys.argv:
    sys.exit(0 if SALIDA.read_text() == texto else "crates/horizon-client/src/intro/shapes.rs no es el que sale de aquí")
SALIDA.parent.mkdir(exist_ok=True)
SALIDA.write_text(texto)
print(SALIDA, len(texto), "bytes")

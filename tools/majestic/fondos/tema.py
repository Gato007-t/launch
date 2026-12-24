"""Pinta las escenas moradas con la misma receta de siempre: tema.py <salida.jpg> <escena>=<npy> …"""
import sys
import cv2, numpy as np
from tinte import tinte
# exposición; bruma: cuánta, violeta, índigo; halo; y el resplandor de fondo: (x, y, ancho, alto, violeta, índigo)
AJUSTE = {'portal': (1.0, .25, .012, .03, .38, None), 'emblema': (1.0, .25, .015, .03, .44, None), 'combate': (1.0, .94, .010, .028, .34, (.56, .55, .30, .32, .50, .16)), 'armaduras': (1.05, .30, .04, .05, .36, None)}


def pinta(ruta, escena):
    x = np.load(ruta).astype(np.float32); e, b, a, i, h, r = AJUSTE.get(escena, (1, .4, .04, .08, .38, None)); n = np.load(ruta.replace('.npy', '-niebla.npy')).astype(np.float32)[..., None]; H, W = x.shape[:2]
    lejos = np.zeros((H, W, 3), np.float32) + np.array([a, i, 0], np.float32)
    if r: v, u = np.mgrid[0:H, 0:W].astype(np.float32); d = ((u / W - r[0]) / r[2]) ** 2 + ((v / H - r[1]) / r[3]) ** 2; lejos += np.exp(-d * 1.4)[..., None] * np.array([r[4], r[5], 0], np.float32)
    g = np.clip(n, 0, 1) ** 1.25 * b
    if not r: g = np.where(n >= .999, 0, g)
    y = tinte(x * (1 - g) + g * lejos, 'violeta', e, h); return np.clip(y + np.random.default_rng(1).normal(0, .0032, (H, W, 1)), 0, 1)


if __name__ == '__main__':
    for p in sys.argv[2:]: s, r = p.split('='); cv2.imwrite(sys.argv[1], (pinta(r, s)[..., ::-1] * 255 + .5).astype(np.uint8), [cv2.IMWRITE_JPEG_QUALITY, 93])
